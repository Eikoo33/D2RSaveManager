package d2r.savemanager.web;

import java.util.List;
import java.util.Map;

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

import d2r.savemanager.config.AppSettings;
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

    public ApiController(AppSettings settings, SaveLibrary library, ArchiveService archives, GameProcess game,
                         ScanScheduler scheduler, ScanStore store) {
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
                               String muleRegex) {
    }

    @GetMapping("/settings")
    public SettingsBody getSettings() {
        return new SettingsBody(settings.savesDir().toString(), settings.language().name().toLowerCase(),
                settings.itemLanguage().name().toLowerCase(), settings.scanIntervalMinutes(), settings.muleRegex());
    }

    @PutMapping("/settings")
    public SettingsBody updateSettings(@RequestBody SettingsBody body) {
        int previousInterval = settings.scanIntervalMinutes();
        // un changement de dossier ou d'une des deux langues déclenche un nouveau scan au prochain accès
        settings.update(body.savesDir(), body.language(), body.itemLanguage(), body.scanIntervalMinutes(), body.muleRegex());
        if (settings.scanIntervalMinutes() != previousInterval) {
            scheduler.reschedule();
        }
        return getSettings();
    }

    /** Historique des derniers scans (50 au plus), du plus récent au plus ancien. */
    @GetMapping("/scans")
    public List<ScanRun> scans() {
        return store.history();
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
