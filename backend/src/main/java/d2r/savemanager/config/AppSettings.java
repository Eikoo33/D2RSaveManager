package d2r.savemanager.config;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Pattern;
import java.util.regex.PatternSyntaxException;
import java.util.stream.Stream;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

import d2r.savemanager.gamedata.Language;
import tools.jackson.core.json.JsonWriteFeature;
import tools.jackson.databind.json.JsonMapper;

/**
 * Réglages de l'application : dossier des sauvegardes, langue de l'interface, langue des objets, intervalle de scan
 * et motif des mules.
 * Persistés dans ~/.d2r-save-manager/settings.json.
 */
@Component
public class AppSettings {

    private static final Logger LOG = LoggerFactory.getLogger(AppSettings.class);
    private static final String GAME_FOLDER = "Diablo II Resurrected";

    private final Path file;
    /**
     * caractères non ASCII échappés (\\u00e9) : les installeurs relisent settings.json pour garder les réglages qu'ils
     * ne gèrent pas, et le setup Windows ne lit sans perte que l'ASCII
     */
    private final JsonMapper mapper = JsonMapper.builder().enable(JsonWriteFeature.ESCAPE_NON_ASCII).build();
    private volatile Path savesDir;
    /** langue de l'interface : textes du site, emplacements, onglets, classes, messages d'erreur */
    private volatile Language language = Language.FR;
    /** langue des objets : noms, types, propriétés, bonus de set (texte cherché par la recherche) */
    private volatile Language itemLanguage = Language.EN;
    /** intervalle du scan automatique en minutes, 0 = désactivé */
    private volatile int scanIntervalMinutes;
    /** expression régulière (insensible à la casse) qui reconnaît une mule à son nom, vide = pas de mules */
    private volatile String muleRegex;
    /** scan en continu pendant que le jeu tourne, en secondes, 0 = désactivé */
    private volatile int liveScanSeconds;
    /** copie des sauvegardes vers un dossier daté (voir {@link Backup}) */
    private volatile Backup backup;

    public static final int MAX_SCAN_INTERVAL = 24 * 60;
    /** noms commençant par « Mule » ou « Toto » */
    public static final String DEFAULT_MULE_REGEX = "^(Mule|Toto)";
    public static final int MAX_LIVE_SECONDS = 3600;
    private static final Pattern DAILY_TIME = Pattern.compile("([01]?\\d|2[0-3]):([0-5]\\d)");

    /**
     * Copie des sauvegardes dans {@code dir/AAAAMMJJ} (seuls les fichiers nouveaux ou modifiés sont copiés).
     *
     * @param enabled             copie active (il faut aussi un dossier cible)
     * @param dir                 dossier cible, vide = pas de copie
     * @param onStartup           une copie au démarrage du backend
     * @param gameIntervalMinutes pendant que le jeu tourne : une copie au lancement, toutes les N minutes et à la
     *                            fermeture ; 0 = aucune
     * @param dailyTime           heure de la copie quotidienne (HH:mm, heure locale), vide = aucune
     * @param git                 après chaque copie, si la copie est activée et que le dossier des sauvegardes est
     *                            dans un dépôt git : commit de ses modifications, puis push s'il a une branche distante
     * @param gitMessage          modèle du message de commit : {date}, {time}, {trigger} sont remplacés
     * @param gitSshKey           clé privée SSH du push (chemin saisi, voir {@link #localPath}), vide = le ssh de la
     *                            machine (le service Windows, sous le compte système, n'a pas la clé de l'utilisateur)
     */
    public record Backup(boolean enabled, String dir, boolean onStartup, int gameIntervalMinutes, String dailyTime,
                         boolean git, String gitMessage, String gitSshKey) {

        /** git actif : il suit la case de la copie automatique */
        public boolean gitActive() {
            return enabled && git;
        }

        public boolean active() {
            return enabled && dir != null && !dir.isBlank();
        }

        /** heure de la copie quotidienne, ou null si elle est désactivée */
        public java.time.LocalTime daily() {
            if (dailyTime == null || dailyTime.isBlank()) {
                return null;
            }
            var m = DAILY_TIME.matcher(dailyTime.trim());
            return m.matches() ? java.time.LocalTime.of(Integer.parseInt(m.group(1)), Integer.parseInt(m.group(2))) : null;
        }
    }

