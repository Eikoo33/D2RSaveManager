package d2r.savemanager.web;

import java.util.List;
import java.util.Map;

import org.springframework.data.domain.Page;
import org.springframework.http.HttpStatus;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PatchMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.ResponseStatus;
import org.springframework.web.bind.annotation.RestController;

import d2r.savemanager.backup.BackupRun;
import d2r.savemanager.backup.BackupScheduler;
import d2r.savemanager.backup.BackupService;
import d2r.savemanager.backup.GitSync;
import d2r.savemanager.config.AppSettings;
import d2r.savemanager.config.AppSettings.Backup;
import d2r.savemanager.library.ArchiveService;
import d2r.savemanager.library.ArchiveService.CharacterRef;
import d2r.savemanager.library.ArchiveService.MoveResult;
import d2r.savemanager.library.GameProcess;
import d2r.savemanager.library.Models.CharacterDetail;
import d2r.savemanager.library.Models.CharacterInfo;
import d2r.savemanager.library.Models.FolderInfo;
import d2r.savemanager.library.Models.ItemPage;
import d2r.savemanager.library.Models.SetInfo;
import d2r.savemanager.library.Models.UniqueInfo;
import d2r.savemanager.library.Models.ItemRecord;
import d2r.savemanager.library.Models.StashInfo;
import d2r.savemanager.library.Models.Status;
import d2r.savemanager.library.SaveLibrary;
import d2r.savemanager.library.SaveLibrary.ItemQuery;
import d2r.savemanager.library.ScanResult;
import d2r.savemanager.library.ScanScheduler;
import d2r.savemanager.persistence.ScanRun;
import d2r.savemanager.persistence.ScanStore;
import d2r.savemanager.gamedata.Language;

@RestController
@RequestMapping("/api")
public class ApiController {

    private final AppSettings settings;
    private final SaveLibrary library;
    private final ArchiveService archives;
    private final GameProcess game;
    private final ScanScheduler scheduler;
    private final ScanStore store;
    private final BackupService backups;
    private final BackupScheduler backupScheduler;
    private final GitSync gitSync;

    public ApiController(AppSettings settings, SaveLibrary library, ArchiveService archives, GameProcess game,
                         ScanScheduler scheduler, ScanStore store, BackupService backups,
                         BackupScheduler backupScheduler, GitSync gitSync) {
        this.gitSync = gitSync;
        this.backups = backups;
        this.backupScheduler = backupScheduler;
        this.settings = settings;
        this.library = library;
        this.archives = archives;
        this.game = game;
        this.scheduler = scheduler;
        this.store = store;
    }

    // ------------------------------------------------------------------ état et réglages

    @GetMapping("/status")
    public Status status() {
        List<CharacterInfo> characters = library.characters();
        int archived = (int) characters.stream().filter(CharacterInfo::archived).count();
        return new Status(settings.savesDir().toString(), library.rootExists(),
                settings.language().name().toLowerCase(), settings.itemLanguage().name().toLowerCase(), game.isRunning(),
                characters.size() - archived, archived, library.itemCount(), library.scannedAt(),
                Long.toHexString(library.fingerprint()), library.lastTrigger(), settings.scanIntervalMinutes(),
                scheduler.nextRun() == null ? 0 : scheduler.nextRun().toEpochMilli(), settings.muleRegex(),
                scheduler.isLive());
    }

    /** {@code language} : langue de l'interface ; {@code itemLanguage} : langue des objets */
    public record SettingsBody(String savesDir, String language, String itemLanguage, Integer scanIntervalMinutes,
                               String muleRegex, Integer liveScanSeconds) {
    }

    @GetMapping("/settings")
    public SettingsBody getSettings() {
        return new SettingsBody(settings.savesDir().toString(), settings.language().name().toLowerCase(),
                settings.itemLanguage().name().toLowerCase(), settings.scanIntervalMinutes(), settings.muleRegex(),
                settings.liveScanSeconds());
    }

