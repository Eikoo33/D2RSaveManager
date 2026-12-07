package d2r.savemanager.web;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.InputStream;
import java.lang.reflect.Proxy;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.time.Instant;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Optional;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.springframework.data.domain.PageImpl;
import org.springframework.data.domain.Pageable;

import d2r.savemanager.backup.BackupRun;
import d2r.savemanager.backup.BackupRunRepository;
import d2r.savemanager.backup.BackupScheduler;
import d2r.savemanager.backup.BackupService;
import d2r.savemanager.backup.GitSync;
import d2r.savemanager.config.AppSettings;
import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.ArchiveService;
import d2r.savemanager.library.ArchiveService.CharacterRef;
import d2r.savemanager.library.ArchiveService.MoveResult;
import d2r.savemanager.library.ConflictException;
import d2r.savemanager.library.GameProcess;
import d2r.savemanager.library.Models.CharacterDetail;
import d2r.savemanager.library.Models.CharacterInfo;
import d2r.savemanager.library.Models.FolderInfo;
import d2r.savemanager.library.Models.ItemGroup;
import d2r.savemanager.library.Models.ItemPage;
import d2r.savemanager.library.Models.ItemRecord;
import d2r.savemanager.library.Models.SetInfo;
import d2r.savemanager.library.Models.SetOwner;
import d2r.savemanager.library.Models.StashInfo;
import d2r.savemanager.library.Models.Status;
import d2r.savemanager.library.Models.UniqueInfo;
import d2r.savemanager.library.NotFoundException;
import d2r.savemanager.library.SaveLibrary;
import d2r.savemanager.library.ScanResult;
import d2r.savemanager.library.ScanScheduler;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.D2sParser;
import d2r.savemanager.persistence.ScanRun;
import d2r.savemanager.persistence.ScanRunRepository;
import d2r.savemanager.persistence.ScanStore;
import d2r.savemanager.web.ApiController.FolderBody;
import d2r.savemanager.web.ApiController.MoveBody;
import d2r.savemanager.web.ApiController.RunPage;
import d2r.savemanager.web.ApiController.SettingsBody;

/**
 * Routes de l'API appelées directement, sans Spring : vrais services (bibliothèque, archivage, ordonnanceurs) sur une
 * copie des sauvegardes de référence dans un dossier temporaire, dépôts des historiques simulés en mémoire.
 */
class ApiControllerTest {

    /** données du jeu : longues à charger, partagées par tous les tests de la classe */
    private static final GameData DATA = new GameData();
    /** personnages de référence (src/test/resources/saves/), tous à la racine du dossier copié */
    private static final List<String> CHARACTERS = List.of("Eikar", "Lydia", "Mule-OneHand", "MuleItemIII",
            "MuleItemV", "MuleItemVI", "TotoI");
    private static final String STASH = "ModernSharedStashSoftCoreV2.d2i";

    @TempDir
    Path tmp;

    private Path saves;
    private AppSettings settings;
    private SaveLibrary library;
    private ScanScheduler scanScheduler;
    private BackupScheduler backupScheduler;
    private ApiController api;
    /** historiques en mémoire (dépôts simulés) */
    private final List<BackupRun> backupRuns = new ArrayList<>();
    private final List<ScanRun> scanRuns = new ArrayList<>();
    /** dernière page demandée à un dépôt */
    private Pageable lastPageable;
    /** état du faux processus du jeu */
    private boolean gameRunning;

