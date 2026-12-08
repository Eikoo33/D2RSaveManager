package d2r.savemanager.golden;

import static org.junit.jupiter.api.DynamicTest.dynamicTest;

import java.io.IOException;
import java.net.URISyntaxException;
import java.net.URLEncoder;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.FileTime;
import java.time.Instant;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.stream.Collectors;
import java.util.stream.Stream;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.TestFactory;
import org.junit.jupiter.api.io.TempDir;
import org.springframework.beans.factory.support.BeanDefinitionRegistry;
import org.springframework.beans.factory.support.RootBeanDefinition;
import org.springframework.boot.SpringApplication;
import org.springframework.context.ApplicationContextInitializer;
import org.springframework.context.ConfigurableApplicationContext;

import d2r.savemanager.TestApplication;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.GameProcess;
import tools.jackson.databind.json.JsonMapper;

/**
 * Fichiers golden de l'API ({@code golden/api/<langue>/}) : réponses du vrai serveur Spring aux requêtes de
 * {@link #requests()}, sur une copie des sauvegardes de référence, interface et objets en {@code en} puis en
 * {@code fr} (un démarrage par langue). Format et normalisations : {@code golden/README.md}.
 * <p>
 * Le serveur est lancé comme dans {@code D2rSaveManagerApplicationTest} (voir {@link TestApplication}), tout dans le
 * {@code @TempDir} ; le jeu y est toujours arrêté ({@link StoppedGame}). Exclu de PIT (pom.xml), comme lui.
 */
class ApiGoldenFilesTest {

    private static final Path API = Golden.ROOT.resolve("api");
    private static final List<String> LANGUAGES = List.of("en", "fr");
    private static final Path REFERENCE_SAVES = Path.of("src/test/resources/saves");
    /** date de modification posée sur chaque sauvegarde copiée (CharacterInfo / StashInfo.lastModified) */
    private static final FileTime SAVED_AT = FileTime.from(Instant.parse("2026-01-01T00:00:00Z"));
    /** dossier d'archive de la copie, qui reçoit un second exemplaire de ARCHIVED */
    private static final String ARCHIVE = "Archive";
    private static final String ARCHIVED = "Lydia";
    private static final String SAVES_DIR = "<SAVES_DIR>";
    /** champs dont la valeur dépend de l'heure ou du chemin du @TempDir, remplacée par un marqueur */
    private static final Map<String, String> VOLATILE = Map.of(
            "scannedAt", "<TIMESTAMP>",
            "startedAt", "<TIMESTAMP>",
            "timestamp", "<TIMESTAMP>",
            "durationMs", "<DURATION>",
            "revision", "<REVISION>",
            "fingerprint", "<REVISION>");
    private static final JsonMapper JSON = JsonMapper.builder().build();

    @TempDir
    Path tmp;

    private TestApplication app;
    private Path saves;

    @AfterEach
    void tearDown() {
        if (app != null) {
            app.close();
        }
        Language.setCurrent(Language.EN);
    }

    @TestFactory
    List<DynamicTest> english() throws Exception {
        return responses("en");
    }

    @TestFactory
    List<DynamicTest> french() throws Exception {
        return responses("fr");
    }

    /** aucun fichier de golden/api sans requête (en mode mise à jour, les fichiers en trop sont supprimés) */
    @Test
    void noStaleGoldenFile() throws IOException {
        Set<Path> expected = LANGUAGES.stream()
                .flatMap(lang -> requests().stream().map(r -> golden(lang, r)))
                .collect(Collectors.toSet());
        Golden.noStaleFile(API, expected);
    }

    // ------------------------------------------------------------------ requêtes

    /** une requête et le nom de son fichier golden ; {@code body} : texte JSON envoyé, ou null */
    record Request(String file, String method, String path, Map<String, String> params, String body) {
    }

    private static Request get(String file, String path, String... params) {
        Map<String, String> map = new LinkedHashMap<>();
        for (int i = 0; i < params.length; i += 2) {
            map.put(params[i], params[i + 1]);
        }
        return new Request(file, "GET", path, map, null);
    }

    private static Request send(String file, String method, String path, String body) {
        return new Request(file, method, path, Map.of(), body);
    }

