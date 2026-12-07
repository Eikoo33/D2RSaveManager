package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.List;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.Models.StashInfo;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.D2sParser;

/** Scan d'un dossier de sauvegardes temporaire, avec les vraies données du jeu. */
class SaveLibraryTest {

    /** données du jeu : longues à charger, partagées par tous les tests de la classe */
    private static final GameData DATA = new GameData();
    /** coffre partagé de référence : sept onglets, dont l'onglet matériaux (indice 5) */
    private static final String STASH = "ModernSharedStashSoftCoreV2.d2i";

    @TempDir
    Path tmp;

    private Path saves;
    private SaveLibrary library;

    @BeforeEach
    void setUp() throws IOException {
        saves = Files.createDirectories(tmp.resolve("saves"));
        AppSettings settings = new AppSettings(saves.toString(), "en", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
        library = new SaveLibrary(settings, DATA, new D2sParser(DATA), new D2iParser(DATA), new ItemDescriber(DATA),
                List.of());
    }

    @AfterEach
    void tearDown() {
        Language.setCurrent(Language.EN);
    }

    /** octets d'une sauvegarde de référence (src/test/resources/saves/) */
    private static byte[] reference(String name) throws IOException {
        try (InputStream in = SaveLibraryTest.class.getResourceAsStream("/saves/" + name)) {
            return in.readAllBytes();
        }
    }

    @Test
    void stashGoldIsTheSumOfItsTabs() throws IOException {
        // onglets : 2 500 000 + 2 500 000 + 2 500 000 + 2 171 529 + 0 + 0 + 0
        Files.write(saves.resolve(STASH), reference(STASH));

        StashInfo stash = library.stashes().get(0);

        assertEquals(9_671_529L, stash.gold());
    }

    @Test
    void stashGoldCountsTheMaterialsTab() throws IOException {
        byte[] bytes = reference(STASH);
        // en-têtes de 64 octets : or (u32) à l'octet 12
        ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).putInt(materialsTabStart(bytes) + 12, 1_000);
        Files.write(saves.resolve(STASH), bytes);

        StashInfo stash = library.stashes().get(0);

        assertEquals(9_672_529L, stash.gold());
    }

    @Test
    void unreadableStashHasNoGold() throws IOException {
        assumeTrue(saves.getFileSystem().supportedFileAttributeViews().contains("posix"));
        assumeTrue(!"root".equals(System.getProperty("user.name")));
        Path file = saves.resolve(STASH);
        Files.write(file, reference(STASH));
        // fichier sans droit de lecture : le scan le signale en erreur
        Files.setPosixFilePermissions(file, PosixFilePermissions.fromString("-w-------"));

        StashInfo stash = library.stashes().get(0);

        assertNotNull(stash.error());
        assertEquals(0L, stash.gold());
    }

    @Test
    void unreadableStashHasNoCounters() throws IOException {
        assumeTrue(saves.getFileSystem().supportedFileAttributeViews().contains("posix"));
        assumeTrue(!"root".equals(System.getProperty("user.name")));
        Path file = saves.resolve(STASH);
        Files.write(file, reference(STASH));
        Files.setPosixFilePermissions(file, PosixFilePermissions.fromString("-w-------"));

        StashInfo stash = library.stashes().get(0);

        assertNotNull(stash.error());
        assertEquals(List.of(0, 0, 0, 0, 0, 0), List.of(stash.runes(), stash.gems(), stash.materials(),
                stash.uniques(), stash.sets(), stash.runewords()));
    }

    @Test
    void stashRunesCountTheStacksOfTheMaterialsTab() throws IOException {
        // 29 piles non vides de l'onglet matériaux : r01 ×51, r02 ×46, r03 ×94, r04 ×92, r05 ×99, r06 ×89, r07 ×99,
        // r08 ×74, r09 ×93, r10 ×99, r11 ×98, r12 ×97, r13 ×98, r14 ×76, r15 ×57, r16 ×33, r17 ×53, r18 ×21,
        // r19 ×54, r20 ×35, r21 ×14, r22 ×10, r23 ×7, r24 ×1, r25 ×5, r26 ×5, r27 ×3, r31 ×1, r33 ×1
        Files.write(saves.resolve(STASH), reference(STASH));

        StashInfo stash = library.stashes().get(0);

        assertEquals(1505, stash.runes());
    }