    public AppSettings(@Value("${d2r.saves-dir:}") String configuredDir,
                       @Value("${d2r.language:fr}") String configuredLanguage,
                       @Value("${d2r.item-language:en}") String configuredItemLanguage,
                       @Value("${d2r.settings-file:}") String settingsFile,
                       @Value("${d2r.scan.interval-minutes:10}") int configuredInterval,
                       @Value("${d2r.mule-regex:^(Mule|Toto)}") String configuredMuleRegex,
                       @Value("${d2r.scan.live-seconds:2}") int configuredLive,
                       @Value("${d2r.backup.enabled:false}") boolean backupEnabled,
                       @Value("${d2r.backup.dir:}") String backupDir,
                       @Value("${d2r.backup.on-startup:true}") boolean backupOnStartup,
                       @Value("${d2r.backup.game-interval-minutes:30}") int backupGameInterval,
                       @Value("${d2r.backup.daily-time:22:00}") String backupDailyTime,
                       @Value("${d2r.backup.git:false}") boolean backupGit,
                       @Value("${d2r.backup.git-message:}") String backupGitMessage) {
        this.scanIntervalMinutes = clampInterval(configuredInterval);
        this.liveScanSeconds = Math.max(0, Math.min(MAX_LIVE_SECONDS, configuredLive));
        this.backup = new Backup(backupEnabled, backupDir.trim(), backupOnStartup, clampInterval(backupGameInterval),
                isValidDailyTime(backupDailyTime) ? backupDailyTime.trim() : "22:00", backupGit,
                isValidGitMessage(backupGitMessage) ? backupGitMessage.trim() : DEFAULT_GIT_MESSAGE, "");
        this.muleRegex = isValidRegex(configuredMuleRegex) ? configuredMuleRegex.trim() : DEFAULT_MULE_REGEX;
        this.file = settingsFile.isBlank()
                ? Path.of(System.getProperty("user.home"), ".d2r-save-manager", "settings.json")
                : Path.of(settingsFile);
        this.language = Language.parse(configuredLanguage);
        // par défaut : interface en français, objets en anglais
        this.itemLanguage = configuredItemLanguage.isBlank() ? Language.EN : Language.parse(configuredItemLanguage);
        Language.setCurrent(language);
        if (!configuredDir.isBlank()) {
            this.savesDir = Path.of(configuredDir);
        }
        load(configuredDir.isBlank());
        if (this.savesDir == null) {
            this.savesDir = detectSavesDir(System.getenv("USERPROFILE"), System.getProperty("user.home"),
                    Path.of("/mnt/c/Users"));
        }
        LOG.info("Dossier des sauvegardes : {}", savesDir);
    }

