package d2r.savemanager.golden;

import java.lang.reflect.Field;
import java.lang.reflect.Modifier;
import java.lang.reflect.RecordComponent;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;

/**
 * JSON des fichiers golden : indentation de deux espaces, une valeur par ligne, {@code []} / {@code {}} pour un
 * tableau ou un objet vide, caractères non ASCII tels quels, {@code \n} final. C'est la sortie de
 * {@code serde_json::to_string_pretty} sur un {@code serde_json::Value}, plus le saut de ligne final.
 * <p>
 * {@link #write} garde l'ordre des clés de chaque {@code Map} ; {@link #tree} construit un arbre aux clés triées
 * (golden parse / describe).
 */
final class GoldenJson {

    private GoldenJson() {
    }

    /** arbre de Map triées, listes, chaînes, nombres, booléens et null : records par composants, autres par champs publics */
    static Object tree(Object o) {
        if (o == null || o instanceof String || o instanceof Number || o instanceof Boolean) {
            return o;
        }
        if (o instanceof int[] array) {
            return Arrays.stream(array).boxed().toList();
        }
        if (o instanceof List<?> list) {
            return list.stream().map(GoldenJson::tree).toList();
        }
        Map<String, Object> map = new TreeMap<>();
        if (o instanceof Map<?, ?> m) {
            m.forEach((k, v) -> map.put((String) k, tree(v)));
            return map;
        }
        try {
            if (o instanceof Record) {
                for (RecordComponent c : o.getClass().getRecordComponents()) {
                    map.put(c.getName(), tree(c.getAccessor().invoke(o)));
                }
            } else {
                for (Field f : o.getClass().getFields()) {
                    if (!Modifier.isStatic(f.getModifiers())) {
                        map.put(f.getName(), tree(f.get(o)));
                    }
                }
            }
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
        return map;
    }

    static String write(Object tree) {
        StringBuilder out = new StringBuilder();
        write(out, tree, "");
        return out.append('\n').toString();
    }

    private static void write(StringBuilder out, Object o, String indent) {
        String inner = indent + "  ";
        if (o instanceof Map<?, ?> map) {
            if (map.isEmpty()) {
                out.append("{}");
                return;
            }
            out.append("{\n");
            int i = 0;
            for (Map.Entry<?, ?> e : map.entrySet()) {
                out.append(inner);
                string(out, (String) e.getKey());
                out.append(": ");
                write(out, e.getValue(), inner);
                out.append(++i < map.size() ? ",\n" : "\n");
            }
            out.append(indent).append('}');
        } else if (o instanceof List<?> list) {
            if (list.isEmpty()) {
                out.append("[]");
                return;
            }
            out.append("[\n");
            for (int i = 0; i < list.size(); i++) {
                out.append(inner);
                write(out, list.get(i), inner);
                out.append(i + 1 < list.size() ? ",\n" : "\n");
            }
            out.append(indent).append(']');
        } else if (o instanceof String s) {
            string(out, s);
        } else {
            out.append(o); // null, nombre entier ou booléen
        }
    }

    /** échappement de serde_json : guillemet, barre oblique inverse et caractères de contrôle seulement */
    private static void string(StringBuilder out, String s) {
        out.append('"');
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            switch (c) {
                case '"' -> out.append("\\\"");
                case '\\' -> out.append("\\\\");
                case '\b' -> out.append("\\b");
                case '\f' -> out.append("\\f");
                case '\n' -> out.append("\\n");
                case '\r' -> out.append("\\r");
                case '\t' -> out.append("\\t");
                default -> {
                    if (c < 0x20) {
                        out.append(String.format("\\u%04x", (int) c));
                    } else {
                        out.append(c);
                    }
                }
            }
        }
        out.append('"');
    }
}
