package d2r.savemanager.config;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assumptions.assumeFalse;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.LocalTime;
import java.util.List;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.gamedata.Language;

/** Réglages : valeurs par défaut, settings.json (lecture, écriture, priorités) et validations. */
class AppSettingsTest {

    private static final boolean WINDOWS = System.getProperty("os.name", "").toLowerCase().contains("win");

    @TempDir
    Path tmp;

    @AfterEach
    void resetLanguage() {
        Language.setCurrent(Language.EN);
    }

    private Path file() {
        return tmp.resolve("settings.json");
    }

    /** réglages comme les crée Spring, avec les valeurs par défaut d'application.properties */
    private AppSettings settings(String savesDir) {
        return new AppSettings(savesDir, "fr", "en", file().toString(), 10, "^(Mule|Toto)", 2, false, "", true, 30,
                "22:00", false, "");
    }

    @Test
    void defaults() {
        AppSettings s = settings(tmp.resolve("saves").toString());
        assertEquals(tmp.resolve("saves"), s.savesDir());
        assertEquals(Language.FR, s.language());
        assertEquals(Language.EN, s.itemLanguage());
        assertEquals(Language.FR, Language.current());
        assertEquals(10, s.scanIntervalMinutes());
        assertEquals(2, s.liveScanSeconds());
        assertEquals("^(Mule|Toto)", s.muleRegex());
        assertEquals(tmp, s.dataDir());
        AppSettings.Backup b = s.backup();
        assertFalse(b.active());
        assertEquals(LocalTime.of(22, 0), b.daily());
        assertEquals(AppSettings.DEFAULT_GIT_MESSAGE, b.gitMessage());
        assertFalse(b.gitActive());
        // rien n'est écrit tant que rien ne change
        assertFalse(Files.exists(file()));
    }

    @Test
    void invalidConfiguredValuesFallBackToDefaults() {
        AppSettings s = new AppSettings(tmp.toString(), "de", "", file().toString(), 99999, "(", -5, false, "", true,
                -1, "25:00", false, "deux\nlignes");
        assertEquals(Language.EN, s.language());
        assertEquals(Language.EN, s.itemLanguage());
        assertEquals(AppSettings.MAX_SCAN_INTERVAL, s.scanIntervalMinutes());
        assertEquals(0, s.liveScanSeconds());
        assertEquals(AppSettings.DEFAULT_MULE_REGEX, s.muleRegex());
        assertEquals(0, s.backup().gameIntervalMinutes());
        assertEquals("22:00", s.backup().dailyTime());
        assertEquals(AppSettings.DEFAULT_GIT_MESSAGE, s.backup().gitMessage());
    }

    @Test
    void writesOneKeyPerLineWithEscapedNonAscii() throws IOException {
        AppSettings s = settings(tmp.resolve("saves").toString());
        s.update(null, null, null, 15, "^(Mulé)", null);
        List<String> lines = Files.readAllLines(file());
        // les installeurs relisent ce fichier ligne à ligne : une clé par ligne, non ASCII échappé
        assertEquals("{", lines.get(0));
        assertEquals("}", lines.get(lines.size() - 1));
        assertTrue(lines.contains("  \"scanIntervalMinutes\" : 15,"), lines.toString());
        assertTrue(lines.contains("  \"muleRegex\" : \"^(Mul\\u00E9)\","), lines.toString());
        assertTrue(lines.stream().allMatch(l -> l.chars().allMatch(c -> c < 128)));
        assertTrue(lines.stream().anyMatch(l -> l.contains("\"backupGitMessage\"")));
    }

    @Test
    void savedSettingsAreReloaded() {
        AppSettings s = settings(tmp.resolve("saves").toString());
        s.update(null, "en", "fr", 0, "^Stock", 30);
        s.updateBackup(true, tmp.resolve("copies").toString(), false, 45, "7:05", true, "Copie du {date}");

        AppSettings reloaded = settings(tmp.resolve("saves").toString());
        assertEquals(Language.EN, reloaded.language());
        assertEquals(Language.FR, reloaded.itemLanguage());
        assertEquals(0, reloaded.scanIntervalMinutes());
        assertEquals(30, reloaded.liveScanSeconds());
        assertEquals("^Stock", reloaded.muleRegex());
        AppSettings.Backup b = reloaded.backup();
        assertTrue(b.active());
        assertTrue(b.gitActive());
        assertFalse(b.onStartup());
        assertEquals(45, b.gameIntervalMinutes());
        assertEquals("07:05", b.dailyTime());
        assertEquals("Copie du {date}", b.gitMessage());
    }

    @Test
    void configuredSavesDirWinsOverTheSavedOne() {
        AppSettings s = settings("");
        s.update(tmp.resolve("enregistre").toString(), null, null, null, null, null);
        assertEquals(tmp.resolve("enregistre"), settings("").savesDir());
        // D2R_SAVES_DIR (ici le premier paramètre) l'emporte sur settings.json
        assertEquals(tmp.resolve("variable"), settings(tmp.resolve("variable").toString()).savesDir());
    }

