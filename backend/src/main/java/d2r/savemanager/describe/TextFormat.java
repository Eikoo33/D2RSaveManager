package d2r.savemanager.describe;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Mise en forme des textes du jeu : formats printf ("%+d à la Force"), arguments positionnels
 * ("%0%% de chances de lancer %2") et règles d'accord du français ("a0n1:%1 %0" avec des
 * variantes "[ms]solide[fs]solide...").
 */
public final class TextFormat {

    private static final Pattern RULE = Pattern.compile("^((?:[an]\\d)+):");
    private static final Pattern TAG = Pattern.compile("\\[([a-z]{2})\\]");
    private static final Pattern COLOR = Pattern.compile("ÿc.");

    private TextFormat() {
    }

    /** Variantes d'un texte balisé : genre → texte. Clé "" si non balisé. */
    static Map<String, String> variants(String text) {
        Map<String, String> result = new LinkedHashMap<>();
        if (text == null) {
            result.put("", "");
            return result;
        }
        Matcher m = TAG.matcher(text);
        int lastEnd = -1;
        String lastTag = null;
        boolean any = false;
        while (m.find()) {
            if (lastTag != null) {
                result.putIfAbsent(lastTag, text.substring(lastEnd, m.start()));
            } else if (m.start() > 0) {
                result.putIfAbsent("", text.substring(0, m.start()));
            }
            lastTag = m.group(1);
            lastEnd = m.end();
            any = true;
        }
        if (!any) {
            result.put("", text);
        } else {
            result.putIfAbsent(lastTag, text.substring(lastEnd));
        }
        return result;
    }

    /** Texte sans balises de genre (première variante). */
    public static String plain(String text) {
        if (text == null) {
            return "";
        }
        String first = variants(text).values().iterator().next();
        return COLOR.matcher(first).replaceAll("").trim();
    }

    /** Genre d'un nom balisé ("[fs]Coiffe" → "fs"), ou null. */
    static String gender(String text) {
        if (text == null) {
            return null;
        }
        Matcher m = TAG.matcher(text);
        return m.find() && m.start() == 0 ? m.group(1) : null;
    }

    private static String agree(String text, String gender) {
        Map<String, String> v = variants(text);
        String chosen = gender != null ? v.get(gender) : null;
        if (chosen == null) {
            chosen = v.values().iterator().next();
        }
        return chosen;
    }

    /**
     * Formate un nom d'objet : les arguments sont des textes (éventuellement balisés).
     */
    public static String formatName(String format, String... args) {
        String fmt = format == null ? "" : format;
        String[] resolved = new String[args.length];
        Matcher rule = RULE.matcher(fmt);
        if (rule.find()) {
            String spec = rule.group(1);
            fmt = fmt.substring(rule.end());
            int noun = -1;
            List<Integer> adjectives = new ArrayList<>();
            for (int i = 0; i + 1 < spec.length(); i += 2) {
                int idx = spec.charAt(i + 1) - '0';
                if (spec.charAt(i) == 'n') {
                    noun = idx;
                } else {
                    adjectives.add(idx);
                }
            }
            String gender = noun >= 0 && noun < args.length ? gender(args[noun]) : null;
            for (int a : adjectives) {
                if (a >= 0 && a < args.length) {
                    resolved[a] = agree(args[a], gender);
                }
            }
        }
        Object[] values = new Object[args.length];
        for (int i = 0; i < args.length; i++) {
            values[i] = resolved[i] != null ? resolved[i].trim() : plain(args[i]);
        }
        return cleanSpaces(format(fmt, values));
    }

    private static String cleanSpaces(String s) {
        return s.replaceAll("\\s{2,}", " ").trim();
    }

    /**
     * Formatage printf simplifié : %d %i %u %+d %s %% et arguments positionnels %0..%9.
     */
    public static String format(String format, Object... args) {
        if (format == null) {
            return "";
        }
        // typographie française : "%d%<espace insécable>%" signifie "%d %%"
        String fmt = COLOR.matcher(format).replaceAll("").replace("% %", " %%");
        Matcher rule = RULE.matcher(fmt);
        if (rule.find()) {
            fmt = fmt.substring(rule.end());
        }
        StringBuilder out = new StringBuilder();
        int next = 0;
        int i = 0;
        while (i < fmt.length()) {
            char ch = fmt.charAt(i);
            if (ch != '%' || i + 1 >= fmt.length()) {
                out.append(ch);
                i++;
                continue;
            }
            char n = fmt.charAt(i + 1);
            if (n == '%') {
                out.append('%');
                i += 2;
                continue;
            }
            if (Character.isDigit(n)) {
                int idx = n - '0';
                out.append(idx < args.length ? str(args[idx], false) : "");
                i += 2;
                continue;
            }
            // drapeaux et largeur
            int j = i + 1;
            boolean plus = false;
            while (j < fmt.length() && "+- 0#".indexOf(fmt.charAt(j)) >= 0) {
                if (fmt.charAt(j) == '+') {
                    plus = true;
                }
                j++;
            }
            while (j < fmt.length() && Character.isDigit(fmt.charAt(j))) {
                j++;
            }
            if (j >= fmt.length()) {
                out.append(fmt, i, fmt.length());
                break;
            }
            char conv = fmt.charAt(j);
            switch (conv) {
                case 'd', 'i', 'u' -> out.append(next < args.length ? str(args[next++], plus) : "");
                case 's' -> out.append(next < args.length ? str(args[next++], false) : "");
                case '%' -> out.append('%');
                default -> out.append(fmt, i, j + 1);
            }
            i = j + 1;
        }
        return out.toString().trim();
    }

    private static String str(Object arg, boolean plus) {
        if (arg instanceof Number num) {
            long v = num.longValue();
            return plus && v >= 0 ? "+" + v : Long.toString(v);
        }
        return arg == null ? "" : plain(arg.toString());
    }
}
