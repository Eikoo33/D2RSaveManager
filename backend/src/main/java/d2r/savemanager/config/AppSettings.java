package d2r.savemanager.config;

import java.io.IOException;
import java.nio.file.DirectoryStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.regex.Pattern;
import java.util.regex.PatternSyntaxException;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

import d2r.savemanager.gamedata.Language;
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
    private final JsonMapper mapper = JsonMapper.builder().build();
    private volatile Path savesDir;
    /** langue de l'interface : textes du site, emplacements, onglets, classes, messages d'erreur */
    private volatile Language language = Language.FR;
    /** langue des objets : noms, types, propriétés, bonus de set (texte cherché par la recherche) */
    private volatile Language itemLanguage = Language.EN;
    /** intervalle du scan automatique en minutes, 0 = désactivé */
    private volatile int scanIntervalMinutes;
    /** expression régulière (insensible à la casse) qui reconnaît une mule à son nom, vide = pas de mules */
    private volatile String muleRegex;

    public static final int MAX_SCAN_INTERVAL = 24 * 60;
    /** noms commençant par « Mule » ou « Toto » */
    public static final String DEFAULT_MULE_REGEX = "^(Mule|Toto)";

    public AppSettings(@Value("${d2r.saves-dir:}") String configuredDir,
                       @Value("${d2r.language:fr}") String configuredLanguage,
                       @Value("${d2r.item-language:en}") String configuredItemLanguage,
                       @Value("${d2r.settings-file:}") String settingsFile,
                       @Value("${d2r.scan.interval-minutes:10}") int configuredInterval,
                       @Value("${d2r.mule-regex:^(Mule|Toto)}") String configuredMuleRegex) {
        this.scanIntervalMinutes = clampInterval(configuredInterval);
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
            this.savesDir = detectSavesDir();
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
            map.put("savesDir", savesDir == null ? "" : savesDir.toString());
            map.put("language", language.name().toLowerCase());
            map.put("itemLanguage", itemLanguage.name().toLowerCase());
            map.put("scanIntervalMinutes", scanIntervalMinutes);
            map.put("muleRegex", muleRegex);
            mapper.writerWithDefaultPrettyPrinter().writeValue(file.toFile(), map);
        } catch (IOException | RuntimeException e) {
            LOG.warn("Impossible d'enregistrer les réglages : {}", e.getMessage());
        }
    }

    /** Cherche le dossier de sauvegarde du jeu (Windows natif ou WSL). */
    static Path detectSavesDir() {
        String userProfile = System.getenv("USERPROFILE");
        if (userProfile != null) {
            Path p = Path.of(userProfile, "Saved Games", GAME_FOLDER);
            if (Files.isDirectory(p)) {
                return p;
            }
        }
        Path home = Path.of(System.getProperty("user.home"), "Saved Games", GAME_FOLDER);
        if (Files.isDirectory(home)) {
            return home;
        }
        Path wslUsers = Path.of("/mnt/c/Users");
        if (Files.isDirectory(wslUsers)) {
            try (DirectoryStream<Path> users = Files.newDirectoryStream(wslUsers)) {
                for (Path user : users) {
                    Path p = user.resolve("Saved Games").resolve(GAME_FOLDER);
                    if (Files.isDirectory(p)) {
                        return p;
                    }
                }
            } catch (IOException | RuntimeException ignored) {
                // pas de dossier détecté
            }
        }
        return home;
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
                                    String newMuleRegex) {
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
        if (newDir != null && !newDir.isBlank()) {
            savesDir = Path.of(newDir.trim());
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
}