    @BeforeEach
    void setUp() throws IOException {
        saves = Files.createDirectories(tmp.resolve("saves"));
        for (String name : CHARACTERS) {
            Files.write(saves.resolve(name + ".d2s"), reference(name + ".d2s"));
        }
        Files.write(saves.resolve(STASH), reference(STASH));
        settings = new AppSettings(saves.toString(), "en", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
        GameProcess game = new GameProcess() {
            @Override
            public boolean isRunning() {
                return gameRunning;
            }
        };
        library = new SaveLibrary(settings, DATA, new D2sParser(DATA), new D2iParser(DATA), new ItemDescriber(DATA),
                List.of());
        ArchiveService archives = new ArchiveService(settings, library, game);
        scanScheduler = new ScanScheduler(settings, library, game);
        ScanStore store = new ScanStore(repository(ScanRunRepository.class, scanRuns), null, null);
        GitSync git = new GitSync("", settings);
        BackupService backups = new BackupService(settings, repository(BackupRunRepository.class, backupRuns), git);
        backupScheduler = new BackupScheduler(settings, backups, game);
        api = new ApiController(settings, library, archives, game, scanScheduler, store, backups, backupScheduler,
                git);
    }

    @AfterEach
    void tearDown() {
        scanScheduler.stop();
        backupScheduler.stop();
        Language.setCurrent(Language.EN);
    }

    /** octets d'une sauvegarde de référence */
    private static byte[] reference(String name) throws IOException {
        try (InputStream in = ApiControllerTest.class.getResourceAsStream("/saves/" + name)) {
            return in.readAllBytes();
        }
    }

    /**
     * Dépôt simulé sur une liste : {@code save} ajoute, {@code findTopByOrderByIdDesc} rend le dernier,
     * {@code findAll(Pageable)} découpe la liste et retient la page demandée.
     */
    @SuppressWarnings("unchecked")
    private <R, T> R repository(Class<R> type, List<T> rows) {
        return (R) Proxy.newProxyInstance(getClass().getClassLoader(), new Class<?>[] {type},
                (proxy, method, args) -> switch (method.getName()) {
                    case "save" -> {
                        rows.add((T) args[0]);
                        yield args[0];
                    }
                    case "findTopByOrderByIdDesc" -> rows.isEmpty() ? Optional.empty() : Optional.of(rows.getLast());
                    case "findAll" -> {
                        Pageable p = (Pageable) args[0];
                        lastPageable = p;
                        int from = (int) Math.min(rows.size(), p.getOffset());
                        int to = Math.min(rows.size(), from + p.getPageSize());
                        yield new PageImpl<>(rows.subList(from, to), p, rows.size());
                    }
                    default -> throw new UnsupportedOperationException(method.getName());
                });
    }

    private static CharacterRef ref(String name) {
        return new CharacterRef("", name);
    }

    // ------------------------------------------------------------------ état et réglages

    @Test
    void statusDescribesTheSavesAndTheSettings() {
        Status s = api.status();

        assertEquals(saves.toString(), s.savesDir());
        assertTrue(s.savesDirExists());
        assertEquals("en", s.language());
        assertEquals("en", s.itemLanguage());
        assertFalse(s.gameRunning());
        assertEquals(CHARACTERS.size(), s.characterCount());
        assertEquals(0, s.archivedCount());
        assertEquals(library.itemCount(), s.itemCount());
        assertTrue(s.itemCount() > 0);
        assertEquals(library.scannedAt(), s.scannedAt());
        assertEquals(Long.toHexString(library.fingerprint()), s.revision());
        assertEquals(ScanResult.STARTUP, s.lastScanTrigger());
        assertEquals(10, s.scanIntervalMinutes());
        // le scan périodique n'est pas encore programmé
        assertEquals(0, s.nextScanAt());
        assertEquals("^(Mule|Toto)", s.muleRegex());
        assertFalse(s.liveScan());
    }

    @Test
    void statusCountsArchivedCharactersApart() {
        api.move(new MoveBody(List.of(ref("Lydia"), ref("Eikar")), "Archive", true, null));

        Status s = api.status();

        assertEquals(CHARACTERS.size() - 2, s.characterCount());
        assertEquals(2, s.archivedCount());
    }

    @Test
    void statusGivesTheNextScheduledScan() {
        Instant before = Instant.now();
        api.updateSettings(new SettingsBody(null, null, null, 5, null, null));

        long next = api.status().nextScanAt();

        assertTrue(next >= before.plus(Duration.ofMinutes(5)).toEpochMilli());
        assertTrue(next <= Instant.now().plus(Duration.ofMinutes(5)).toEpochMilli());
    }

    @Test
    void settingsAreReadBack() {
        assertEquals(new SettingsBody(saves.toString(), "en", "en", 10, "^(Mule|Toto)", 2), api.getSettings());
    }

    @Test
    void updatedSettingsAreReturned() {
        Path other = tmp.resolve("other");

        SettingsBody body = api.updateSettings(new SettingsBody(other.toString(), "fr", "fr", 0, "^Stock", 0));

        assertEquals(new SettingsBody(other.toString(), "fr", "fr", 0, "^Stock", 0), body);
        assertEquals(body, api.getSettings());
        // intervalle à 0 : plus de scan périodique
        assertEquals(0, api.status().nextScanAt());
    }

    @Test
    void stoppingTheScheduledScanForgetsTheNextOne() {
        api.updateSettings(new SettingsBody(null, null, null, 5, null, null));

        // seul le scan en continu change : le scan périodique reste programmé
        api.updateSettings(new SettingsBody(null, null, null, null, null, 4));
        assertNotEquals(0, api.status().nextScanAt());
        assertEquals(4, api.getSettings().liveScanSeconds());

        api.updateSettings(new SettingsBody(null, null, null, 0, null, null));
        assertEquals(0, api.status().nextScanAt());
    }

    @Test
    void rescanReadsTheNewSaves() throws IOException {
        api.status();
        Files.delete(saves.resolve("Lydia.d2s"));

        Status s = api.rescan();

        assertEquals(CHARACTERS.size() - 1, s.characterCount());
        assertEquals(ScanResult.MANUAL, s.lastScanTrigger());
    }

    // ------------------------------------------------------------------ historiques

    @Test
    void scanHistoryIsPaged() {
        for (int i = 0; i < 3; i++) {
            scanRuns.add(new ScanRun(Instant.ofEpochMilli(i), 1, ScanResult.MANUAL, saves.toString(), "en", "en",
                    "b", "f", 0, 0, 0, 0));
        }

        RunPage<ScanRun> page = api.scans(1, 2);

        assertEquals(List.of(scanRuns.get(2)), page.items());
        assertEquals(3, page.total());
        assertEquals(1, page.page());
        assertEquals(2, page.size());
    }

    @Test
    void scanHistoryPagesAreBounded() {
        assertEquals(new RunPage<>(List.of(), 0, 0, 1), api.scans(-3, 0));
        assertEquals(new RunPage<>(List.of(), 0, 0, 100), api.scans(0, 500));
    }

    @Test
    void scanHistoryIsReadFromTheMostRecent() {
        api.scans(0, 20);

        assertEquals("id: DESC", lastPageable.getSort().toString());
    }

    @Test
    void backupHistoryIsPagedAndBounded() {
        assertEquals(new RunPage<>(List.of(), 0, 0, 1), api.backupRuns(-1, -5));
        assertEquals(new RunPage<>(List.of(), 0, 2, 100), api.backupRuns(2, 101));
    }

    // ------------------------------------------------------------------ copie des sauvegardes

    @Test
    void theSshKeyOfThePushIsABackupSetting() {
        ApiController.BackupOverview o = api.updateBackup(
                new ApiController.BackupBody(null, null, null, null, null, null, null, " /home/moi/.ssh/id_ed25519 "));
        assertEquals("/home/moi/.ssh/id_ed25519", o.gitSshKey());
        assertEquals("/home/moi/.ssh/id_ed25519", settings.backup().gitSshKey());
        assertEquals("/home/moi/.ssh/id_ed25519", api.backup().gitSshKey());
    }

    @Test
    void anInactiveBackupHasNoNextCopy() {
        ApiController.BackupOverview o = api.backup();

        assertFalse(o.enabled());
        assertEquals(0, o.nextDailyAt());
        assertEquals(0, o.nextGameAt());
        assertNull(o.lastRun());
        assertFalse(o.running());
        assertFalse(o.gameRunning());
    }

    @Test
    void anActiveBackupGivesTheNextDailyCopy() {
        Path backupDir = tmp.resolve("copies");
        Instant before = Instant.now();

        ApiController.BackupOverview o = api.updateBackup(new ApiController.BackupBody(true, backupDir.toString(),
                null, null, "03:30", null, null, null));

        assertTrue(o.enabled());
        assertEquals(backupDir.toString(), o.dir());
        assertEquals("03:30", o.dailyTime());
        assertTrue(o.nextDailyAt() > before.toEpochMilli());
        assertTrue(o.nextDailyAt() <= before.plus(Duration.ofDays(1)).toEpochMilli());
    }

    @Test
    void aManualBackupCopiesTheSavesAndIsRecorded() {
        Path backupDir = tmp.resolve("copies");
        api.updateBackup(new ApiController.BackupBody(null, backupDir.toString(), null, null, null, null, null, null));

        ApiController.BackupOverview o = api.runBackup();

        assertEquals(1, backupRuns.size());
        assertEquals(BackupRun.MANUAL, o.lastRun().getTriggerType());
        assertEquals(CHARACTERS.size() + 1, o.lastRun().getCopiedFiles());
        assertTrue(Files.isRegularFile(Path.of(o.lastRun().getTargetDir()).resolve("Lydia.d2s")));
        assertEquals(List.of(o.lastRun()), api.backupRuns(0, 20).items());
    }

    // ------------------------------------------------------------------ dossiers

    @Test
    void foldersAreCreatedRenamedAndDeleted() {
        List<FolderInfo> created = api.createFolder(new FolderBody("Archive", null, null));
        assertEquals(List.of("", "Archive"), created.stream().map(FolderInfo::name).toList());
        assertEquals(created, api.folders());

        List<FolderInfo> renamed = api.renameFolder("Archive", new FolderBody(null, "Vieux", null));
        assertEquals(List.of("", "Vieux"), renamed.stream().map(FolderInfo::name).toList());

        List<FolderInfo> deleted = api.deleteFolder("Vieux");
        assertEquals(List.of(""), deleted.stream().map(FolderInfo::name).toList());
        assertFalse(Files.exists(saves.resolve("Vieux")));
    }

    @Test
    void renamingWhileTheGameRunsNeedsForce() {
        api.createFolder(new FolderBody("A", null, null));
        gameRunning = true;

        ConflictException refused = assertThrows(ConflictException.class,
                () -> api.renameFolder("A", new FolderBody(null, "B", null)));
        assertEquals("GAME_RUNNING", refused.code());
        assertThrows(ConflictException.class, () -> api.renameFolder("A", new FolderBody(null, "B", false)));
        assertTrue(Files.isDirectory(saves.resolve("A")));

        api.renameFolder("A", new FolderBody(null, "B", true));
        assertTrue(Files.isDirectory(saves.resolve("B")));
        assertFalse(Files.exists(saves.resolve("A")));
    }

    // ------------------------------------------------------------------ personnages

    @Test
    void charactersCanBeFilteredByFolder() {
        api.move(new MoveBody(List.of(ref("Lydia")), "Archive", true, false));

        assertEquals(CHARACTERS.size(), api.characters(null).size());
        assertEquals(List.of("Lydia"), api.characters("Archive").stream().map(CharacterInfo::name).toList());
        assertEquals(CHARACTERS.size() - 1, api.characters("").size());
        assertTrue(api.characters("Inconnu").isEmpty());
    }

    @Test
    void characterDetailListsItsItems() {
        CharacterDetail d = api.character("", "Lydia");

        assertEquals("Lydia", d.character().name());
        assertEquals(library.ownerItems(d.character().id()), d.items());
        assertFalse(d.items().isEmpty());
        assertTrue(d.items().stream().allMatch(r -> r.ownerName().equals("Lydia")));
    }

    @Test
    void unknownCharacterIsNotFound() {
        assertThrows(NotFoundException.class, () -> api.character("", "Personne"));
    }

    @Test
    void moveWithoutTargetGoesBackToTheRoot() {
        api.move(new MoveBody(List.of(ref("Lydia")), "Archive", true, null));

        @SuppressWarnings("unchecked")
        List<MoveResult> moved = (List<MoveResult>) api.move(
                new MoveBody(List.of(new CharacterRef("Archive", "Lydia")), null, null, null)).get("moved");

        assertEquals(1, moved.size());
        assertEquals("Archive", moved.getFirst().from());
        assertEquals("", moved.getFirst().to());
        assertTrue(Files.exists(saves.resolve("Lydia.d2s")));
    }

    @Test
    void moveWhileTheGameRunsNeedsForce() {
        gameRunning = true;
        ConflictException refused = assertThrows(ConflictException.class,
                () -> api.move(new MoveBody(List.of(ref("Eikar")), "Archive", true, null)));
        assertEquals("GAME_RUNNING", refused.code());
        assertTrue(Files.exists(saves.resolve("Eikar.d2s")));

        Map<String, Object> r = api.move(new MoveBody(List.of(ref("Eikar")), "Archive", true, true));

        @SuppressWarnings("unchecked")
        List<MoveResult> moved = (List<MoveResult>) r.get("moved");
        assertEquals(List.of("Eikar"), moved.stream().map(MoveResult::name).toList());
        assertTrue(Files.exists(saves.resolve("Archive").resolve("Eikar.d2s")));
    }

    @Test
    void statusAndBackupTellWhetherTheGameRuns() {
        gameRunning = true;

        assertTrue(api.status().gameRunning());
        assertTrue(api.backup().gameRunning());
    }

    @Test
    void moveIntoAMissingFolderNeedsCreateTarget() {
        assertThrows(RuntimeException.class,
                () -> api.move(new MoveBody(List.of(ref("Eikar")), "Absent", false, null)));
        assertTrue(Files.exists(saves.resolve("Eikar.d2s")));
    }

    @Test
    void moveWithoutCharacterIsRefused() {
        Language.setCurrent(Language.FR);

        IllegalArgumentException none = assertThrows(IllegalArgumentException.class,
                () -> api.move(new MoveBody(null, "Archive", true, null)));
        IllegalArgumentException empty = assertThrows(IllegalArgumentException.class,
                () -> api.move(new MoveBody(List.of(), "Archive", true, null)));

        assertEquals("Aucun personnage sélectionné", none.getMessage());
        assertEquals("Aucun personnage sélectionné", empty.getMessage());
        assertFalse(Files.exists(saves.resolve("Archive")));
    }

    // ------------------------------------------------------------------ coffres partagés

    @Test
    void stashItemsAreThoseOfTheStash() {
        List<StashInfo> stashes = api.stashes();
        assertEquals(1, stashes.size());

        List<ItemRecord> items = api.stash(stashes.getFirst().id());

        assertEquals(stashes.getFirst().itemCount(), items.size());
        assertTrue(items.stream().allMatch(r -> r.ownerId().equals(stashes.getFirst().id())));
        assertTrue(api.stash("inconnu").isEmpty());
    }

    // ------------------------------------------------------------------ objets

    /** toutes les lignes de résultats, sans filtre */
    private List<ItemGroup> allEntries() {
        return api.items(null, null, null, null, "all", null, null, null, "name", 0, 1000).entries();
    }

    @Test
    void itemsWithoutFilterListEveryItem() {
        ItemPage page = api.items(null, null, null, null, "all", null, null, null, "name", 0, 1000);

        assertEquals(library.itemCount(), page.total());
        assertEquals(page.entryTotal(), page.entries().size());
        assertEquals(0, page.page());
        assertEquals(1000, page.size());
    }

    @Test
    void itemsPassEveryFilterToTheSearch() {
        api.move(new MoveBody(List.of(ref("Lydia")), "Archive", true, null));
        String lydia = api.characters("Archive").getFirst().id();

        ItemPage archived = api.items(null, null, null, null, "archived", null, null, null, "name", 0, 1000);
        ItemPage owned = api.items(null, null, null, null, "all", lydia, null, null, "name", 0, 1000);
        ItemPage none = api.items("zzzz-introuvable", "ring", "rin", "unique", "active", lydia, true, 6, "level",
                3, 10);

        assertEquals(api.stash(lydia).size(), archived.total());
        assertEquals(archived.total(), owned.total());
        assertEquals(0, none.total());
        assertEquals(3, none.page());
        assertEquals(10, none.size());
    }

    @Test
    void uniqueListsItsCopies() {
        ItemGroup group = allEntries().stream().filter(g -> g.key().startsWith("unique:")).findFirst().orElseThrow();
        int id = group.items().getFirst().item().uniqueId();

        UniqueInfo u = api.unique(id);

        assertEquals(id, u.id());
        assertEquals(group.items().getFirst().item().name(), u.name());
        assertEquals(group.items().stream().map(ItemRecord::id).sorted().toList(),
                u.owners().stream().map(SetOwner::itemId).sorted().toList());
    }

    @Test
    void unknownUniqueIsNotFound() {
        assertThrows(NotFoundException.class, () -> api.unique(-1));
    }

    @Test
    void setListsItsMembersAndTheirCopies() {
        ItemRecord piece = allEntries().stream().flatMap(g -> g.items().stream())
                .filter(r -> r.item().setKey() != null).findFirst().orElseThrow();

        SetInfo set = api.set(piece.item().setKey());

        assertEquals(piece.item().setKey(), set.key());
        assertTrue(set.members().size() > 1);
        assertTrue(set.members().stream().flatMap(m -> m.owners().stream())
                .anyMatch(o -> o.itemId().equals(piece.id())));
    }

    @Test
    void unknownSetIsNotFound() {
        assertThrows(NotFoundException.class, () -> api.set("inconnu"));
    }
}
