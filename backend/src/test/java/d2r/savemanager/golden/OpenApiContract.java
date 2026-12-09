package d2r.savemanager.golden;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import com.networknt.schema.Error;
import com.networknt.schema.Schema;
import com.networknt.schema.SchemaLocation;
import com.networknt.schema.SchemaRegistry;
import com.networknt.schema.SchemaRegistryConfig;
import com.networknt.schema.dialect.Dialect;
import com.networknt.schema.dialect.Dialects;
import com.networknt.schema.keyword.DisallowUnknownKeywordFactory;

import tools.jackson.core.JacksonException;
import tools.jackson.databind.JsonNode;
import tools.jackson.databind.json.JsonMapper;
import tools.jackson.databind.node.JsonNodeFactory;
import tools.jackson.databind.node.ObjectNode;
import tools.jackson.dataformat.yaml.YAMLMapper;

/**
 * Contrat OpenAPI 3.1 de l'API ({@code doc/technical/openapi.yaml}) et vérification d'un échange golden
 * ({@code golden/api/<langue>/*.json} : requête, code HTTP, Content-Type, corps) contre l'opération qui lui
 * correspond (méthode et chemin). Les schémas sont évalués par networknt json-schema-validator (dialecte OpenAPI 3.1,
 * assertions de {@code format} actives).
 * <p>
 * Une route absente du contrat doit répondre comme {@code components/responses/UnknownRoute} (404), une méthode
 * absente d'une route comme {@code components/responses/MethodNotAllowed} (405) : ce sont les erreurs que Spring
 * produit lui-même.
 */
final class OpenApiContract {

    /** IRI sous lequel le contrat est servi au validateur (aucun accès réseau : chargé depuis la mémoire) */
    private static final String IRI = "https://d2r-save-manager.local/openapi.yaml";
    private static final List<String> METHODS = List.of("get", "put", "post", "patch", "delete");
    private static final JsonMapper JSON = JsonMapper.builder().build();
    private static final JsonNodeFactory NODES = JsonNodeFactory.instance;

    /**
     * Valeurs typées plausibles des marqueurs de normalisation des golden (golden/README.md), par nom de champ :
     * le schéma est appliqué à une valeur du vrai type, sans être assoupli.
     */
    private static final Map<String, JsonNode> MARKERS = Map.of(
            "scannedAt", NODES.numberNode(1767225600000L),
            "startedAt", NODES.stringNode("2026-01-01T00:00:00.000Z"),
            "timestamp", NODES.stringNode("2026-01-01T00:00:00.000Z"),
            "durationMs", NODES.numberNode(136L),
            "revision", NODES.stringNode("13a495f17d0471ce"),
            "fingerprint", NODES.stringNode("13a495f17d0471ce"));
    private static final Set<String> MARKER_VALUES = Set.of("<TIMESTAMP>", "<DURATION>", "<REVISION>");
    private static final String SAVES_DIR = "<SAVES_DIR>";
    /** chemin plausible du dossier des sauvegardes, à la place de {@code <SAVES_DIR>} */
    private static final String SAVES_DIR_VALUE = "/home/joueur/Saved Games/Diablo II Resurrected";

    private final JsonNode root;
    private final SchemaRegistry registry;
    /** chemin de base des routes ({@code servers[0].url}, ex. {@code /api}) */
    private final String basePath;

    private OpenApiContract(String yaml) {
        this.root = YAMLMapper.builder().build().readTree(yaml);
        // mot-clé inconnu (faute de frappe) refusé au lieu d'être ignoré
        Dialect dialect = Dialect.builder(Dialects.getOpenApi31())
                .unknownKeywordFactory(DisallowUnknownKeywordFactory.getInstance())
                .build();
        this.registry = SchemaRegistry.withDialect(dialect, builder -> builder
                .schemaRegistryConfig(SchemaRegistryConfig.builder().formatAssertionsEnabled(true).build())
                .resourceLoaders(loaders -> loaders.resources(Map.of(IRI, yaml))));
        this.basePath = root.path("servers").path(0).path("url").asString("");
    }

    static OpenApiContract load(Path file) throws IOException {
        return parse(Files.readString(file, StandardCharsets.UTF_8));
    }

    /** contrat lu depuis son texte YAML */
    static OpenApiContract parse(String yaml) {
        return new OpenApiContract(yaml);
    }

    /** opérations du contrat, sous la forme {@code GET /api/status} */
    Set<String> operations() {
        Set<String> ops = new HashSet<>();
        for (String template : root.path("paths").propertyNames()) {
            for (String method : METHODS) {
                if (root.path("paths").path(template).has(method)) {
                    ops.add(method.toUpperCase() + " " + basePath + template);
                }
            }
        }
        return ops;
    }

