package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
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
import java.util.Map;
import java.util.Set;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.Models.CharacterDetail;
import d2r.savemanager.library.Models.CharacterInfo;
import d2r.savemanager.library.Models.OccupiedCells;
import d2r.savemanager.library.Models.StashInfo;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.D2sParser;
import d2r.savemanager.parser.TestSaves;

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
    void aPotionInTheInventoryIsHiddenButItsCellIsReturned() throws IOException {
        Files.write(saves.resolve("Potion.d2s"), TestSaves.characterWithCompactItem("hp1", 3, 2));

        CharacterDetail detail = library.character(null, "Potion");

        assertTrue(detail.items().isEmpty());
        assertEquals(List.of(new OccupiedCells("inventory", 3, 2, 1, 1)), detail.hiddenCells());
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

    // --- dossiers d'archive et fichiers des personnages ---

    @Test
    void dossiersDArchiveTriesSansTenirCompteDeLaCasse() throws IOException {
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        Files.write(Files.createDirectories(saves.resolve("mules")).resolve("TotoI.d2s"), reference("TotoI.d2s"));
        Files.write(Files.createDirectories(saves.resolve("Archives")).resolve("Eikar.d2s"), reference("Eikar.d2s"));
        Files.createDirectories(saves.resolve("Beta"));
        SaveLibrary lib = listened();

        assertEquals(List.of("", "Archives", "Beta", "mules"), lib.folders().stream().map(f -> f.name()).toList());
        assertEquals(List.of("Lydia", "Eikar", "TotoI"), lib.characters().stream().map(c -> c.name()).toList());
        // l'empreinte rapide parcourt les dossiers dans le même ordre que le scan
        assertFalse(lib.refreshIfChanged(ScanResult.LIVE));
        assertEquals(List.of(ScanResult.STARTUP), scans);
    }

    @Test
    void fichiersDuPersonnageSansExtensionNiFiltre() throws IOException {
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        for (String name : List.of("Lydia.key", "Lydia.ma0", "lydia.ctl", "Lydia", "Lydia.fltr", "Lydia.MA0.FLTR",
                "Lydiane.key")) {
            Files.writeString(saves.resolve(name), "x");
        }

        assertEquals(List.of("Lydia.d2s", "Lydia.key", "Lydia.ma0", "lydia.ctl"),
                library.characters().get(0).files());
    }

    @Test
    void nombreDePersonnagesParDossier() throws IOException {
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        Path mules = Files.createDirectories(saves.resolve("Mules"));
        Files.write(mules.resolve("TotoI.d2s"), reference("TotoI.d2s"));
        Files.write(mules.resolve("MuleItemIII.d2s"), reference("MuleItemIII.d2s"));
        Files.createDirectories(saves.resolve("Vide"));

        assertEquals(Map.of("", 1, "Mules", 2), library.archiveCounts());
    }

    @Test
    void personnageActifSansDossierEtNomInsensibleALaCasse() throws IOException {
        Files.write(saves.resolve("Lydia.d2s"), reference("Lydia.d2s"));
        Files.write(Files.createDirectories(saves.resolve("Mules")).resolve("TotoI.d2s"), reference("TotoI.d2s"));

        assertEquals("/Lydia", library.character(null, "lydia").character().id());
        assertEquals("Mules/TotoI", library.character("mules", "TOTOI").character().id());
        NotFoundException e = assertThrows(NotFoundException.class, () -> library.character(null, "TotoI"));
        assertEquals("Character not found: TotoI", e.getMessage());
    }

    @Test
    void personnageIllisibleDansUneArchive() throws IOException {
        Files.writeString(Files.createDirectories(saves.resolve("Mules")).resolve("Casse.d2s"), "pas une sauvegarde");

        CharacterInfo info = library.characters().get(0);

        assertEquals("Mules/Casse", info.id());
        assertTrue(info.archived());
        assertNotNull(info.error());
        assertEquals(-1, info.classId());
    }

    // --- personnages : emplacements, classe, version du jeu, potions ---

    /** rune Ral compacte : mode, emplacement porté, colonne, ligne, page de rangement */
    private static byte[] ral(int mode, int bodyLocation, int x, int y, int storePage) {
        return TestSaves.compactItem("r08", mode, bodyLocation, x, y, storePage);
    }

    /** personnage dont les objets occupent chaque emplacement possible, mercenaire, cadavre et golem compris */
    private static byte[] everyLocation() {
        byte[] items = TestSaves.itemList(ral(1, 1, 0, 0, -1), ral(1, 0, 0, 0, -1), ral(1, 13, 0, 0, -1),
                ral(2, 0, 1, 0, -1), ral(4, 0, 0, 0, -1), ral(0, 0, 2, 3, 0), ral(0, 0, 1, 2, 3), ral(0, 0, 4, 5, 4),
                ral(0, 0, 0, 0, 1));
        return TestSaves.character(3, 3, items, new byte[][] {ral(0, 0, 7, 0, 0)},
                new byte[][] {ral(1, 4, 0, 0, -1)}, ral(1, 4, 0, 0, -1));
    }

    /** emplacement, libellé et position de chaque objet du personnage */
    private List<String> locations(String name) {
        return library.character(null, name).items().stream()
                .map(r -> r.location() + " | " + r.locationLabel() + " | " + r.x() + "," + r.y()).toList();
    }

    @Test
    void emplacementsDesObjetsDuPersonnage() throws IOException {
        Files.write(saves.resolve("Partout.d2s"), everyLocation());

        // un emplacement porté hors des valeurs du jeu (fichier abîmé) est inconnu
        assertEquals(List.of("equipped | Equipped — Head | 1,0", "equipped | Equipped — ? | 0,0",
                "equipped | Equipped — ? | 13,0", "belt | Belt | 1,0", "cursor | Cursor | 0,0",
                "inventory | Inventory | 2,3", "cube | Horadric Cube | 1,2", "stash | Personal stash | 4,5",
                "other | Other | 0,0", "mercenary | Mercenary | 4,0", "corpse | Corpse | 7,0",
                "golem | Iron golem | 4,0"), locations("Partout"));
    }

    @Test
    void emplacementsDesObjetsDuPersonnageEnFrancais() throws IOException {
        Files.write(saves.resolve("Partout.d2s"), everyLocation());
        settings.update(null, "fr", null, null, null, null);

        assertEquals(List.of("equipped | Équipé — Tête | 1,0", "equipped | Équipé — ? | 0,0",
                "equipped | Équipé — ? | 13,0", "belt | Ceinture (potions) | 1,0", "cursor | Curseur | 0,0",
                "inventory | Inventaire | 2,3", "cube | Cube horadrique | 1,2", "stash | Coffre personnel | 4,5",
                "other | Autre | 0,0", "mercenary | Mercenaire | 4,0", "corpse | Cadavre | 7,0",
                "golem | Golem de fer | 4,0"), locations("Partout"));
    }

    @Test
    void classeEtVersionDuJeu() throws IOException {
        byte[] items = TestSaves.itemList();
        Files.write(saves.resolve("Classique.d2s"), TestSaves.character(0, 1, items, new byte[0][], new byte[0][], null));
        Files.write(saves.resolve("Lod.d2s"), TestSaves.character(4, 2, items, new byte[0][], new byte[0][], null));
        Files.write(saves.resolve("Warlock.d2s"), TestSaves.character(7, 3, items, new byte[0][], new byte[0][], null));
        // classe et version du jeu hors des valeurs connues (fichier abîmé ou plus récent)
        Files.write(saves.resolve("Inconnu.d2s"), TestSaves.character(8, 4, items, new byte[0][], new byte[0][], null));

        assertEquals(List.of("Classique Amazon 1 Classic", "Inconnu ? 4 ", "Lod Barbarian 2 Lord of Destruction",
                "Warlock Warlock 3 Reign of the Warlock"), classesAndVersions());
        settings.update(null, "fr", null, null, null, null);
        assertEquals("Classique Amazone 1 Classique", classesAndVersions().get(0));
    }

    private List<String> classesAndVersions() {
        return library.characters().stream()
                .map(c -> c.name() + " " + c.className() + " " + c.gameVersion() + " " + c.gameVersionLabel())
                .toList();
    }

    @Test
    void potionsDuCubeEtDuCoffrePersonnelMasqueesAvecLeursCases() throws IOException {
        byte[] items = TestSaves.itemList(TestSaves.compactItem("hp1", 0, 0, 1, 2, 3),
                TestSaves.compactItem("mp2", 0, 0, 4, 5, 4), TestSaves.compactItem("rvl", 2, 0, 3, 0, -1),
                ral(0, 0, 0, 0, 0));
        Files.write(saves.resolve("Potions.d2s"), TestSaves.character(3, 3, items, new byte[0][], new byte[0][], null));

        CharacterDetail detail = library.character(null, "Potions");

        // la potion de la ceinture est masquée, mais n'occupe aucune case d'une grille
        assertEquals(List.of("r08"), detail.items().stream().map(r -> r.item().code()).toList());
        assertEquals(List.of(new OccupiedCells("cube", 1, 2, 1, 1), new OccupiedCells("stash", 4, 5, 1, 1)),
                detail.hiddenCells());
        assertEquals(1, detail.character().itemCount());
    }

    // --- coffres partagés : noms, dossiers d'archive, onglets ---

    /** coffre partagé d'un seul onglet normal, vide */
    private static byte[] emptyStash() {
        return TestSaves.stashTab(D2iParser.TAB_NORMAL, 0, TestSaves.itemList());
    }

    @Test
    void nomDuCoffreSelonLeModeEtLeFormat() throws IOException {
        for (String file : List.of("ModernSharedStashSoftCoreV2.d2i", "ModernSharedStashHardCoreV2.d2i",
                "SharedStashHardCoreV2.d2i")) {
            Files.write(saves.resolve(file), emptyStash());
        }

        assertEquals(List.of("Shared stash HC", "Shared stash SC", "Shared stash HC (legacy)"),
                library.stashes().stream().map(StashInfo::name).toList());
        settings.update(null, "fr", null, null, null, null);
        assertEquals(List.of("Coffre partagé HC", "Coffre partagé SC", "Coffre partagé HC (ancien format)"),
                library.stashes().stream().map(StashInfo::name).toList());
    }

    @Test
    void coffresDUnDossierDArchive() throws IOException {
        assumeTrue(posix(saves));
        Path mules = Files.createDirectories(saves.resolve("Mules"));
        Files.write(mules.resolve("ModernSharedStashSoftCoreV2.d2i"), emptyStash());
        Path unreadable = mules.resolve("SharedStashSoftCoreV2.d2i");
        Files.write(unreadable, emptyStash());
        Files.setPosixFilePermissions(unreadable, PosixFilePermissions.fromString("-w-------"));

        List<StashInfo> stashes = library.stashes();

        assertEquals(List.of("Mules/ModernSharedStashSoftCoreV2.d2i", "Mules/SharedStashSoftCoreV2.d2i"),
                stashes.stream().map(StashInfo::id).toList());
        assertTrue(stashes.stream().allMatch(StashInfo::archived));
        assertEquals(null, stashes.get(0).error());
        assertNotNull(stashes.get(1).error());
    }

    @Test
    void ongletIllisibleSignaleSonErreur() throws IOException {
        byte[] unreadable = {'X', 'X', 0, 0};
        Files.write(saves.resolve("ModernSharedStashSoftCoreV2.d2i"), TestSaves.concat(
                TestSaves.stashTab(D2iParser.TAB_NORMAL, 0, unreadable),
                TestSaves.stashTab(D2iParser.TAB_MATERIALS, 0, TestSaves.itemList())));
        Files.write(saves.resolve("ModernSharedStashHardCoreV2.d2i"), TestSaves.concat(
                TestSaves.stashTab(D2iParser.TAB_NORMAL, 0, TestSaves.itemList()),
                TestSaves.stashTab(D2iParser.TAB_MATERIALS, 0, unreadable)));

        List<StashInfo> stashes = library.stashes();

        assertEquals(List.of("HardCore", "SoftCore"), stashes.stream()
                .map(st -> st.file().contains("Hard") ? "HardCore" : "SoftCore").toList());
        assertEquals("Item section expected (JM), found 0x5858", stashes.get(0).error());
        assertEquals("Item section expected (JM), found 0x5858", stashes.get(1).error());
        assertEquals(List.of(1, 1), stashes.stream().map(StashInfo::normalTabs).toList());
        assertTrue(stashes.stream().allMatch(StashInfo::materialsTab));
    }

    @Test
    void pileDeLOngletMateriauxSansTailleDePile() throws IOException {
        // une pile compte sa taille, à défaut la quantité de l'objet, à défaut un ; une pile vide n'est pas listée
        Files.write(saves.resolve(STASH), TestSaves.stashTab(D2iParser.TAB_MATERIALS, 0, TestSaves.itemList(
                TestSaves.stackedItem("r01", 0, 0, 5), TestSaves.compactItem("r02", 0, 0, 1, 0, 0),
                TestSaves.completeItem("key", 2, 7), TestSaves.stackedItem("r03", 2, 0, 0))));

        StashInfo stash = library.stashes().get(0);

        assertEquals(List.of("stash-runes r01 5", "stash-runes r02 1", "stash-materials key 7"),
                library.ownerItems(stash.id()).stream()
                        .map(r -> r.location() + " " + r.item().code() + " " + r.item().quantity()).toList());
        assertEquals(6, stash.runes());
        assertEquals(7, stash.materials());
        assertEquals(3, stash.itemCount());
    }
}