    /**
     * index des requêtes, dans leur ordre d'exécution : aucune ne modifie les sauvegardes ni les réglages ; la
     * dernière (scan manuel) ajoute un scan à l'historique
     */
    static List<Request> requests() {
        List<Request> r = new ArrayList<>();
        // état, réglages, historiques
        r.add(get("status", "/api/status"));
        r.add(get("settings", "/api/settings"));
        r.add(get("backup", "/api/backup"));
        r.add(get("backup-runs", "/api/backup/runs"));
        r.add(get("backup-runs-page1-size0", "/api/backup/runs", "page", "1", "size", "0"));
        r.add(get("scans", "/api/scans"));
        r.add(get("scans-page-negative-size500", "/api/scans", "page", "-1", "size", "500"));
        r.add(get("folders", "/api/folders"));
        // personnages
        r.add(get("characters", "/api/characters"));
        r.add(get("characters-folder-active", "/api/characters", "folder", ""));
        r.add(get("characters-folder-Archive", "/api/characters", "folder", ARCHIVE));
        r.add(get("characters-folder-unknown", "/api/characters", "folder", "Nope"));
        for (String name : referenceSaves(".d2s")) {
            r.add(get("character-" + name, "/api/character", "name", name));
        }
        r.add(get("character-" + ARCHIVE + "-" + ARCHIVED, "/api/character", "folder", ARCHIVE, "name", ARCHIVED));
        r.add(get("character-name-lowercase", "/api/character", "name", "totoi")); // id comparé sans la casse
        // coffres partagés
        r.add(get("stashes", "/api/stashes"));
        for (String name : referenceSaves(".d2i")) {
            r.add(get("stash-" + name, "/api/stash", "id", "/" + name + ".d2i"));
        }
        r.add(get("stash-unknown", "/api/stash", "id", "/Nope.d2i"));
        // uniques et sets
        r.add(get("unique-275", "/api/unique", "id", "275")); // Raven Frost : personnages, coffre, archive
        r.add(get("unique-367", "/api/unique", "id", "367")); // Eschuta's Temper : six exemplaires d'un même personnage
        r.add(get("unique-400", "/api/unique", "id", "400")); // Hellfire Torch : coffre partagé
        r.add(get("set-Mavina", "/api/set", "key", "M'avina's Battle Hymn"));
        r.add(get("set-Aldur", "/api/set", "key", "Aldur's Watchtower"));
        r.add(get("set-Immortal-King", "/api/set", "key", "Immortal King")); // aucun exemplaire
        // recherche
        r.add(get("items", "/api/items"));
        r.add(get("items-page1-size10", "/api/items", "page", "1", "size", "10"));
        r.add(get("items-page-negative-size5", "/api/items", "page", "-3", "size", "5"));
        r.add(get("items-page-beyond", "/api/items", "page", "50", "size", "10"));
        r.add(get("items-q-shako", "/api/items", "q", "shako"));
        r.add(get("items-q-fire-resist", "/api/items", "q", "fire resist"));
        r.add(get("items-q-ber-or-jah", "/api/items", "q", "ber|jah"));
        r.add(get("items-q-ring-not-magic", "/api/items", "q", "ring -magic"));
        r.add(get("items-q-phrase", "/api/items", "q", "\"faster run/walk\""));
        r.add(get("items-q-unclosed-quote", "/api/items", "q", "\"faster run"));
        r.add(get("items-q-accents-case", "/api/items", "q", "ÉPÉE"));
        r.add(get("items-q-owner", "/api/items", "q", "eikar"));
        r.add(get("items-q-lone-dash", "/api/items", "q", "-", "size", "5"));
        r.add(get("items-q-no-result", "/api/items", "q", "zzzzzz"));
        r.add(get("items-category-ring", "/api/items", "category", "ring"));
        r.add(get("items-category-char", "/api/items", "category", "char", "size", "5"));
        r.add(get("items-category-char-code", "/api/items", "category", "char", "code", "cm3,cs2"));
        r.add(get("items-quality-unique", "/api/items", "quality", "unique", "size", "20"));
        r.add(get("items-quality-runeword", "/api/items", "quality", "runeword"));
        r.add(get("items-scope-active", "/api/items", "scope", "active", "size", "5"));
        r.add(get("items-scope-archived", "/api/items", "scope", "archived"));
        r.add(get("items-owner", "/api/items", "owner", "/Eikar"));
        r.add(get("items-ethereal", "/api/items", "ethereal", "true"));
        r.add(get("items-min-sockets-4", "/api/items", "minSockets", "4"));
        r.add(get("items-sort-owner", "/api/items", "sort", "owner", "size", "10"));
        r.add(get("items-sort-quality", "/api/items", "sort", "quality", "size", "10"));
        r.add(get("items-sort-level", "/api/items", "sort", "level", "size", "10"));
        r.add(get("items-combined", "/api/items", "q", "resist", "category", "ring", "quality", "rare", "sort",
                "level"));
        // erreurs des routes GET
        r.add(get("error-character-unknown", "/api/character", "name", "Nobody"));
        r.add(get("error-character-unknown-folder", "/api/character", "folder", "Nope", "name", ARCHIVED));
        r.add(get("error-character-missing-name", "/api/character"));
        r.add(get("error-stash-missing-id", "/api/stash"));
        r.add(get("error-unique-unknown", "/api/unique", "id", "1"));
        r.add(get("error-unique-not-a-number", "/api/unique", "id", "abc"));
        r.add(get("error-unique-missing-id", "/api/unique"));
        r.add(get("error-set-unknown", "/api/set", "key", "Nope"));
        r.add(get("error-set-missing-key", "/api/set"));
        r.add(get("error-items-min-sockets-not-a-number", "/api/items", "minSockets", "abc"));
        r.add(get("error-items-ethereal-invalid", "/api/items", "ethereal", "maybe"));
        r.add(get("error-items-page-not-a-number", "/api/items", "page", "x"));
        r.add(get("error-scans-size-not-a-number", "/api/scans", "size", "x"));
        r.add(get("error-route-unknown", "/api/nope"));
        r.add(send("error-method-not-allowed", "DELETE", "/api/characters", null));
        // erreurs des autres verbes, refusées avant toute modification
        r.add(send("error-settings-live-out-of-range", "PUT", "/api/settings", "{\"liveScanSeconds\":5000}"));
        r.add(send("error-settings-interval-out-of-range", "PUT", "/api/settings", "{\"scanIntervalMinutes\":-1}"));
        r.add(send("error-settings-malformed-json", "PUT", "/api/settings", "{"));
        r.add(send("error-backup-enabled-without-dir", "PUT", "/api/backup", "{\"enabled\":true}"));
        r.add(send("error-backup-daily-time", "PUT", "/api/backup", "{\"dailyTime\":\"25:00\"}"));
        r.add(send("error-backup-interval-out-of-range", "PUT", "/api/backup", "{\"gameIntervalMinutes\":2000}"));
        r.add(send("error-backup-git-message-multiline", "PUT", "/api/backup", "{\"gitMessage\":\"a\\nb\"}"));
        r.add(send("error-backup-relative-dir", "PUT", "/api/backup", "{\"dir\":\"copies\"}"));
        r.add(send("error-backup-dir-inside-saves", "PUT", "/api/backup", "{\"dir\":\"" + SAVES_DIR + "/copies\"}"));
        r.add(send("error-backup-run-without-dir", "POST", "/api/backup/run", null));
        r.add(send("error-move-no-character", "POST", "/api/characters/move",
                "{\"characters\":[],\"target\":\"" + ARCHIVE + "\"}"));
        r.add(send("error-move-unknown-target", "POST", "/api/characters/move",
                "{\"characters\":[{\"folder\":\"\",\"name\":\"Eikar\"}],\"target\":\"Nope\"}"));
        r.add(send("error-move-invalid-target", "POST", "/api/characters/move",
                "{\"characters\":[{\"folder\":\"\",\"name\":\"Eikar\"}],\"target\":\"a/b\"}"));
        r.add(send("error-move-same-folder", "POST", "/api/characters/move",
                "{\"characters\":[{\"folder\":\"\",\"name\":\"Eikar\"}],\"target\":\"\"}"));
        r.add(send("error-move-unknown-character", "POST", "/api/characters/move",
                "{\"characters\":[{\"folder\":\"\",\"name\":\"Nobody\"}],\"target\":\"" + ARCHIVE + "\"}"));
        r.add(send("error-move-file-exists", "POST", "/api/characters/move",
                "{\"characters\":[{\"folder\":\"" + ARCHIVE + "\",\"name\":\"" + ARCHIVED + "\"}],\"target\":\"\"}"));
        r.add(send("error-folder-create-exists", "POST", "/api/folders", "{\"name\":\"" + ARCHIVE + "\"}"));
        r.add(send("error-folder-create-missing-name", "POST", "/api/folders", "{}"));
        r.add(send("error-folder-create-reserved-name", "POST", "/api/folders", "{\"name\":\"CON\"}"));
        r.add(send("error-folder-rename-unknown", "PATCH", "/api/folders/Nope", "{\"newName\":\"Other\"}"));
        r.add(send("error-folder-delete-unknown", "DELETE", "/api/folders/Nope", null));
        r.add(send("error-folder-delete-not-empty", "DELETE", "/api/folders/" + ARCHIVE, null));
        // en dernier : ajoute un scan à l'historique
        r.add(send("rescan", "POST", "/api/rescan", null));
        return r;
    }

