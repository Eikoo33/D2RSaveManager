package d2r.savemanager;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.net.URI;
import java.net.URISyntaxException;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.Map;
import java.util.concurrent.atomic.AtomicReference;
import java.util.stream.Stream;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.SpringApplicationRunListener;
import org.springframework.context.ConfigurableApplicationContext;

import d2r.savemanager.gamedata.Language;
import tools.jackson.databind.json.JsonMapper;

/**
 * Test de démarrage : le seul test qui lance Spring (décision du 2026-12-08). Il couvre le point d'entrée et détecte
 * les ruptures d'une montée de version de Java, Spring Boot, Hibernate ou Jackson (beans, JPA, sérialisation).
 *
 * <p>Tout reste dans le {@code @TempDir} : réglages (et donc cache d'analyse et known_hosts, à côté), base H2,
 * copie des sauvegardes de référence ; port aléatoire, scans automatiques et copie des sauvegardes désactivés.
 * Les arguments de la ligne de commande passent avant les variables d'environnement (D2R_SAVES_DIR…).
 * Exclu de PIT (pom.xml) : trop lent pour tourner contre chaque mutant.
 */
class D2rSaveManagerApplicationTest {

    /** personnages des sauvegardes de référence (src/test/resources/saves/) */
    private static final int CHARACTERS = 7;

    @TempDir
    Path tmp;

    private ConfigurableApplicationContext context;

    @AfterEach
    void tearDown() {
        if (context != null) {
            context.close();
        }
        Language.setCurrent(Language.EN);
    }

    @Test
    void mainStartsTheApplicationAndServesTheApi() throws Exception {
        Path saves = copyReferenceSaves();
        String[] args = {
                "--server.port=0",
                "--spring.main.register-shutdown-hook=false",
                "--d2r.settings-file=" + tmp.resolve("data/settings.json"),
                "--spring.datasource.url=jdbc:h2:file:" + tmp.resolve("db/d2r"),
                "--d2r.saves-dir=" + saves,
                "--d2r.language=en",
                "--d2r.item-language=en",
                "--d2r.scan.interval-minutes=0",
                "--d2r.scan.live-seconds=0",
                "--d2r.backup.enabled=false",
                "--d2r.backup.git=false",
        };
        AtomicReference<ConfigurableApplicationContext> ready = new AtomicReference<>();
        SpringApplication.withHook(app -> new SpringApplicationRunListener() {
            @Override
            public void ready(ConfigurableApplicationContext ctx, Duration timeTaken) {
                ready.set(ctx);
            }
        }, () -> D2rSaveManagerApplication.main(args));
        context = ready.get();
        assertNotNull(context, "contexte Spring prêt");
        assertTrue(context.isRunning());

        String port = context.getEnvironment().getProperty("local.server.port");
        Map<?, ?> status = waitForStartupScan(URI.create("http://127.0.0.1:" + port + "/api/status"));
        assertEquals(saves.toString(), status.get("savesDir"));
        assertEquals(true, status.get("savesDirExists"));
        assertEquals("STARTUP", status.get("lastScanTrigger"));
        assertEquals(CHARACTERS, status.get("characterCount"));
        assertTrue(((Number) status.get("itemCount")).intValue() > 0);
        assertTrue(Files.isRegularFile(tmp.resolve("data/parse-cache.bin")), "cache d'analyse dans le @TempDir");
        assertTrue(Files.isRegularFile(tmp.resolve("db/d2r.mv.db")), "base H2 dans le @TempDir");
    }

    /** copie de src/test/resources/saves/ dans le @TempDir */
    private Path copyReferenceSaves() throws IOException, URISyntaxException {
        Path source = Path.of(D2rSaveManagerApplicationTest.class.getResource("/saves").toURI());
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        try (Stream<Path> files = Files.list(source)) {
            for (Path f : files.toList()) {
                Files.copy(f, saves.resolve(f.getFileName()));
            }
        }
        return saves;
    }

    /** GET /api/status jusqu'à la fin du scan de démarrage (lancé en tâche de fond) */
    private Map<?, ?> waitForStartupScan(URI uri) throws IOException, InterruptedException {
        JsonMapper json = JsonMapper.builder().build();
        try (HttpClient http = HttpClient.newHttpClient()) {
            long deadline = System.nanoTime() + Duration.ofSeconds(60).toNanos();
            while (true) {
                HttpResponse<String> response = http.send(HttpRequest.newBuilder(uri).build(),
                        HttpResponse.BodyHandlers.ofString());
                assertEquals(200, response.statusCode(), response.body());
                Map<?, ?> status = json.readValue(response.body(), Map.class);
                if (((Number) status.get("scannedAt")).longValue() > 0 || System.nanoTime() > deadline) {
                    return status;
                }
                Thread.sleep(100);
            }
        }
    }
}
