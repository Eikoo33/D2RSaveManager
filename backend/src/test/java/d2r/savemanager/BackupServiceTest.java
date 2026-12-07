package d2r.savemanager;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.lang.reflect.Proxy;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.FileTime;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.backup.BackupRun;
import d2r.savemanager.backup.BackupRunRepository;
import d2r.savemanager.backup.BackupService;
import d2r.savemanager.backup.GitSync;
import d2r.savemanager.config.AppSettings;
import d2r.savemanager.gamedata.Language;

/** Copie des sauvegardes : dossier daté, copie des seuls fichiers nouveaux ou modifiés, rien de supprimé. */
class BackupServiceTest {

    @TempDir
    Path tmp;

    /** le constructeur d'AppSettings passe la langue courante en français */
    @AfterEach
    void resetLanguage() {
        Language.setCurrent(Language.EN);
    }

    private AppSettings settings(Path saves) {
        return new AppSettings(saves.toString(), "fr", "en", tmp.resolve("settings.json").toString(), 10,
                "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
    }

    @Test
    void copiesOnlyNewOrModifiedFiles() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        Files.writeString(saves.resolve("Azula.d2s"), "v1");
        Files.createDirectories(saves.resolve("Archive"));
        Files.writeString(saves.resolve("Archive/MuleA.d2s"), "mule");
        Files.createDirectories(saves.resolve(".git"));
        Files.writeString(saves.resolve(".git/HEAD"), "ref");
        Path backups = tmp.resolve("backups");
        AppSettings settings = settings(saves);
        settings.updateBackup(true, backups.toString(), null, null, null, null, null, null);
        // dépôt factice : save renvoie l'entité, le reste ne fait rien
        BackupRunRepository repo = (BackupRunRepository) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[] {BackupRunRepository.class},
                (proxy, method, args) -> method.getName().equals("save") ? args[0] : null);
        BackupService service = new BackupService(settings, repo, new GitSync("", settings));

        Path day = backups.resolve(LocalDate.now().format(DateTimeFormatter.BASIC_ISO_DATE));
        BackupRun first = service.run(BackupRun.MANUAL);
        assertNull(first.getError());
        assertTrue(first.isCreatedFolder());
        assertEquals(2, first.getCopiedFiles());
        assertEquals("v1", Files.readString(day.resolve("Azula.d2s")));
        assertEquals("mule", Files.readString(day.resolve("Archive/MuleA.d2s")));
        assertFalse(Files.exists(day.resolve(".git")));

        BackupRun second = service.run(BackupRun.MANUAL);
        assertFalse(second.isCreatedFolder());
        assertEquals(0, second.getCopiedFiles());
        assertEquals(2, second.getUnchangedFiles());

        Files.writeString(saves.resolve("Azula.d2s"), "v2 plus long");
        Files.setLastModifiedTime(saves.resolve("Azula.d2s"), FileTime.fromMillis(System.currentTimeMillis() + 5000));
        Files.delete(saves.resolve("Archive/MuleA.d2s"));
        BackupRun third = service.run(BackupRun.GAME);
        assertEquals(1, third.getCopiedFiles());
        assertEquals("Azula.d2s", third.getCopiedNames());
        assertArrayEquals("v2 plus long".getBytes(), Files.readAllBytes(day.resolve("Azula.d2s")));
        // un fichier disparu des sauvegardes reste dans la copie
        assertTrue(Files.exists(day.resolve("Archive/MuleA.d2s")));
    }

    @Test
    void windowsPathUnderWsl() {
        // hors de Windows (WSL), un chemin Windows désigne le lecteur monté sous /mnt
        if (System.getProperty("os.name").toLowerCase().contains("win")) {
            return;
        }
        assertEquals(Path.of("/mnt/f/OneDrive/D2_Save_ALL/RotW"), AppSettings.localPath("F:\\OneDrive\\D2_Save_ALL\\RotW"));
        assertEquals(Path.of("/mnt/d/Saves"), AppSettings.localPath(" d:/Saves "));
        assertEquals(Path.of("/mnt/c"), AppSettings.localPath("C:"));
        assertEquals(Path.of("/tmp/x"), AppSettings.localPath("/tmp/x"));
    }

    @Test
    void rejectsTargetInsideSaves() throws Exception {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        AppSettings settings = settings(saves);
        assertThrows(IllegalArgumentException.class,
                () -> settings.updateBackup(true, saves.resolve("copies").toString(), null, null, null, null,
                        null, null));
        assertThrows(IllegalArgumentException.class,
                () -> settings.updateBackup(true, "", null, null, null, null, null, null));
        assertThrows(IllegalArgumentException.class,
                () -> settings.updateBackup(null, null, null, null, "25:00", null, null, null));
        assertThrows(IllegalArgumentException.class,
                () -> settings.updateBackup(null, null, null, null, null, null, "deux\nlignes", null));
        settings.updateBackup(false, "", null, 0, "", true, "  Copie du {date}  ", null);
        assertFalse(settings.backup().active());
        assertNull(settings.backup().daily());
        assertEquals("Copie du {date}", settings.backup().gitMessage());
        // git suit la case de la copie automatique
        assertFalse(settings.backup().gitActive());
        settings.updateBackup(null, null, null, null, null, null, "", null);
        assertEquals(AppSettings.DEFAULT_GIT_MESSAGE, settings.backup().gitMessage());
    }
}