    private void load(boolean useSavedDir) {
        if (!Files.isRegularFile(file)) {
            return;
        }
        try {
            Map<?, ?> map = mapper.readValue(file.toFile(), Map.class);
            Object dir = map.get("savesDir");
            if (useSavedDir && dir instanceof String s && !s.isBlank()) {
                savesDir = Path.of(s);
            }
            Object lang = map.get("language");
            if (lang instanceof String s) {
                language = Language.parse(s);
                Language.setCurrent(language);
            }
            // réglages sans langue des objets : on garde la valeur par défaut (anglais)
            if (map.get("itemLanguage") instanceof String s && !s.isBlank()) {
                itemLanguage = Language.parse(s);
            }
            if (map.get("scanIntervalMinutes") instanceof Number n) {
                scanIntervalMinutes = clampInterval(n.intValue());
            }
            if (map.get("liveScanSeconds") instanceof Number n) {
                liveScanSeconds = Math.max(0, Math.min(MAX_LIVE_SECONDS, n.intValue()));
            }
            Backup b = backup;
            boolean enabled = map.get("backupEnabled") instanceof Boolean v ? v : b.enabled();
            String backupDir = map.get("backupDir") instanceof String v ? v.trim() : b.dir();
            boolean onStartup = map.get("backupOnStartup") instanceof Boolean v ? v : b.onStartup();
            int interval = map.get("backupGameIntervalMinutes") instanceof Number v ? clampInterval(v.intValue())
                    : b.gameIntervalMinutes();
            String daily = map.get("backupDailyTime") instanceof String v && isValidDailyTime(v) ? v.trim()
                    : b.dailyTime();
            boolean git = map.get("backupGit") instanceof Boolean v ? v : b.git();
            String gitMessage = map.get("backupGitMessage") instanceof String v && isValidGitMessage(v) ? v.trim()
                    : b.gitMessage();
            String sshKey = map.get("backupGitSshKey") instanceof String v ? v.trim() : b.gitSshKey();
            backup = new Backup(enabled, backupDir, onStartup, interval, daily, git, gitMessage, sshKey);
            if (map.get("muleRegex") instanceof String s) {
                if (isValidRegex(s)) {
                    muleRegex = s.trim();
                } else {
                    LOG.warn("Motif des mules invalide ignoré : {}", s);
                }
            }
        } catch (RuntimeException e) {
            LOG.warn("Réglages illisibles ({}) : {}", file, e.getMessage());
        }
    }

    private void save() {
        try {
            Files.createDirectories(file.getParent());
            Map<String, Object> map = new LinkedHashMap<>();
            map.put("savesDir", savesDir.toString());
            map.put("language", language.name().toLowerCase());
            map.put("itemLanguage", itemLanguage.name().toLowerCase());
            map.put("scanIntervalMinutes", scanIntervalMinutes);
            map.put("liveScanSeconds", liveScanSeconds);
            map.put("muleRegex", muleRegex);
            Backup b = backup;
            map.put("backupEnabled", b.enabled());
            map.put("backupDir", b.dir());
            map.put("backupOnStartup", b.onStartup());
            map.put("backupGameIntervalMinutes", b.gameIntervalMinutes());
            map.put("backupDailyTime", b.dailyTime());
            map.put("backupGit", b.git());
            map.put("backupGitMessage", b.gitMessage());
            map.put("backupGitSshKey", b.gitSshKey());
            mapper.writerWithDefaultPrettyPrinter().writeValue(file.toFile(), map);
        } catch (IOException | RuntimeException e) {
            LOG.warn("Impossible d'enregistrer les réglages : {}", e.getMessage());
        }
    }

    /**
     * Cherche le dossier de sauvegarde du jeu (Windows natif ou WSL) : profil Windows, dossier personnel, puis
     * utilisateurs Windows vus de WSL ; à défaut, celui du dossier personnel.
     *
     * @param userProfile variable USERPROFILE (null hors de Windows)
     * @param userHome    dossier personnel
     * @param wslUsers    dossier des utilisateurs Windows sous WSL
     */
    static Path detectSavesDir(String userProfile, String userHome, Path wslUsers) {
        if (userProfile != null) {
            Path p = Path.of(userProfile, "Saved Games", GAME_FOLDER);
            if (Files.isDirectory(p)) {
                return p;
            }
        }
        Path home = Path.of(userHome, "Saved Games", GAME_FOLDER);
        if (Files.isDirectory(home)) {
            return home;
        }
        for (Path user : windowsUsers(wslUsers)) {
            Path p = user.resolve("Saved Games").resolve(GAME_FOLDER);
            if (Files.isDirectory(p)) {
                return p;
            }
        }
        return home;
    }

    /** dossiers des utilisateurs Windows vus de WSL, aucun si le dossier est absent ou illisible */
    private static List<Path> windowsUsers(Path wslUsers) {
        if (!Files.isDirectory(wslUsers)) {
            return List.of();
        }
        try (Stream<Path> users = Files.list(wslUsers)) {
            return users.toList();
        } catch (IOException | RuntimeException e) {
            return List.of();
        }
    }

