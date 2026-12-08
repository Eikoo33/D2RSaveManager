package d2r.savemanager;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.fail;

import java.io.IOException;
import java.net.URI;
import java.net.URISyntaxException;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.Consumer;
import java.util.stream.Stream;

import org.springframework.boot.SpringApplication;
import org.springframework.boot.SpringApplicationRunListener;
import org.springframework.context.ConfigurableApplicationContext;

import tools.jackson.databind.json.JsonMapper;

/**
 * Application complète lancée pour un test : {@link D2rSaveManagerApplication#main} sous
 * {@link SpringApplication#withHook}, avec des arguments {@code --} qui gardent tout dans un dossier temporaire
 * (réglages, et donc cache d'analyse et known_hosts à côté ; base H2), un port aléatoire, les scans automatiques et la
 * copie des sauvegardes désactivés. Les arguments de la ligne de commande passent avant les variables
 * d'environnement (D2R_SAVES_DIR…).
 */
public final class TestApplication implements AutoCloseable {

    private static final JsonMapper JSON = JsonMapper.builder().build();

    private final ConfigurableApplicationContext context;
    private final String baseUrl;
    private final HttpClient http = HttpClient.newHttpClient();

    private TestApplication(ConfigurableApplicationContext context) {
        this.context = context;
        this.baseUrl = "http://127.0.0.1:" + context.getEnvironment().getProperty("local.server.port");
    }

    /** copie de src/test/resources/saves/ dans {@code target} (créé) */
    public static Path copyReferenceSaves(Path target) throws IOException, URISyntaxException {
        Path source = Path.of(TestApplication.class.getResource("/saves").toURI());
        Files.createDirectories(target);
        try (Stream<Path> files = Files.list(source)) {
            for (Path f : files.toList()) {
                Files.copy(f, target.resolve(f.getFileName()));
            }
        }
        return target;
    }

    /**
     * Démarre l'application sur {@code saves}, avec {@code dir} pour les réglages ({@code dir/data}) et la base
     * ({@code dir/db}).
     *
     * @param language   langue de l'interface et des objets ({@code en} ou {@code fr})
     * @param customizer réglage de la {@link SpringApplication} avant son démarrage (initialiseurs…)
     * @param extraArgs  arguments {@code --clé=valeur} en plus, sur des clés différentes de celles posées ici
     */
    public static TestApplication start(Path dir, Path saves, String language, Consumer<SpringApplication> customizer,
                                        String... extraArgs) {
        List<String> args = new ArrayList<>(List.of(
                "--server.port=0",
                "--spring.main.register-shutdown-hook=false",
                "--d2r.settings-file=" + dir.resolve("data/settings.json"),
                "--spring.datasource.url=jdbc:h2:file:" + dir.resolve("db/d2r"),
                "--d2r.saves-dir=" + saves,
                "--d2r.language=" + language,
                "--d2r.item-language=" + language,
                "--d2r.scan.interval-minutes=0",
                "--d2r.scan.live-seconds=0",
                "--d2r.backup.enabled=false",
                "--d2r.backup.git=false"));
        args.addAll(List.of(extraArgs));
        AtomicReference<ConfigurableApplicationContext> ready = new AtomicReference<>();
        SpringApplication.withHook(app -> {
            customizer.accept(app);
            return new SpringApplicationRunListener() {
                @Override
                public void ready(ConfigurableApplicationContext ctx, Duration timeTaken) {
                    ready.set(ctx);
                }
            };
        }, () -> D2rSaveManagerApplication.main(args.toArray(String[]::new)));
        assertNotNull(ready.get(), "contexte Spring prêt");
        return new TestApplication(ready.get());
    }

    public ConfigurableApplicationContext context() {
        return context;
    }

    /**
     * Attend la fin du scan de démarrage (lancé en tâche de fond) en interrogeant {@code /api/scans}, qui ne lit que
     * l'historique : {@code /api/status} lancerait lui-même un scan s'il arrivait avant, et l'historique en
     * compterait deux.
     */
    public void waitForStartupScan() throws IOException, InterruptedException {
        long deadline = System.nanoTime() + Duration.ofSeconds(60).toNanos();
        while (true) {
            HttpResponse<String> response = send("GET", "/api/scans", null);
            assertEquals(200, response.statusCode(), response.body());
            if (((Number) JSON.readValue(response.body(), Map.class).get("total")).longValue() > 0) {
                return;
            }
            if (System.nanoTime() > deadline) {
                fail("Scan de démarrage non terminé après 60 s");
            }
            Thread.sleep(100);
        }
    }

    /** requête HTTP sur l'application ; {@code jsonBody} null : sans corps */
    public HttpResponse<String> send(String method, String pathAndQuery, String jsonBody)
            throws IOException, InterruptedException {
        HttpRequest.Builder request = HttpRequest.newBuilder(URI.create(baseUrl + pathAndQuery));
        if (jsonBody == null) {
            request.method(method, HttpRequest.BodyPublishers.noBody());
        } else {
            request.header("Content-Type", "application/json")
                    .method(method, HttpRequest.BodyPublishers.ofString(jsonBody));
        }
        return http.send(request.build(), HttpResponse.BodyHandlers.ofString());
    }

    @Override
    public void close() {
        http.close();
        context.close();
    }
}
