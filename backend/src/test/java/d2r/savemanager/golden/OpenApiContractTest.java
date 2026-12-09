package d2r.savemanager.golden;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assertions.fail;
import static org.junit.jupiter.api.DynamicTest.dynamicTest;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;
import java.util.stream.Stream;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.TestFactory;

import com.networknt.schema.InvalidSchemaException;

import tools.jackson.databind.JsonNode;
import tools.jackson.databind.json.JsonMapper;

/**
 * Le contrat de l'API ({@code doc/technical/openapi.yaml}) est validé par les golden de l'API
 * ({@code golden/api/en} et {@code golden/api/fr}) : chaque échange (requête, code HTTP, Content-Type, corps) doit
 * respecter l'opération qui lui correspond, et chaque opération du contrat doit être exercée par au moins un golden.
 * <p>
 * Sans Spring : il ne lit que des fichiers. Exclu de PIT (pom.xml) : il ne vérifie aucun code de production.
 */
class OpenApiContractTest {

    private static final Path CONTRACT = Path.of("../doc/technical/openapi.yaml");
    private static final Path API = Golden.ROOT.resolve("api");
    private static final JsonMapper JSON = JsonMapper.builder().build();

    private static OpenApiContract contract;

    @BeforeAll
    static void loadContract() throws IOException {
        contract = OpenApiContract.load(CONTRACT);
    }

    @TestFactory
    List<DynamicTest> goldenExchangesRespectTheContract() throws IOException {
        return goldenFiles().stream()
                .map(file -> dynamicTest(API.relativize(file).toString(), () -> {
                    List<String> errors = contract.check(read(file));
                    if (!errors.isEmpty()) {
                        fail("Golden hors contrat : " + file.normalize() + "\n  "
                                + String.join("\n  ", errors));
                    }
                }))
                .toList();
    }

    @Test
    void everyOperationIsExercisedByAGolden() throws IOException {
        Set<String> exercised = exercisedOperations();
        Set<String> missing = new TreeSet<>(contract.operations());
        missing.removeAll(exercised);
        assertEquals(Set.of(), missing, "Opérations du contrat exercées par aucun golden");
    }

    /** un mot-clé inconnu de JSON Schema (faute de frappe) affaiblirait le contrat en silence : il est refusé */
    @Test
    void unknownSchemaKeywordIsRejected() {
        OpenApiContract typo = OpenApiContract.parse("""
                openapi: 3.1.0
                servers: [{ url: /api }]
                paths:
                  /status:
                    get:
                      responses:
                        '200':
                          description: état
                          content:
                            application/json:
                              schema: { type: object, requried: [savesDir] }
                """);
        JsonNode exchange = JSON.readTree("""
                {"request": {"method": "GET", "path": "/api/status", "params": {}, "body": null},
                 "response": {"status": 200, "contentType": "application/json", "body": {}}}
                """);
        InvalidSchemaException e = assertThrows(InvalidSchemaException.class, () -> typo.check(exchange));
        assertTrue(e.getMessage().contains("'requried'"), e.getMessage());
    }

    /** opérations du contrat qu'au moins un golden exerce */
    private static Set<String> exercisedOperations() throws IOException {
        Set<String> exercised = new TreeSet<>();
        for (Path file : goldenFiles()) {
            String operation = contract.operationOf(read(file));
            if (operation != null) {
                exercised.add(operation);
            }
        }
        return exercised;
    }

    private static List<Path> goldenFiles() throws IOException {
        try (Stream<Path> files = Files.walk(API)) {
            List<Path> list = files.filter(f -> f.toString().endsWith(".json")).sorted().toList();
            if (list.isEmpty()) {
                fail("Aucun golden dans " + API.normalize());
            }
            return list;
        }
    }

    private static JsonNode read(Path file) {
        return JSON.readTree(file.toFile());
    }
}