    private static final boolean WINDOWS = System.getProperty("os.name", "").toLowerCase().contains("win");
    private static final Pattern WINDOWS_DRIVE = Pattern.compile("([A-Za-z]):(?:[\\\\/](.*))?");

    /**
     * Chemin saisi par l'utilisateur. Hors de Windows (WSL), un chemin Windows {@code F:\dossier} devient
     * {@code /mnt/f/dossier}, où WSL monte les lecteurs : sinon il ne serait pas absolu pour Java.
     */
    public static Path localPath(String path) {
        return localPath(path, WINDOWS);
    }

    static Path localPath(String path, boolean windows) {
        String p = path.trim();
        if (!windows) {
            var m = WINDOWS_DRIVE.matcher(p);
            if (m.matches()) {
                String rest = m.group(2) == null ? "" : m.group(2).replace('\\', '/');
                return Path.of("/mnt", m.group(1).toLowerCase(), rest);
            }
        }
        return Path.of(p);
    }

    /** dossier des données de l'application (réglages, cache des sauvegardes analysées) */
    public Path dataDir() {
        Path parent = file.toAbsolutePath().getParent();
        return parent == null ? Path.of(".") : parent;
    }

    public Path savesDir() {
        return savesDir;
    }

    public Language language() {
        return language;
    }

    public Language itemLanguage() {
        return itemLanguage;
    }

    public int scanIntervalMinutes() {
        return scanIntervalMinutes;
    }

    public String muleRegex() {
        return muleRegex;
    }

    public int liveScanSeconds() {
        return liveScanSeconds;
    }

    public Backup backup() {
        return backup;
    }

    /** 7:05 → 07:05 ; vide reste vide */
    private static String normalizeTime(String time) {
        var m = DAILY_TIME.matcher(time.trim());
        return m.matches() ? String.format("%02d:%s", Integer.parseInt(m.group(1)), m.group(2)) : "";
    }

    /** HH:mm (heure locale) ou vide (copie quotidienne désactivée) */
    private static boolean isValidDailyTime(String time) {
        return time != null && (time.isBlank() || DAILY_TIME.matcher(time.trim()).matches());
    }

    private static boolean isValidRegex(String regex) {
        try {
            Pattern.compile(regex.trim(), Pattern.CASE_INSENSITIVE);
            return true;
        } catch (PatternSyntaxException e) {
            return false;
        }
    }

    private static int clampInterval(int minutes) {
        return Math.max(0, Math.min(MAX_SCAN_INTERVAL, minutes));
    }

    public synchronized void update(String newDir, String newLanguage, String newItemLanguage, Integer newScanInterval,
                                    String newMuleRegex, Integer newLiveSeconds) {
        if (newLiveSeconds != null && (newLiveSeconds < 0 || newLiveSeconds > MAX_LIVE_SECONDS)) {
            throw new IllegalArgumentException(Language.tr(
                    "Continuous scan must be between 0 and " + MAX_LIVE_SECONDS + " seconds",
                    "Le scan en continu doit être compris entre 0 et " + MAX_LIVE_SECONDS + " secondes"));
        }
        if (newMuleRegex != null) {
            try {
                Pattern.compile(newMuleRegex.trim(), Pattern.CASE_INSENSITIVE);
            } catch (PatternSyntaxException e) {
                throw new IllegalArgumentException(Language.tr("Invalid mule pattern: ", "Motif des mules invalide : ")
                        + e.getDescription());
            }
        }
        if (newScanInterval != null) {
            if (newScanInterval < 0 || newScanInterval > MAX_SCAN_INTERVAL) {
                throw new IllegalArgumentException(Language.tr(
                        "Scan interval must be between 0 and " + MAX_SCAN_INTERVAL + " minutes",
                        "L'intervalle de scan doit être compris entre 0 et " + MAX_SCAN_INTERVAL + " minutes"));
            }
            scanIntervalMinutes = newScanInterval;
        }
        if (newMuleRegex != null) {
            muleRegex = newMuleRegex.trim();
        }
        if (newLiveSeconds != null) {
            liveScanSeconds = newLiveSeconds;
        }
        if (newDir != null && !newDir.isBlank()) {
            savesDir = localPath(newDir);
        }
        if (newLanguage != null && !newLanguage.isBlank()) {
            language = Language.parse(newLanguage);
            Language.setCurrent(language);
        }
        if (newItemLanguage != null && !newItemLanguage.isBlank()) {
            itemLanguage = Language.parse(newItemLanguage);
        }
        save();
    }

