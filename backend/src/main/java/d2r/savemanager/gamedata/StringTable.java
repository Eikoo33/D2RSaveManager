package d2r.savemanager.gamedata;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import tools.jackson.core.type.TypeReference;
import tools.jackson.databind.json.JsonMapper;

/**
 * Textes localisés du jeu (anglais et français), indexés par clé et par identifiant numérique.
 */
public final class StringTable {

    public record Entry(int id, String key, String en, String fr) {
        public String text(Language lang) {
            String value = lang == Language.FR ? fr : en;
            return value == null || value.isEmpty() ? en : value;
        }
    }

    private final Map<String, Entry> byKey = new HashMap<>();
    private final Map<String, Entry> byKeyLower = new HashMap<>();
    private final Map<Integer, Entry> byId = new HashMap<>();

    public static StringTable load(String... resources) {
        StringTable table = new StringTable();
        JsonMapper mapper = JsonMapper.builder().build();
        for (String resource : resources) {
            try (InputStream in = StringTable.class.getResourceAsStream(resource)) {
                if (in == null) {
                    throw new IllegalStateException("Ressource introuvable : " + resource);
                }
                List<Map<String, Object>> list = mapper.readValue(in, new TypeReference<>() {
                });
                for (Map<String, Object> e : list) {
                    Object idObj = e.get("id");
                    int id = idObj instanceof Number n ? n.intValue() : -1;
                    String key = String.valueOf(e.get("Key"));
                    Entry entry = new Entry(id, key, str(e.get("enUS")), str(e.get("frFR")));
                    table.byKey.putIfAbsent(key, entry);
                    table.byKeyLower.putIfAbsent(key.toLowerCase(), entry);
                    if (id >= 0) {
                        table.byId.putIfAbsent(id, entry);
                    }
                }
            } catch (IOException e) {
                throw new UncheckedIOException(e);
            }
        }
        return table;
    }

    private static String str(Object o) {
        return o == null ? "" : o.toString();
    }

    public Entry entry(String key) {
        if (key == null || key.isEmpty()) {
            return null;
        }
        Entry e = byKey.get(key);
        return e != null ? e : byKeyLower.get(key.toLowerCase());
    }

    public Entry entry(int id) {
        return byId.get(id);
    }

    /** Texte pour la clé, ou la clé elle-même si elle est inconnue. */
    public String get(String key, Language lang) {
        Entry e = entry(key);
        return e == null ? (key == null ? "" : key) : e.text(lang);
    }

    /** Texte pour la clé, ou {@code null} si elle est inconnue. */
    public String find(String key, Language lang) {
        Entry e = entry(key);
        return e == null ? null : e.text(lang);
    }
}