    @PutMapping("/settings")
    public SettingsBody updateSettings(@RequestBody SettingsBody body) {
        int previousInterval = settings.scanIntervalMinutes();
        int previousLive = settings.liveScanSeconds();
        // un changement de dossier ou d'une des deux langues déclenche un nouveau scan au prochain accès
        settings.update(body.savesDir(), body.language(), body.itemLanguage(), body.scanIntervalMinutes(), body.muleRegex(),
                body.liveScanSeconds());
        if (settings.scanIntervalMinutes() != previousInterval) {
            scheduler.reschedule();
        }
        if (settings.liveScanSeconds() != previousLive) {
            scheduler.rescheduleLive();
        }
        return getSettings();
    }

    // ------------------------------------------------------------------ copie des sauvegardes

    /**
     * Réglages et état de la copie des sauvegardes ; {@code lastRun} : dernière copie, ou null ; {@code gitRepo} :
     * dépôt git qui contient le dossier des sauvegardes (détecté même si l'option {@code git} est désactivée).
     */
    public record BackupOverview(boolean enabled, String dir, boolean onStartup, int gameIntervalMinutes,
                                 String dailyTime, boolean git, String gitMessage, String gitSshKey, boolean running,
                                 boolean gameRunning, long nextDailyAt, long nextGameAt, BackupRun lastRun,
                                 GitSync.Repo gitRepo) {
    }

    /** Page d'un historique : {@code items} du plus récent au plus ancien, {@code total} sur toutes les pages. */
    public record RunPage<T>(List<T> items, long total, int page, int size) {

        static <T> RunPage<T> of(Page<T> p) {
            return new RunPage<>(p.getContent(), p.getTotalElements(), p.getNumber(), p.getSize());
        }
    }

    /** taille de page bornée à 1–100, page ≥ 0 */
    private static int pageSize(int size) {
        return Math.max(1, Math.min(100, size));
    }

    public record BackupBody(Boolean enabled, String dir, Boolean onStartup, Integer gameIntervalMinutes,
                             String dailyTime, Boolean git, String gitMessage, String gitSshKey) {
    }

    @GetMapping("/backup")
    public BackupOverview backup() {
        Backup b = settings.backup();
        return new BackupOverview(b.enabled(), b.dir(), b.onStartup(), b.gameIntervalMinutes(), b.dailyTime(), b.git(),
                b.gitMessage(), b.gitSshKey(), backups.isRunning(), game.isRunning(),
                epochMilli(backupScheduler.nextDailyAt()),
                epochMilli(backupScheduler.nextGameAt()), backups.last(),
                gitSync.detectCached(settings.savesDir().toAbsolutePath().normalize()));
    }

    /** Historique des copies, page par page (20 par défaut, 100 au plus). */
    @GetMapping("/backup/runs")
    public RunPage<BackupRun> backupRuns(@RequestParam(defaultValue = "0") int page,
                                         @RequestParam(defaultValue = "20") int size) {
        return RunPage.of(backups.history(Math.max(0, page), pageSize(size)));
    }

    @PutMapping("/backup")
    public BackupOverview updateBackup(@RequestBody BackupBody body) {
        settings.updateBackup(body.enabled(), body.dir(), body.onStartup(), body.gameIntervalMinutes(), body.dailyTime(),
                body.git(), body.gitMessage(), body.gitSshKey());
        backupScheduler.rescheduleDaily();
        return backup();
    }

    /** Copie immédiate (même si la copie automatique est désactivée), dans le dossier daté du jour. */
    @PostMapping("/backup/run")
    public BackupOverview runBackup() {
        backups.run(BackupRun.MANUAL);
        return backup();
    }

    private static long epochMilli(java.time.Instant instant) {
        return instant == null ? 0 : instant.toEpochMilli();
    }

