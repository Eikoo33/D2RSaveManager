package d2r.savemanager.gamedata;

import java.io.InputStream;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;

import tools.jackson.core.type.TypeReference;
import tools.jackson.databind.json.JsonMapper;

/**
 * Textes localisés du jeu (anglais et français), indexés par clé.
 */
public final class StringTable {

    public record Entry(int id, String key, String en, String fr) {
        public String text(Language lang) {
            String value = lang == Language.FR ? fr : en;
            return value.isEmpty() ? en : value;
        }
    }

    private final Map<String, Entry> byKey = new HashMap<>();
    private final Map<String, Entry> byKeyLower = new HashMap<>();

    public static StringTable load(String... resources) {
        StringTable table = new StringTable();
        JsonMapper mapper = JsonMapper.builder().build();
        for (String resource : resources) {
            InputStream in = StringTable.class.getResourceAsStream(resource);
            if (in == null) {
                throw new IllegalStateException("Ressource introuvable : " + resource);
            }
            // Jackson ferme le flux à la fin de la lecture (AUTO_CLOSE_SOURCE)
            List<Map<String, Object>> list = mapper.readValue(in, new TypeReference<>() {
            });
            for (Map<String, Object> e : list) {
                String key = String.valueOf(e.get("Key"));
                Entry entry = new Entry(((Number) e.get("id")).intValue(), key, str(e.get("enUS")), str(e.get("frFR")));
                table.byKey.putIfAbsent(key, entry);
                table.byKeyLower.putIfAbsent(key.toLowerCase(), entry);
            }
        }
        return table;
    }

    private static String str(Object o) {
        return Objects.toString(o, "");
    }

    public Entry entry(String key) {
        if (key == null || key.isEmpty()) {
            return null;
        }
        Entry e = byKey.get(key);
        return e != null ? e : byKeyLower.get(key.toLowerCase());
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