    @Test
    void stashRunesOfANormalTabCountOneEach() throws IOException {
        byte[] bytes = reference(STASH);
        // l'onglet matériaux (indice 5) devient un onglet normal : type (u8) à l'octet 20 de son en-tête ;
        // ses piles y sont des objets isolés, qui comptent chacun pour un, piles vides comprises
        int start = materialsTabStart(bytes);
        bytes[start + 20] = (byte) D2iParser.TAB_NORMAL;
        Files.write(saves.resolve(STASH), bytes);
        long runeItems = new D2iParser(DATA).parse(reference(STASH)).get(5).items().stream()
                .filter(item -> item.code.matches("r\\d\\d")).count();

        StashInfo stash = library.stashes().get(0);

        assertEquals(33, runeItems);
        assertEquals(33, stash.runes());
    }

    @Test
    void stashGemsCountTheStacksOfTheMaterialsTabSkullsIncluded() throws IOException {
        // 35 piles non vides de l'onglet matériaux (Gemmes) :
        // ébréchées gcv ×83, gcy ×77, gcb ×72, gcg ×78, gcr ×64, gcw ×70, skc ×25 = 469
        // fêlées    gfv ×99, gfy ×99, gfb ×99, gfg ×99, gfr ×99, gfw ×99, skf ×71 = 665
        // normales  gsv ×99, gsy ×99, gsb ×99, gsg ×99, gsr ×93, gsw ×99, sku ×74 = 662
        // sans défaut gzv ×25, gly ×36, glb ×21, glg ×21, glr ×23, glw ×25, skl ×69 = 220
        // parfaites gpv ×40, gpy ×99, gpb ×35, gpg ×41, gpr ×70, gpw ×43, skz ×67 = 395
        Files.write(saves.resolve(STASH), reference(STASH));

        StashInfo stash = library.stashes().get(0);

        assertEquals(469 + 665 + 662 + 220 + 395, stash.gems());
    }

    @Test
    void stashMaterialsCountTheOtherStacksOfTheMaterialsTab() throws IOException {
        // 17 piles non vides de l'onglet matériaux (Matériaux) : essences tes ×98, ceh ×98, bet ×25, fed ×10 ;
        // clés pk1 ×3, pk2 ×1, pk3 ×3 ; jeton d'absolution toa ×3 ;
        // éclats de la Pierre-monde xa1 ×47, xa2 ×46, xa3 ×53, xa4 ×56, xa5 ×36 ; ua1 ×27, ua2 ×13, ua3 ×59, ua4 ×9
        Files.write(saves.resolve(STASH), reference(STASH));

        StashInfo stash = library.stashes().get(0);

        assertEquals(98 + 98 + 25 + 10 + 3 + 1 + 3 + 3 + 47 + 46 + 53 + 56 + 36 + 27 + 13 + 59 + 9, stash.materials());
    }

    @Test
    void stashUniquesCountTheUniqueItemsOfAllTabs() throws IOException {
        // onglet 1 : 17 anneaux, 6 amulettes, 2 casques, 1 arme ; onglet 2 : 5 charmes ;
        // onglet 3 : 4 armes, 1 bouclier ; onglet 5 : 2 boucliers, 1 casque, 1 charme
        Files.write(saves.resolve(STASH), reference(STASH));

        StashInfo stash = library.stashes().get(0);

        assertEquals(26 + 5 + 5 + 4, stash.uniques());
    }

    @Test
    void stashSetsCountTheSetItemsOfAllTabs() throws IOException {
        // Telling of Beads (onglet 1), Bul-Kathos' Sacred Charge (onglet 3), Isenhart's Lightbrand (onglet 5)
        Files.write(saves.resolve(STASH), reference(STASH));

        StashInfo stash = library.stashes().get(0);

        assertEquals(3, stash.sets());
    }

    @Test
    void stashRunewordsCountTheRunewordItemsOfAllTabs() throws IOException {
        // onglet 1 : Flickering Flame, Coven, Spirit, Insight ; onglet 2 : Edge, Treachery, Insight
        Files.write(saves.resolve(STASH), reference(STASH));

        StashInfo stash = library.stashes().get(0);

        assertEquals(4 + 3, stash.runewords());
    }

    /** début de l'onglet matériaux (indice 5) : somme des tailles (u16, octet 16 de l'en-tête) des onglets d'avant */
    private static int materialsTabStart(byte[] bytes) {
        ByteBuffer b = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
        int start = 0;
        for (int i = 0; i < 5; i++) {
            start += Short.toUnsignedInt(b.getShort(start + 16));
        }
        return start;
    }
}