    /** noms (sans extension) des sauvegardes de référence d'une extension, triés */
    private static List<String> referenceSaves(String extension) {
        try (Stream<Path> files = Files.list(REFERENCE_SAVES)) {
            return files.map(p -> p.getFileName().toString())
                    .filter(n -> n.endsWith(extension))
                    .map(n -> n.substring(0, n.length() - extension.length()))
                    .sorted()
                    .toList();
        } catch (IOException e) {
            throw new IllegalStateException(e);
        }
    }

    private static Path golden(String lang, Request r) {
        return API.resolve(lang).resolve(r.file() + ".json");
    }

    // ------------------------------------------------------------------ exécution

    /** démarre le serveur dans {@code lang}, puis un test par requête (le serveur est arrêté par tearDown) */
    private List<DynamicTest> responses(String lang) throws Exception {
        saves = copySaves();
        app = TestApplication.start(tmp, saves, lang, ApiGoldenFilesTest::stopGame,
                // valeurs par défaut d'application.properties, posées pour ignorer les variables d'environnement
                "--d2r.mule-regex=^(Mule|Toto)",
                "--d2r.backup.dir=",
                "--d2r.backup.on-startup=true",
                "--d2r.backup.game-interval-minutes=30",
                "--d2r.backup.daily-time=22:00",
                "--d2r.backup.git-message=",
                "--d2r.git=");
        app.waitForStartupScan();
        return requests().stream()
                .map(r -> dynamicTest(lang + "/" + r.file(), () -> Golden.check(golden(lang, r), exchange(r))))
                .toList();
    }

