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
        ByteBuffer b = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
        // en-têtes de 64 octets : or (u32) à l'octet 12, taille de l'onglet (u16) à l'octet 16 ;
        int start = 0;
        for (int i = 0; i < 5; i++) {
            start += Short.toUnsignedInt(b.getShort(start + 16));
        }
        b.putInt(start + 12, 1_000);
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
}
