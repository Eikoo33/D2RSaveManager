package d2r.savemanager.config;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assumptions.assumeFalse;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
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

    private final String realHome = System.getProperty("user.home");

    @AfterEach
    void restore() {
        Language.setCurrent(Language.EN);
        System.setProperty("user.home", realHome);
    }

    /**
     * dossier personnel temporaire contenant « Saved Games/Diablo II Resurrected » : hors de Windows (pas de
     * USERPROFILE), c'est le dossier détecté quand aucun n'est configuré
     */
    private Path fakeHomeWithSaves() throws IOException {
        Path home = tmp.resolve("home");
        System.setProperty("user.home", home.toString());
        return Files.createDirectories(home.resolve("Saved Games").resolve("Diablo II Resurrected"));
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
        assertEquals("", b.gitSshKey());
        assertFalse(b.gitActive());
        assertFalse(b.git());
        assertTrue(b.onStartup());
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
        assertTrue(lines.contains("  \"backupGitSshKey\" : \"\""), lines.toString());
    }

    @Test
    void savedSettingsAreReloaded() {
        AppSettings s = settings(tmp.resolve("saves").toString());
        s.update(null, "en", "fr", 0, "^Stock", 30);
        s.updateBackup(true, tmp.resolve("copies").toString(), false, 45, "7:05", true, "Copie du {date}",
                " C:\\Users\\Moi\\.ssh\\id_ed25519 ");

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
        assertEquals("C:\\Users\\Moi\\.ssh\\id_ed25519", b.gitSshKey());
    }

    @Test
    void theSshKeyIsKeptUnlessChanged() {
        AppSettings s = settings(tmp.resolve("saves").toString());
        s.updateBackup(null, null, null, null, null, null, null, "/cle");
        s.updateBackup(null, null, null, null, null, null, null, null);
        assertEquals("/cle", s.backup().gitSshKey());
        // vide : le ssh de la machine
        s.updateBackup(null, null, null, null, null, null, null, " ");
        assertEquals("", s.backup().gitSshKey());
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
        s.updateBackup(null, null, null, null, "9:30", null, null, null);
        assertEquals("09:30", s.backup().dailyTime());
        assertEquals(LocalTime.of(9, 30), s.backup().daily());
        s.updateBackup(null, null, null, null, "", null, null, null);
        assertNull(s.backup().daily());
        assertThrows(IllegalArgumentException.class,
                () -> s.updateBackup(null, null, null, null, "24:00", null, null, null));
        assertThrows(IllegalArgumentException.class,
                () -> s.updateBackup(null, null, null, -1, null, null, null, null));
    }

    @Test
    void gitMessageRules() {
        assertTrue(AppSettings.isValidGitMessage("Sauvegarde du {date}"));
        assertFalse(AppSettings.isValidGitMessage(""));
        assertFalse(AppSettings.isValidGitMessage(null));
        assertFalse(AppSettings.isValidGitMessage("a\rb"));
        // un retour à la ligne en tête aussi
        assertFalse(AppSettings.isValidGitMessage("\nSauvegarde"));
        assertFalse(AppSettings.isValidGitMessage("\rSauvegarde"));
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
        assertThrows(IllegalArgumentException.class,
                () -> s.updateBackup(true, "relatif", null, null, null, null, null, null));
        assertThrows(IllegalArgumentException.class,
                () -> s.updateBackup(true, saves.resolve("copies").toString(), null, null, null, null, null, null));
        assertThrows(IllegalArgumentException.class,
                () -> s.updateBackup(true, "", null, null, null, null, null, null));
        // désactivée, la copie accepte un dossier vide
        s.updateBackup(false, "", null, null, null, null, null, null);
        assertFalse(s.backup().active());
    }

    @Test
    void configuredValuesAreKept() {
        AppSettings s = new AppSettings(tmp.toString(), "fr", "fr", file().toString(), 10, "^Stock", 2, false, "",
                true, 30, null, false, " Copie {date} ");
        assertEquals(Language.FR, s.itemLanguage());
        assertEquals("Copie {date}", s.backup().gitMessage());
        // heure absente : copie quotidienne à 22:00
        assertEquals("22:00", s.backup().dailyTime());
    }

    @Test
    void theLanguageReadFromTheFileBecomesCurrent() throws IOException {
        Files.writeString(file(), "{ \"language\" : \"en\" }");
        settings(tmp.toString());
        assertEquals(Language.EN, Language.current());
    }

    @Test
    void valuesOfTheWrongTypeInTheFileAreIgnored() throws IOException {
        Path detected = fakeHomeWithSaves();
        Files.writeString(file(), """
                {
                  "savesDir" : 5,
                  "language" : 3,
                  "itemLanguage" : "fr",
                  "scanIntervalMinutes" : "15",
                  "liveScanSeconds" : "5",
                  "backupEnabled" : "true",
                  "backupDir" : 1,
                  "backupOnStartup" : "false",
                  "backupGameIntervalMinutes" : "45",
                  "backupDailyTime" : 7,
                  "backupGit" : "true",
                  "backupGitMessage" : 8,
                  "backupGitSshKey" : 10,
                  "muleRegex" : 9
                }
                """);
        AppSettings s = settings("");
        assertEquals(detected, s.savesDir());
        assertEquals(Language.FR, s.language());
        assertEquals(Language.FR, s.itemLanguage());
        assertEquals(10, s.scanIntervalMinutes());
        assertEquals(2, s.liveScanSeconds());
        assertEquals("^(Mule|Toto)", s.muleRegex());
        assertEquals(new AppSettings.Backup(false, "", true, 30, "22:00", false, AppSettings.DEFAULT_GIT_MESSAGE, ""),
                s.backup());
    }

    @Test
    void blankValuesInTheFileAreIgnored() throws IOException {
        Path detected = fakeHomeWithSaves();
        Files.writeString(file(), "{ \"savesDir\" : \" \", \"itemLanguage\" : \"\" }");
        AppSettings s = new AppSettings("", "fr", "fr", file().toString(), 10, "^(Mule|Toto)", 2, false, "", true, 30,
                "22:00", false, "");
        assertEquals(detected, s.savesDir());
        assertEquals(Language.FR, s.itemLanguage());
    }

    @Test
    void withoutSettingsFileTheyLiveInTheHomeFolder() throws IOException {
        Path home = tmp.resolve("home");
        System.setProperty("user.home", home.toString());
        Path dataDir = Files.createDirectories(home.resolve(".d2r-save-manager"));
        Files.writeString(dataDir.resolve("settings.json"), "{ \"scanIntervalMinutes\" : 5 }");
        AppSettings s = new AppSettings(tmp.toString(), "fr", "en", "", 10, "^(Mule|Toto)", 2, false, "", true, 30,
                "22:00", false, "");
        assertEquals(dataDir, s.dataDir());
        assertEquals(5, s.scanIntervalMinutes());
    }

    @Test
    void settingsFileAtTheRootHaveTheCurrentFolderAsDataFolder() {
        AppSettings s = new AppSettings(tmp.toString(), "fr", "en", "/", 10, "^(Mule|Toto)", 2, false, "", true, 30,
                "22:00", false, "");
        assertEquals(Path.of("."), s.dataDir());
    }

    @Test
    void aSettingsFileThatCannotBeWrittenKeepsTheChangesInMemory() throws IOException {
        Files.writeString(tmp.resolve("fichier"), "pas un dossier");
        Path impossible = tmp.resolve("fichier").resolve("settings.json");
        AppSettings s = new AppSettings(tmp.toString(), "fr", "en", impossible.toString(), 10, "^(Mule|Toto)", 2,
                false, "", true, 30, "22:00", false, "");
        s.update(null, null, null, 20, null, null);
        assertEquals(20, s.scanIntervalMinutes());
        assertEquals("pas un dossier", Files.readString(tmp.resolve("fichier")));
    }

    @Test
    void updateAcceptsTheLimits() {
        AppSettings s = settings(tmp.toString());
        s.update(null, null, null, AppSettings.MAX_SCAN_INTERVAL, null, AppSettings.MAX_LIVE_SECONDS);
        assertEquals(AppSettings.MAX_SCAN_INTERVAL, s.scanIntervalMinutes());
        assertEquals(AppSettings.MAX_LIVE_SECONDS, s.liveScanSeconds());
        s.update(null, null, null, 0, null, 0);
        assertEquals(0, s.scanIntervalMinutes());
        assertEquals(0, s.liveScanSeconds());
        assertThrows(IllegalArgumentException.class, () -> s.update(null, null, null, null, null, -1));
        assertEquals(0, s.liveScanSeconds());
    }

    @Test
    void updateBackupAcceptsTheLimitsAndChecksTheCommitMessage() {
        AppSettings s = settings(tmp.resolve("saves").toString());
        s.updateBackup(null, null, null, AppSettings.MAX_SCAN_INTERVAL, null, null, "Copie", null);
        assertEquals(AppSettings.MAX_SCAN_INTERVAL, s.backup().gameIntervalMinutes());
        assertEquals("Copie", s.backup().gitMessage());
        s.updateBackup(null, null, null, 0, null, null, null, null);
        assertEquals(0, s.backup().gameIntervalMinutes());
        assertThrows(IllegalArgumentException.class,
                () -> s.updateBackup(null, null, null, AppSettings.MAX_SCAN_INTERVAL + 1, null, null, null, null));
        assertThrows(IllegalArgumentException.class,
                () -> s.updateBackup(null, null, null, null, null, null, "deux\nlignes", null));
        assertEquals("Copie", s.backup().gitMessage());
        // message vide : retour au message par défaut
        s.updateBackup(null, null, null, null, null, null, " ", null);
        assertEquals(AppSettings.DEFAULT_GIT_MESSAGE, s.backup().gitMessage());
    }

    @Test
    void backupStates() {
        assertFalse(new AppSettings.Backup(false, "/copies", true, 0, "", true, "m", "").gitActive());
        assertFalse(new AppSettings.Backup(true, null, true, 0, "", false, "m", "").active());
        assertFalse(new AppSettings.Backup(true, " ", true, 0, "", false, "m", "").active());
        assertNull(new AppSettings.Backup(true, "/copies", true, 0, null, false, "m", "").daily());
        assertNull(new AppSettings.Backup(true, "/copies", true, 0, "25:00", false, "m", "").daily());
    }

    @Test
    void windowsPathsStayAsTheyAreOnWindows() {
        assertEquals(Path.of("F:\\OneDrive"), AppSettings.localPath("F:\\OneDrive", true));
    }

    // ------------------------------------------------------------------ détection du dossier des sauvegardes

    private static final String GAME = "Diablo II Resurrected";

    private Path savesUnder(Path dir) throws IOException {
        return Files.createDirectories(dir.resolve("Saved Games").resolve(GAME));
    }

    @Test
    void detectsTheWindowsProfileFirst() throws IOException {
        Path profile = savesUnder(tmp.resolve("profil"));
        savesUnder(tmp.resolve("home"));
        assertEquals(profile, AppSettings.detectSavesDir(tmp.resolve("profil").toString(),
                tmp.resolve("home").toString(), tmp.resolve("users")));
    }

    @Test
    void detectsTheHomeFolderWhenTheProfileHasNoSaves() throws IOException {
        Files.createDirectories(tmp.resolve("profil"));
        Path home = savesUnder(tmp.resolve("home"));
        assertEquals(home, AppSettings.detectSavesDir(tmp.resolve("profil").toString(), tmp.resolve("home").toString(),
                tmp.resolve("users")));
        assertEquals(home, AppSettings.detectSavesDir(null, tmp.resolve("home").toString(), tmp.resolve("users")));
    }

    @Test
    void detectsTheFirstWindowsUserWithSavesUnderWsl() throws IOException {
        Path users = Files.createDirectories(tmp.resolve("users"));
        Files.createDirectories(users.resolve("Public"));
        Path alex = savesUnder(users.resolve("alex"));
        assertEquals(alex, AppSettings.detectSavesDir(null, tmp.resolve("home").toString(), users));
    }

    @Test
    void fallsBackToTheHomeFolderWhenNothingIsFound() throws IOException {
        Path expected = tmp.resolve("home").resolve("Saved Games").resolve(GAME);
        // pas de dossier des utilisateurs Windows
        assertEquals(expected, AppSettings.detectSavesDir(null, tmp.resolve("home").toString(), tmp.resolve("users")));
        // des utilisateurs sans sauvegardes
        Files.createDirectories(tmp.resolve("users").resolve("Public"));
        assertEquals(expected, AppSettings.detectSavesDir(null, tmp.resolve("home").toString(), tmp.resolve("users")));
    }

    @Test
    void anUnreadableUsersFolderFallsBackToTheHomeFolder() throws IOException {
        Path users = Files.createDirectories(tmp.resolve("users"));
        assumeTrue(users.getFileSystem().supportedFileAttributeViews().contains("posix"));
        assumeFalse("root".equals(System.getProperty("user.name")));
        savesUnder(users.resolve("alex"));
        Files.setPosixFilePermissions(users, PosixFilePermissions.fromString("-wx------"));
        try {
            assertEquals(tmp.resolve("home").resolve("Saved Games").resolve(GAME),
                    AppSettings.detectSavesDir(null, tmp.resolve("home").toString(), users));
        } finally {
            Files.setPosixFilePermissions(users, PosixFilePermissions.fromString("rwx------"));
        }
    }
}