    @Test
    void invalidValuesInTheFileAreIgnored() throws IOException {
        Files.writeString(file(), """
                {
                  "muleRegex" : "(",
                  "scanIntervalMinutes" : 99999,
                  "liveScanSeconds" : -4,
                  "backupDailyTime" : "pas une heure",
                  "backupGitMessage" : "",
                  "inconnue" : true
                }
                """);
        AppSettings s = settings(tmp.toString());
        assertEquals("^(Mule|Toto)", s.muleRegex());
        assertEquals(AppSettings.MAX_SCAN_INTERVAL, s.scanIntervalMinutes());
        assertEquals(0, s.liveScanSeconds());
        assertEquals("22:00", s.backup().dailyTime());
        assertEquals(AppSettings.DEFAULT_GIT_MESSAGE, s.backup().gitMessage());
    }

    @Test
    void unreadableFileKeepsDefaults() throws IOException {
        Files.writeString(file(), "{ pas du json");
        AppSettings s = settings(tmp.toString());
        assertEquals(10, s.scanIntervalMinutes());
    }

    @Test
    void updateValidatesBeforeChangingAnything() {
        AppSettings s = settings(tmp.toString());
        assertThrows(IllegalArgumentException.class, () -> s.update(null, null, null, 2000, null, null));
        assertThrows(IllegalArgumentException.class, () -> s.update(null, null, null, -1, null, null));
        assertThrows(IllegalArgumentException.class, () -> s.update(null, null, null, null, "[", null));
        assertThrows(IllegalArgumentException.class, () -> s.update(null, null, null, 5, null, 3601));
        // l'intervalle valide passé avec une valeur refusée n'a pas été appliqué
        assertEquals(10, s.scanIntervalMinutes());
        assertFalse(Files.exists(file()));
    }

    @Test
    void updateChangesTheCurrentLanguage() {
        AppSettings s = settings(tmp.toString());
        s.update(null, "en", null, null, null, null);
        assertEquals(Language.EN, Language.current());
        // valeurs vides : inchangées
        s.update(" ", "", "", null, null, null);
        assertEquals(tmp, s.savesDir());
        assertEquals(Language.EN, s.language());
    }

    @Test
    void dailyTimeIsNormalizedOrDisabled() {
        AppSettings s = settings(tmp.toString());
        s.updateBackup(null, null, null, null, "9:30", null, null);
        assertEquals("09:30", s.backup().dailyTime());
        assertEquals(LocalTime.of(9, 30), s.backup().daily());
        s.updateBackup(null, null, null, null, "", null, null);
        assertNull(s.backup().daily());
        assertThrows(IllegalArgumentException.class, () -> s.updateBackup(null, null, null, null, "24:00", null, null));
        assertThrows(IllegalArgumentException.class, () -> s.updateBackup(null, null, null, -1, null, null, null));
    }

    @Test
    void gitMessageRules() {
        assertTrue(AppSettings.isValidGitMessage("Sauvegarde du {date}"));
        assertFalse(AppSettings.isValidGitMessage(""));
        assertFalse(AppSettings.isValidGitMessage(null));
        assertFalse(AppSettings.isValidGitMessage("a\rb"));
        assertFalse(AppSettings.isValidGitMessage("x".repeat(AppSettings.MAX_GIT_MESSAGE + 1)));
        assertTrue(AppSettings.isValidGitMessage("  " + "x".repeat(AppSettings.MAX_GIT_MESSAGE) + "  "));
    }

    @Test
    void windowsPathsBecomeWslMountsOutsideWindows() {
        assumeFalse(WINDOWS);
        assertEquals(Path.of("/mnt/f/OneDrive/D2"), AppSettings.localPath("F:\\OneDrive\\D2"));
        assertEquals(Path.of("/mnt/c/Users/x"), AppSettings.localPath(" c:/Users/x "));
        assertEquals(Path.of("/mnt/d"), AppSettings.localPath("D:"));
        assertEquals(Path.of("/mnt/d"), AppSettings.localPath("D:\\"));
        assertEquals(Path.of("/home/a"), AppSettings.localPath("/home/a"));
        assertEquals(Path.of("relatif"), AppSettings.localPath("relatif"));
    }

    @Test
    void backupFolderValidation() {
        Path saves = tmp.resolve("saves");
        AppSettings s = settings(saves.toString());
        assertThrows(IllegalArgumentException.class, () -> s.updateBackup(true, "relatif", null, null, null, null, null));
        assertThrows(IllegalArgumentException.class,
                () -> s.updateBackup(true, saves.resolve("copies").toString(), null, null, null, null, null));
        assertThrows(IllegalArgumentException.class, () -> s.updateBackup(true, "", null, null, null, null, null));
        // désactivée, la copie accepte un dossier vide
        s.updateBackup(false, "", null, null, null, null, null);
        assertFalse(s.backup().active());
    }
}