    /** opération du contrat exercée par un échange golden, ou null (route ou méthode absente du contrat) */
    String operationOf(JsonNode exchange) {
        String method = exchange.path("request").path("method").asString().toLowerCase();
        Route route = route(exchange.path("request").path("path").asString());
        if (route == null || !pathItem(route).has(method)) {
            return null;
        }
        return method.toUpperCase() + " " + basePath + route.template();
    }

    /** route du contrat d'un chemin ({@code /api/folders/Nope} → {@code /folders/{name}}), ou null */
    private Route route(String path) {
        if (!path.startsWith(basePath)) {
            return null;
        }
        String relative = path.substring(basePath.length());
        for (String template : root.path("paths").propertyNames()) {
            List<String> names = new ArrayList<>();
            Matcher m = Pattern.compile("\\{([^}]+)}").matcher(template);
            StringBuilder regex = new StringBuilder();
            int last = 0;
            while (m.find()) {
                regex.append(Pattern.quote(template.substring(last, m.start()))).append("([^/]+)");
                names.add(m.group(1));
                last = m.end();
            }
            regex.append(Pattern.quote(template.substring(last)));
            Matcher match = Pattern.compile(regex.toString()).matcher(relative);
            if (match.matches()) {
                Map<String, String> params = new LinkedHashMap<>();
                for (int i = 0; i < names.size(); i++) {
                    params.put(names.get(i), match.group(i + 1));
                }
                return new Route(template, params);
            }
        }
        return null;
    }

    private record Route(String template, Map<String, String> params) {
    }

    private JsonNode pathItem(Route route) {
        return root.path("paths").path(route.template());
    }

    /**
     * Écarts d'un échange golden au contrat : vide s'il le respecte. Chaque écart nomme le chemin JSON fautif
     * ({@code $.items[0].item.tier}) et la règle violée.
     */
    List<String> check(JsonNode exchange) {
        List<String> errors = new ArrayList<>();
        JsonNode request = exchange.path("request");
        JsonNode response = exchange.path("response");
        String method = request.path("method").asString().toLowerCase();
        int status = response.path("status").asInt();
        Route route = route(request.path("path").asString());

        String responsePointer;
        if (route == null) {
            expectStatus(errors, status, 404, "route absente du contrat");
            responsePointer = "/components/responses/UnknownRoute";
        } else if (!pathItem(route).has(method)) {
            expectStatus(errors, status, 405, "méthode absente du contrat pour " + basePath + route.template());
            responsePointer = "/components/responses/MethodNotAllowed";
        } else {
            String operation = "/paths/" + escape(route.template()) + "/" + method;
            List<String> requestErrors = checkRequest(operation, route, request);
            // une requête hors contrat ne doit jamais aboutir : le serveur la refuse (4xx)
            if (!requestErrors.isEmpty() && status / 100 != 4) {
                errors.add("requête hors contrat, mais réponse " + status + " : " + requestErrors);
            }
            responsePointer = operation + "/responses/" + status;
            if (at(responsePointer).isMissingNode()) {
                errors.add("code HTTP " + status + " non déclaré pour " + method.toUpperCase() + " " + basePath
                        + route.template());
                return errors;
            }
        }
        checkResponse(errors, responsePointer, response);
        return errors;
    }

    private static void expectStatus(List<String> errors, int status, int expected, String why) {
        if (status != expected) {
            errors.add(why + " : code HTTP " + expected + " attendu, " + status + " reçu");
        }
    }

    // ------------------------------------------------------------------ requête

    private List<String> checkRequest(String operation, Route route, JsonNode request) {
        List<String> errors = new ArrayList<>();
        Map<String, String> query = new LinkedHashMap<>();
        request.path("params").properties().forEach(e -> query.put(e.getKey(), e.getValue().asString()));
        Set<String> declared = new HashSet<>();
        for (String owner : List.of("/paths/" + escape(route.template()), operation)) {
            JsonNode params = at(owner).path("parameters");
            for (int i = 0; i < params.size(); i++) {
                String pointer = resolve(owner + "/parameters/" + i);
                JsonNode param = at(pointer);
                String name = param.path("name").asString();
                String in = param.path("in").asString();
                String value = "path".equals(in) ? route.params().get(name) : query.get(name);
                if ("query".equals(in)) {
                    declared.add(name);
                }
                if (value == null) {
                    if (param.path("required").asBoolean(false)) {
                        errors.add("paramètre requis absent : " + name);
                    }
                    continue;
                }
                JsonNode typed = typed(value, param.path("schema"));
                validate(pointer + "/schema", typed).forEach(e -> errors.add("paramètre " + name + " " + e));
            }
        }
        query.keySet().stream().filter(name -> !declared.contains(name))
                .forEach(name -> errors.add("paramètre non déclaré : " + name));

        JsonNode body = request.path("body");
        String bodyPointer = resolve(operation + "/requestBody");
        if (at(bodyPointer).isMissingNode()) {
            if (!body.isNull()) {
                errors.add("corps de requête non prévu");
            }
            return errors;
        }
        if (body.isNull()) {
            if (at(bodyPointer).path("required").asBoolean(false)) {
                errors.add("corps de requête requis absent");
            }
            return errors;
        }
        JsonNode json;
        try {
            json = JSON.readTree(body.asString().replace(SAVES_DIR, SAVES_DIR_VALUE));
        } catch (JacksonException e) {
            errors.add("corps de requête : JSON mal formé");
            return errors;
        }
        validate(bodyPointer + "/content/" + escape("application/json") + "/schema", json)
                .forEach(e -> errors.add("corps de requête " + e));
        return errors;
    }