    /**
     * Change les réglages de la copie des sauvegardes (null = inchangé). Le dossier cible ne peut pas être dans le
     * dossier des sauvegardes : le scan prendrait les copies pour des dossiers d'archive.
     */
    public synchronized void updateBackup(Boolean enabled, String dir, Boolean onStartup, Integer gameInterval,
                                          String dailyTime, Boolean git, String gitMessage, String gitSshKey) {
        Backup b = backup;
        String newDir = dir == null ? b.dir() : dir.trim();
        if (gameInterval != null && (gameInterval < 0 || gameInterval > MAX_SCAN_INTERVAL)) {
            throw new IllegalArgumentException(Language.tr(
                    "Backup interval must be between 0 and " + MAX_SCAN_INTERVAL + " minutes",
                    "L'intervalle des copies doit être compris entre 0 et " + MAX_SCAN_INTERVAL + " minutes"));
        }
        if (dailyTime != null && !isValidDailyTime(dailyTime)) {
            throw new IllegalArgumentException(Language.tr("Invalid daily backup time (HH:mm): " + dailyTime,
                    "Heure de la copie quotidienne invalide (HH:mm) : " + dailyTime));
        }
        if (gitMessage != null && !gitMessage.isBlank() && !isValidGitMessage(gitMessage)) {
            throw new IllegalArgumentException(Language.tr(
                    "The commit message must fit on one line of at most " + MAX_GIT_MESSAGE + " characters",
                    "Le message de commit doit tenir sur une ligne de " + MAX_GIT_MESSAGE + " caractères au plus"));
        }
        boolean newEnabled = enabled == null ? b.enabled() : enabled;
        if (newEnabled && newDir.isEmpty()) {
            throw new IllegalArgumentException(Language.tr("Choose a backup folder", "Choisis un dossier pour les copies"));
        }
        if (!newDir.isEmpty()) {
            Path target = localPath(newDir);
            if (!target.isAbsolute()) {
                throw new IllegalArgumentException(Language.tr("The backup folder must be an absolute path",
                        "Le dossier des copies doit être un chemin absolu"));
            }
            Path saves = savesDir.toAbsolutePath().normalize();
            Path t = target.toAbsolutePath().normalize();
            if (t.startsWith(saves)) {
                throw new IllegalArgumentException(Language.tr("The backup folder must be outside the saves folder",
                        "Le dossier des copies doit être en dehors du dossier des sauvegardes"));
            }
        }
        backup = new Backup(newEnabled, newDir, onStartup == null ? b.onStartup() : onStartup,
                gameInterval == null ? b.gameIntervalMinutes() : gameInterval,
                dailyTime == null ? b.dailyTime() : normalizeTime(dailyTime), git == null ? b.git() : git,
                // message vide : retour au message par défaut
                gitMessage == null ? b.gitMessage() : gitMessage.isBlank() ? DEFAULT_GIT_MESSAGE : gitMessage.trim(),
                gitSshKey == null ? b.gitSshKey() : gitSshKey.trim());
        save();
    }

    /** message de commit par défaut (modèle) : « Sauvegarde D2R du 07/12/2026 à 22:00:00 (Quotidienne) » */
    public static final String DEFAULT_GIT_MESSAGE = "Sauvegarde D2R du {date} à {time} ({trigger})";
    public static final int MAX_GIT_MESSAGE = 200;

    /** une ligne non vide de 200 caractères au plus */
    public static boolean isValidGitMessage(String message) {
        return message != null && !message.isBlank() && message.trim().length() <= MAX_GIT_MESSAGE
                && message.indexOf('\n') < 0 && message.indexOf('\r') < 0;
    }
}