    /** Historique des scans, page par page (20 par défaut, 100 au plus), du plus récent au plus ancien. */
    @GetMapping("/scans")
    public RunPage<ScanRun> scans(@RequestParam(defaultValue = "0") int page,
                                  @RequestParam(defaultValue = "20") int size) {
        return RunPage.of(store.history(Math.max(0, page), pageSize(size)));
    }

    @PostMapping("/rescan")
    public Status rescan() {
        library.refresh(ScanResult.MANUAL);
        return status();
    }

    // ------------------------------------------------------------------ dossiers

    @GetMapping("/folders")
    public List<FolderInfo> folders() {
        return library.folders();
    }

    public record FolderBody(String name, String newName, Boolean force) {
    }

    @PostMapping("/folders")
    @ResponseStatus(HttpStatus.CREATED)
    public List<FolderInfo> createFolder(@RequestBody FolderBody body) {
        archives.createFolder(body.name());
        return library.folders();
    }

    @PatchMapping("/folders/{name}")
    public List<FolderInfo> renameFolder(@PathVariable String name, @RequestBody FolderBody body) {
        archives.renameFolder(name, body.newName(), Boolean.TRUE.equals(body.force()));
        return library.folders();
    }

    @DeleteMapping("/folders/{name}")
    public List<FolderInfo> deleteFolder(@PathVariable String name) {
        archives.deleteFolder(name);
        return library.folders();
    }

    // ------------------------------------------------------------------ personnages

    @GetMapping("/characters")
    public List<CharacterInfo> characters(@RequestParam(required = false) String folder) {
        List<CharacterInfo> all = library.characters();
        if (folder == null) {
            return all;
        }
        return all.stream().filter(c -> c.folder().equals(folder)).toList();
    }

    @GetMapping("/character")
    public CharacterDetail character(@RequestParam(defaultValue = "") String folder, @RequestParam String name) {
        return library.character(folder, name);
    }

    public record MoveBody(List<CharacterRef> characters, String target, Boolean createTarget, Boolean force) {
    }

    @PostMapping("/characters/move")
    public Map<String, Object> move(@RequestBody MoveBody body) {
        if (body.characters() == null || body.characters().isEmpty()) {
            throw new IllegalArgumentException(Language.tr("No character selected", "Aucun personnage sélectionné"));
        }
        List<MoveResult> moved = archives.move(body.characters(), body.target() == null ? "" : body.target(),
                Boolean.TRUE.equals(body.createTarget()), Boolean.TRUE.equals(body.force()));
        return Map.of("moved", moved);
    }

    // ------------------------------------------------------------------ coffres partagés

    @GetMapping("/stashes")
    public List<StashInfo> stashes() {
        return library.stashes();
    }

    @GetMapping("/stash")
    public List<ItemRecord> stash(@RequestParam String id) {
        return library.ownerItems(id);
    }

    // ------------------------------------------------------------------ objets

    @GetMapping("/unique")
    public UniqueInfo unique(@RequestParam int id) {
        return library.uniqueInfo(id);
    }

    @GetMapping("/set")
    public SetInfo set(@RequestParam String key) {
        return library.setInfo(key);
    }

    @GetMapping("/items")
    public ItemPage items(@RequestParam(required = false) String q,
                          @RequestParam(required = false) String category,
                          @RequestParam(required = false) String code,
                          @RequestParam(required = false) String quality,
                          @RequestParam(defaultValue = "all") String scope,
                          @RequestParam(required = false) String owner,
                          @RequestParam(required = false) Boolean ethereal,
                          @RequestParam(required = false) Integer minSockets,
                          @RequestParam(defaultValue = "name") String sort,
                          @RequestParam(defaultValue = "0") int page,
                          @RequestParam(defaultValue = "100") int size) {
        return library.searchItems(new ItemQuery(q, category, code, quality, scope, owner, ethereal, minSockets, sort,
                page, size));
    }
}
