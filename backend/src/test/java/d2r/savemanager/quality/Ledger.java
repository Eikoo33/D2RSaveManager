package d2r.savemanager.quality;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Registre d'exceptions d'une barrière de qualité (src/test/resources/quality/*.txt).
 *
 * <p>Une ligne par exception : {@code clé | justification}. Les lignes vides et celles qui commencent par
 * {@code #} sont ignorées. Une clé peut revenir plusieurs fois (plusieurs mutants identiques dans une méthode) :
 * le registre est un multi-ensemble, comparé exactement au rapport.
 */
record Ledger(Path file, Map<String, Integer> counts, List<String> problems) {

    static final Path DIR = Path.of("src/test/resources/quality");

    static Ledger read(String name) throws IOException {
        Path file = DIR.resolve(name);
        Map<String, Integer> counts = new LinkedHashMap<>();
        List<String> problems = new ArrayList<>();
        int n = 0;
        for (String line : Files.readAllLines(file, StandardCharsets.UTF_8)) {
            n++;
            String l = line.strip();
            if (l.isEmpty() || l.startsWith("#")) {
                continue;
            }
            int sep = l.lastIndexOf(" | ");
            String key = sep < 0 ? l : l.substring(0, sep).strip();
            String why = sep < 0 ? "" : l.substring(sep + 3).strip();
            if (why.isEmpty()) {
                problems.add(name + ":" + n + " sans justification : " + key);
            }
            counts.merge(key, 1, Integer::sum);
        }
        return new Ledger(file, counts, problems);
    }

    /** écarts entre le rapport et le registre, dans les deux sens */
    static List<String> diff(Map<String, Integer> actual, Map<String, Integer> ledger, String missingLabel,
            String staleLabel) {
        List<String> out = new ArrayList<>();
        actual.forEach((k, c) -> {
            int known = ledger.getOrDefault(k, 0);
            for (int i = known; i < c; i++) {
                out.add(missingLabel + " : " + k);
            }
        });
        ledger.forEach((k, c) -> {
            int real = actual.getOrDefault(k, 0);
            for (int i = real; i < c; i++) {
                out.add(staleLabel + " : " + k);
            }
        });
        return out;
    }
}