    /** valeur d'un paramètre de requête convertie dans le type de son schéma (texte si la conversion échoue) */
    private static JsonNode typed(String value, JsonNode schema) {
        String type = schema.path("type").asString("");
        if ("integer".equals(type) && value.matches("-?\\d{1,18}")) {
            return NODES.numberNode(Long.parseLong(value));
        }
        if ("boolean".equals(type) && (value.equals("true") || value.equals("false"))) {
            return NODES.booleanNode(Boolean.parseBoolean(value));
        }
        return NODES.stringNode(value);
    }

    // ------------------------------------------------------------------ réponse

    private void checkResponse(List<String> errors, String responsePointer, JsonNode response) {
        String pointer = resolve(responsePointer);
        JsonNode content = at(pointer).path("content");
        String contentType = response.path("contentType").asString(null);
        JsonNode body = withMarkers(response.path("body"));
        if (content.isMissingNode()) {
            if (!body.isNull() || contentType != null) {
                errors.add("réponse sans corps attendue");
            }
            return;
        }
        if (contentType == null || !content.has(contentType)) {
            errors.add("Content-Type " + contentType + " non déclaré (attendus : " + content.propertyNames() + ")");
            return;
        }
        leftoverMarkers(body, "$", errors);
        errors.addAll(validate(pointer + "/content/" + escape(contentType) + "/schema", body));
    }

    /** copie du corps où chaque marqueur de normalisation devient une valeur typée plausible */
    private static JsonNode withMarkers(JsonNode node) {
        if (node.isObject()) {
            ObjectNode copy = NODES.objectNode();
            node.properties().forEach(e -> {
                JsonNode marker = MARKERS.get(e.getKey());
                boolean isMarker = e.getValue().isString() && MARKER_VALUES.contains(e.getValue().asString());
                copy.set(e.getKey(), marker != null && isMarker ? marker : withMarkers(e.getValue()));
            });
            return copy;
        }
        if (node.isArray()) {
            var copy = NODES.arrayNode();
            node.values().forEach(v -> copy.add(withMarkers(v)));
            return copy;
        }
        if (node.isString() && node.asString().contains(SAVES_DIR)) {
            return NODES.stringNode(node.asString().replace(SAVES_DIR, SAVES_DIR_VALUE));
        }
        return node;
    }

    /** un marqueur resté en place (champ que golden/README.md ne normalise pas) est une erreur */
    private static void leftoverMarkers(JsonNode node, String path, List<String> errors) {
        if (node.isObject()) {
            node.properties().forEach(e -> leftoverMarkers(e.getValue(), path + "." + e.getKey(), errors));
        } else if (node.isArray()) {
            for (int i = 0; i < node.size(); i++) {
                leftoverMarkers(node.get(i), path + "[" + i + "]", errors);
            }
        } else if (node.isString() && MARKER_VALUES.contains(node.asString())) {
            errors.add(path + ": marqueur " + node.asString() + " sur un champ non normalisé");
        }
    }

    // ------------------------------------------------------------------ outils

    private List<String> validate(String schemaPointer, JsonNode instance) {
        Schema schema = registry.getSchema(SchemaLocation.of(IRI + "#" + schemaPointer));
        return schema.validate(instance).stream().map(OpenApiContract::describe).toList();
    }

    /** écart lisible : chemin JSON fautif ({@code /items/0/item}, {@code /} pour la racine), puis la règle violée */
    private static String describe(Error error) {
        String location = error.getInstanceLocation().toString();
        return (location.isEmpty() ? "/" : location) + " : " + error.getMessage();
    }

    private JsonNode at(String pointer) {
        return root.at(pointer);
    }

    /** suit les {@code $ref} internes ({@code #/components/...}) jusqu'à l'objet qu'ils désignent */
    private String resolve(String pointer) {
        String current = pointer;
        for (int i = 0; i < 10 && at(current).has("$ref"); i++) {
            current = at(current).path("$ref").asString().substring(1);
        }
        return current;
    }

    /** segment de pointeur JSON (RFC 6901) : {@code ~} → {@code ~0}, {@code /} → {@code ~1} */
    private static String escape(String segment) {
        return segment.replace("~", "~0").replace("/", "~1");
    }
}
