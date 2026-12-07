package d2r.savemanager.web;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.lang.reflect.Proxy;
import java.nio.file.Path;
import java.util.Optional;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.backup.BackupRunRepository;
import d2r.savemanager.backup.BackupScheduler;
import d2r.savemanager.backup.BackupService;
import d2r.savemanager.backup.GitSync;
import d2r.savemanager.config.AppSettings;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.GameProcess;

/** Routes de l'API appelées directement, avec de faux collaborateurs (null quand la route ne s'en sert pas). */
class ApiControllerTest {

    @TempDir
    Path tmp;

    private AppSettings settings;
    private BackupScheduler backupScheduler;
    private ApiController api;

    @BeforeEach
    void setUp() {
        settings = new AppSettings(tmp.resolve("saves").toString(), "en", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
        // dépôt factice : aucune copie enregistrée
        BackupRunRepository runs = (BackupRunRepository) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[] {BackupRunRepository.class}, (proxy, method, args) -> Optional.empty());
        GitSync git = new GitSync("", settings);
        GameProcess game = new GameProcess() {
            @Override
            public boolean isRunning() {
                return false;
            }
        };
        BackupService backups = new BackupService(settings, runs, git);
        backupScheduler = new BackupScheduler(settings, backups, game);
        api = new ApiController(settings, null, null, game, null, null, backups, backupScheduler, git);
    }

    @AfterEach
    void tearDown() {
        backupScheduler.stop();
        Language.setCurrent(Language.EN);
    }

    @Test
    void theSshKeyOfThePushIsABackupSetting() {
        ApiController.BackupOverview o = api.updateBackup(
                new ApiController.BackupBody(null, null, null, null, null, null, null, " /home/moi/.ssh/id_ed25519 "));
        assertEquals("/home/moi/.ssh/id_ed25519", o.gitSshKey());
        assertEquals("/home/moi/.ssh/id_ed25519", settings.backup().gitSshKey());
        assertEquals("/home/moi/.ssh/id_ed25519", api.backup().gitSshKey());
    }
}