    /** sauvegardes de référence, plus un exemplaire archivé de ARCHIVED, toutes datées de SAVED_AT */
    private Path copySaves() throws IOException, URISyntaxException {
        Path dir = TestApplication.copyReferenceSaves(tmp.resolve("saves"));
        Path archive = Files.createDirectory(dir.resolve(ARCHIVE));
        Files.copy(dir.resolve(ARCHIVED + ".d2s"), archive.resolve(ARCHIVED + ".d2s"));
        try (Stream<Path> files = Files.walk(dir)) {
            for (Path f : files.filter(Files::isRegularFile).toList()) {
                Files.setLastModifiedTime(f, SAVED_AT);
            }
        }
        return dir;
    }

    /** le jeu n'est jamais lancé : gameRunning ne dépend pas de la machine qui lance le test */
    private static void stopGame(SpringApplication app) {
        ApplicationContextInitializer<ConfigurableApplicationContext> initializer = ctx ->
                ctx.addBeanFactoryPostProcessor(beanFactory -> {
                    BeanDefinitionRegistry registry = (BeanDefinitionRegistry) beanFactory;
                    registry.removeBeanDefinition("gameProcess");
                    registry.registerBeanDefinition("gameProcess", new RootBeanDefinition(StoppedGame.class));
                });
        app.addInitializers(initializer);
    }

    /** faux GameProcess : le jeu est toujours arrêté */
    public static class StoppedGame extends GameProcess {
        @Override
        public boolean isRunning() {
            return false;
        }
    }

    /** envoie la requête et rend le fichier golden : requête, code HTTP, Content-Type et corps normalisé */
    private String exchange(Request r) throws IOException, InterruptedException {
        String query = r.params().entrySet().stream()
                .map(e -> encode(e.getKey()) + "=" + encode(e.getValue()))
                .collect(Collectors.joining("&"));
        String body = r.body() == null ? null : r.body().replace(SAVES_DIR, saves.toString());
        HttpResponse<String> response = app.send(r.method(), r.path() + (query.isEmpty() ? "" : "?" + query), body);

        Map<String, Object> request = new LinkedHashMap<>();
        request.put("method", r.method());
        request.put("path", r.path());
        request.put("params", r.params());
        request.put("body", r.body());
        Map<String, Object> reply = new LinkedHashMap<>();
        reply.put("status", response.statusCode());
        reply.put("contentType", response.headers().firstValue("Content-Type").orElse(null));
        reply.put("body", normalize(null, JSON.readValue(response.body(), Object.class)));
        Map<String, Object> doc = new LinkedHashMap<>();
        doc.put("request", request);
        doc.put("response", reply);
        return GoldenJson.write(doc);
    }

    private static String encode(String s) {
        return URLEncoder.encode(s, StandardCharsets.UTF_8).replace("+", "%20");
    }

    /**
     * Valeur rendue déterministe : champ de VOLATILE remplacé par son marqueur, chemin des sauvegardes par
     * {@code <SAVES_DIR>}. L'ordre des clés est celui du serveur.
     */
    private Object normalize(String key, Object value) {
        if (key != null && VOLATILE.containsKey(key)) {
            return VOLATILE.get(key);
        }
        if (value instanceof String s) {
            return s.replace(saves.toString(), SAVES_DIR);
        }
        if (value instanceof List<?> list) {
            return list.stream().map(v -> normalize(null, v)).toList();
        }
        if (value instanceof Map<?, ?> map) {
            Map<String, Object> out = new LinkedHashMap<>();
            map.forEach((k, v) -> out.put((String) k, normalize((String) k, v)));
            return out;
        }
        return value;
    }
}
