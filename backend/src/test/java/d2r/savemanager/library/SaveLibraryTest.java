package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.FileTime;
import java.nio.file.attribute.PosixFilePermission;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;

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
    private AppSettings settings;
    private SaveLibrary library;
    /** déclencheurs des scans reçus par l'écouteur de {@link #listened} */
    private final List<String> scans = new java.util.concurrent.CopyOnWriteArrayList<>();

    @BeforeEach
    void setUp() throws IOException {
        saves = Files.createDirectories(tmp.resolve("saves"));
        settings = new AppSettings(saves.toString(), "en", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
        library = new SaveLibrary(settings, DATA, new D2sParser(DATA), new D2iParser(DATA), new ItemDescriber(DATA),
                List.of());
    }

    @AfterEach
    void tearDown() {
        Language.setCurrent(Language.EN);
    }

    /** bibliothèque dont les scans sont notés dans {@link #scans}, précédés des écouteurs donnés */
    private SaveLibrary listened(ScanListener... before) {
        List<ScanListener> listeners = new ArrayList<>(List.of(before));
        listeners.add(result -> scans.add(result.trigger()));
        return new SaveLibrary(settings, DATA, new D2sParser(DATA), new D2iParser(DATA), new ItemDescriber(DATA),
                listeners);
    }

    private static boolean posix(Path dir) {
        return dir.getFileSystem().supportedFileAttributeViews().contains("posix")
                && !"root".equals(System.getProperty("user.name"));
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

    // --- cycle de scan : instantané, relecture à la demande, écouteurs ---

    @Test
    void premierAccesScanneAuDemarrage() throws IOException {
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        SaveLibrary lib = listened();

        assertEquals(1, lib.characters().size());
        lib.stashes();

        assertEquals(List.of(ScanResult.STARTUP), scans);
        assertEquals(ScanResult.STARTUP, lib.lastTrigger());
    }

    @Test
    void accesApresInvalidationRelitAvecLeDeclencheurChange() {
        SaveLibrary lib = listened();
        lib.refresh(ScanResult.MANUAL);

        lib.invalidate();
        lib.folders();

        assertEquals(List.of(ScanResult.MANUAL, ScanResult.CHANGE), scans);
        assertEquals(ScanResult.CHANGE, lib.lastTrigger());
    }

    @Test
    void changerUneLangueRendLInstantanePerime() {
        SaveLibrary lib = listened();
        lib.folders();

        settings.update(null, "fr", null, null, null, null);
        assertEquals("Personnages actifs", lib.folders().get(0).label());
        settings.update(null, null, "fr", null, null, null);
        lib.folders();

        assertEquals(List.of(ScanResult.STARTUP, ScanResult.CHANGE, ScanResult.CHANGE), scans);
    }

    @Test
    void changerDeDossierRendLInstantanePerime() throws IOException {
        SaveLibrary lib = listened();
        lib.folders();
        Path other = Files.createDirectories(tmp.resolve("autres"));
        Files.write(other.resolve("Lydia.d2s"), reference("Lydia.d2s"));

        settings.update(other.toString(), null, null, null, null, null);

        assertEquals("Lydia", lib.characters().get(0).name());
        assertEquals(2, scans.size());
    }

    @Test
    void unAccesBloqueReprendLInstantaneCalculePendantLAttente() throws Exception {
        SaveLibrary lib = listened();
        Thread reader;
        synchronized (lib) {
            // le lecteur trouve l'instantané périmé et attend le verrou, tenu ici pendant un scan manuel
            reader = new Thread(lib::folders);
            reader.start();
            long deadline = System.nanoTime() + 5_000_000_000L;
            while (reader.getState() != Thread.State.BLOCKED) {
                if (System.nanoTime() > deadline) {
                    throw new AssertionError("le lecteur n'attend pas le verrou");
                }
                Thread.onSpinWait();
            }
            lib.refresh(ScanResult.MANUAL);
        }
        reader.join(5_000);

        assertEquals(List.of(ScanResult.MANUAL), scans);
    }

    @Test
    void unEcouteurEnErreurNeBloqueNiLeScanNiLesAutres() {
        SaveLibrary lib = listened(result -> {
            throw new IllegalStateException("base indisponible");
        });

        lib.refresh(ScanResult.MANUAL);

        assertEquals(List.of(ScanResult.MANUAL), scans);
        assertEquals(ScanResult.MANUAL, lib.lastTrigger());
    }

    @Test
    void scanneAtEtEmpreinteDuDernierScan() throws IOException {
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        long before = System.currentTimeMillis();

        long scannedAt = library.scannedAt();
        long fingerprint = library.fingerprint();

        assertTrue(scannedAt >= before);
        assertTrue(fingerprint != 0);
        assertEquals(fingerprint, library.fingerprint());
    }

    // --- relecture si une sauvegarde a changé ---

    @Test
    void relectureSiChangeScanneSansInstantane() {
        SaveLibrary lib = listened();

        assertTrue(lib.refreshIfChanged(ScanResult.LIVE));
        assertEquals(List.of(ScanResult.LIVE), scans);
    }

    @Test
    void relectureSiChangeRienSansChangement() throws IOException {
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        Files.write(saves.resolve(STASH), reference(STASH));
        Path archive = Files.createDirectories(saves.resolve("Mules"));
        Files.write(archive.resolve("TotoI.d2s"), reference("TotoI.d2s"));
        // ni sauvegardes ni dossiers d'archive : sans effet sur l'empreinte
        Files.writeString(saves.resolve("Lydia.key"), "x");
        Files.writeString(saves.resolve("notes"), "x");
        Files.createDirectories(saves.resolve(".git"));
        SaveLibrary lib = listened();
        lib.refresh(ScanResult.MANUAL);

        assertFalse(lib.refreshIfChanged(ScanResult.LIVE));
        assertEquals(List.of(ScanResult.MANUAL), scans);
    }

    @Test
    void relectureSiChangeApresModificationAjoutOuSuppression() throws IOException {
        Path lydia = saves.resolve("Lydia.d2s");
        Files.write(lydia, reference("Lydia.d2s"));
        Path archive = Files.createDirectories(saves.resolve("Mules"));
        SaveLibrary lib = listened();
        lib.refresh(ScanResult.MANUAL);

        Files.setLastModifiedTime(lydia, FileTime.fromMillis(Files.getLastModifiedTime(lydia).toMillis() - 60_000));
        assertTrue(lib.refreshIfChanged(ScanResult.LIVE));
        Files.write(archive.resolve("TotoI.d2s"), reference("TotoI.d2s"));
        assertTrue(lib.refreshIfChanged(ScanResult.LIVE));
        assertEquals(2, lib.characters().size());
        Files.delete(lydia);
        assertTrue(lib.refreshIfChanged(ScanResult.LIVE));
        assertFalse(lib.refreshIfChanged(ScanResult.LIVE));

        assertEquals(List.of(ScanResult.MANUAL, ScanResult.LIVE, ScanResult.LIVE, ScanResult.LIVE), scans);
        assertEquals(List.of("TotoI"), lib.characters().stream().map(c -> c.name()).toList());
    }

    @Test
    void relectureSiChangeApresChangementDeLangue() {
        SaveLibrary lib = listened();
        lib.refresh(ScanResult.MANUAL);

        settings.update(null, "fr", null, null, null, null);

        assertTrue(lib.refreshIfChanged(ScanResult.LIVE));
        assertEquals(List.of(ScanResult.MANUAL, ScanResult.LIVE), scans);
    }

    @Test
    void relectureSiChangeIgnoreUnDossierOuUnLienCasseNommesCommeUneSauvegarde() throws IOException {
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        SaveLibrary lib = listened();
        lib.refresh(ScanResult.MANUAL);

        Files.createDirectories(saves.resolve("Dossier.d2s"));
        Files.createSymbolicLink(saves.resolve("Fantome.d2s"), tmp.resolve("absent.d2s"));

        assertFalse(lib.refreshIfChanged(ScanResult.LIVE));
        lib.refresh(ScanResult.MANUAL);
        assertEquals(List.of("Lydia"), lib.characters().stream().map(c -> c.name()).toList());
    }

    @Test
    void relectureSiChangeRienSiLeDossierNExistePas() {
        settings.update(tmp.resolve("absent").toString(), null, null, null, null, null);
        SaveLibrary lib = listened();
        lib.refresh(ScanResult.MANUAL);

        assertFalse(lib.rootExists());
        assertFalse(lib.refreshIfChanged(ScanResult.LIVE));
        assertEquals(List.of(), lib.folders());
    }

    @Test
    void dossierIllisibleRelitSansPersonnage() throws IOException {
        assumeTrue(posix(saves));
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        SaveLibrary lib = listened();
        lib.refresh(ScanResult.MANUAL);
        Set<PosixFilePermission> before = Files.getPosixFilePermissions(saves);
        Files.setPosixFilePermissions(saves, PosixFilePermissions.fromString("-wx------"));
        try {
            assertTrue(lib.refreshIfChanged(ScanResult.LIVE));
            assertEquals(List.of(), lib.characters());
            assertEquals(List.of(), lib.folders());
        } finally {
            Files.setPosixFilePermissions(saves, before);
        }
    }

    @Test
    void dossierDArchiveIllisibleIgnore() throws IOException {
        assumeTrue(posix(saves));
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        Path archive = Files.createDirectories(saves.resolve("Mules"));
        Files.write(archive.resolve("TotoI.d2s"), reference("TotoI.d2s"));
        SaveLibrary lib = listened();
        lib.refresh(ScanResult.MANUAL);
        Set<PosixFilePermission> before = Files.getPosixFilePermissions(archive);
        Files.setPosixFilePermissions(archive, PosixFilePermissions.fromString("-wx------"));
        try {
            // TotoI n'est plus lisible : l'empreinte change
            assertTrue(lib.refreshIfChanged(ScanResult.LIVE));
            assertEquals(List.of("Lydia"), lib.characters().stream().map(c -> c.name()).toList());
            assertEquals(List.of(""), lib.folders().stream().map(f -> f.name()).toList());
            assertFalse(lib.refreshIfChanged(ScanResult.LIVE));
        } finally {
            Files.setPosixFilePermissions(archive, before);
        }
    }
}
