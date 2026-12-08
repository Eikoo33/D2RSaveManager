package d2r.savemanager;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.net.http.HttpResponse;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.gamedata.Language;
import tools.jackson.databind.json.JsonMapper;

/**
 * Test de démarrage (décision du 2026-12-08). Il couvre le point d'entrée et détecte les ruptures d'une montée de
 * version de Java, Spring Boot, Hibernate ou Jackson (beans, JPA, sérialisation). Avec
 * {@code golden.ApiGoldenFilesTest}, qui fige les réponses de l'API, ce sont les seuls tests qui lancent Spring.
 *
 * <p>Tout reste dans le {@code @TempDir} (voir {@link TestApplication}) : réglages (et donc cache d'analyse et
 * known_hosts, à côté), base H2, copie des sauvegardes de référence ; port aléatoire, scans automatiques et copie des
 * sauvegardes désactivés. Exclu de PIT (pom.xml) : trop lent pour tourner contre chaque mutant.
 */
class D2rSaveManagerApplicationTest {

    /** personnages des sauvegardes de référence (src/test/resources/saves/) */
    private static final int CHARACTERS = 7;

    @TempDir
    Path tmp;

    private TestApplication app;

    @AfterEach
    void tearDown() {
        if (app != null) {
            app.close();
        }
        Language.setCurrent(Language.EN);
    }

    @Test
    void mainStartsTheApplicationAndServesTheApi() throws Exception {
        Path saves = TestApplication.copyReferenceSaves(tmp.resolve("saves"));
        app = TestApplication.start(tmp, saves, "en", a -> {
        });
        assertTrue(app.context().isRunning());

        app.waitForStartupScan();
        HttpResponse<String> response = app.send("GET", "/api/status", null);
        assertEquals(200, response.statusCode(), response.body());
        Map<?, ?> status = JsonMapper.builder().build().readValue(response.body(), Map.class);
        assertEquals(saves.toString(), status.get("savesDir"));
        assertEquals(true, status.get("savesDirExists"));
        assertEquals("STARTUP", status.get("lastScanTrigger"));
        assertEquals(CHARACTERS, status.get("characterCount"));
        assertTrue(((Number) status.get("itemCount")).intValue() > 0);
        assertTrue(Files.isRegularFile(tmp.resolve("data/parse-cache.bin")), "cache d'analyse dans le @TempDir");
        assertTrue(Files.isRegularFile(tmp.resolve("db/d2r.mv.db")), "base H2 dans le @TempDir");
    }
}
