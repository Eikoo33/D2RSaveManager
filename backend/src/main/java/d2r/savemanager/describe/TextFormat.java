package d2r.savemanager.describe;

import java.util.LinkedHashMap;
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
        // dans les tables du jeu, un texte balisé commence toujours par sa première balise
        Matcher m = TAG.matcher(text);
        int lastEnd = 0;
        String lastTag = null;
        while (m.find()) {
            if (lastTag != null) {
                result.putIfAbsent(lastTag, text.substring(lastEnd, m.start()));
            }
            lastTag = m.group(1);
            lastEnd = m.end();
        }
        if (lastTag == null) {
            result.put("", text);
        } else {
            result.putIfAbsent(lastTag, text.substring(lastEnd));
        }
        return result;
    }

    /** Texte sans balises de genre (première variante). */
    public static String plain(String text) {
        String first = variants(text).values().iterator().next();
        return COLOR.matcher(first).replaceAll("").trim();
    }

    /** Genre d'un nom balisé ("[fs]Coiffe" → "fs"), ou null. */
    static String gender(String text) {
        Matcher m = TAG.matcher(text);
        return m.find() ? m.group(1) : null;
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
     * Formate un nom d'objet : les arguments sont des textes (éventuellement balisés). Une règle d'accord
     * ("a0n1:") désigne le nom (n) dont le genre accorde les adjectifs (a) ; dans les tables du jeu, elle a
     * toujours un nom et ne désigne que des arguments fournis.
     */
    public static String formatName(String format, String... args) {
        String fmt = format;
        String[] resolved = new String[args.length];
        Matcher rule = RULE.matcher(fmt);
        if (rule.find()) {
            String spec = rule.group(1);
            fmt = fmt.substring(rule.end());
            String gender = gender(args[spec.charAt(spec.indexOf('n') + 1) - '0']);
            for (int i = 0; i < spec.length(); i += 2) {
                if (spec.charAt(i) == 'a') {
                    int a = spec.charAt(i + 1) - '0';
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
     * Formatage printf simplifié, limité à ce qu'emploient les textes du jeu : %d %i %u %s, le drapeau +,
     * %% et les arguments positionnels %0..%9. Chaque format reçoit tous les arguments qu'il désigne.
     */
    public static String format(String format, Object... args) {
        // typographie française : "%d%<espace insécable>%" signifie "%d %%"
        String fmt = COLOR.matcher(format).replaceAll("").replace("%\u00a0%", "\u00a0%%");
        StringBuilder out = new StringBuilder();
        int next = 0;
        int i = 0;
        while (i < fmt.length()) {
            char ch = fmt.charAt(i);
            if (ch != '%') {
                out.append(ch);
                i++;
                continue;
            }
            char n = fmt.charAt(i + 1);
            if (n == '%') {
                out.append('%');
                i += 2;
            } else if (Character.isDigit(n)) {
                out.append(str(args[n - '0'], false));
                i += 2;
            } else {
                // conversion (d, i, u ou s), précédée ou non du drapeau +
                boolean plus = n == '+';
                out.append(str(args[next++], plus));
                i += plus ? 3 : 2;
            }
        }
        return out.toString().trim();
    }

    private static String str(Object arg, boolean plus) {
        if (arg instanceof Number num) {
            long v = num.longValue();
            return plus && v >= 0 ? "+" + v : Long.toString(v);
        }
        return plain(arg.toString());
    }
}
