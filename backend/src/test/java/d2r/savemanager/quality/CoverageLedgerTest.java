package d2r.savemanager.quality;

import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assertions.fail;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

import org.junit.jupiter.api.Test;

/**
 * Barrière de couverture : chaque classe du backend est couverte à 100 % (lignes et branches, rapport JaCoCo de
 * {@code mvn verify}), sauf celles du registre {@code quality/coverage-ledger.txt}.
 *
 * <p>Le registre est un ensemble exact : une classe incomplète absente du registre fait échouer, et une classe du
 * registre devenue complète aussi (il faut l'en retirer). Il ne peut donc que rétrécir, jamais se dégrader en
 * silence.
 */
class CoverageLedgerTest {

    private static final Path REPORT = Path.of("target/site/jacoco/jacoco.csv");

    @Test
    void everyClassIsFullyCoveredOrListedInTheLedger() throws IOException {
        assertTrue(Files.isRegularFile(REPORT), "rapport JaCoCo absent : lance mvn verify");
        Map<String, Integer> incomplete = new LinkedHashMap<>();
        List<String> all = new ArrayList<>();
        List<String> rows = Files.readAllLines(REPORT);
        List<String> header = List.of(rows.get(0).split(","));
        int pkg = header.indexOf("PACKAGE");
        int cls = header.indexOf("CLASS");
        int lineMissed = header.indexOf("LINE_MISSED");
        int branchMissed = header.indexOf("BRANCH_MISSED");
        for (String row : rows.subList(1, rows.size())) {
            String[] c = row.split(",");
            String name = c[pkg] + "." + c[cls];
            all.add(name);
            int missedLines = Integer.parseInt(c[lineMissed]);
            int missedBranches = Integer.parseInt(c[branchMissed]);
            if (missedLines > 0 || missedBranches > 0) {
                incomplete.put(name, 1);
            }
        }

        Ledger ledger = Ledger.read("coverage-ledger.txt");
        List<String> problems = new ArrayList<>(ledger.problems());
        ledger.counts().forEach((k, c) -> {
            if (c > 1) {
                problems.add("inscrite deux fois : " + k);
            }
            if (!all.contains(k)) {
                problems.add("classe inconnue (renommée ou supprimée ?) : " + k);
            }
        });
        Map<String, Integer> known = new LinkedHashMap<>();
        ledger.counts().forEach((k, c) -> known.put(k, 1));
        problems.addAll(Ledger.diff(incomplete, known,
                "pas couverte à 100 % (ajoute les tests manquants ; voir target/site/jacoco/index.html)",
                "couverte à 100 % : retire-la de coverage-ledger.txt"));
        if (!problems.isEmpty()) {
            fail(problems.size() + " écart(s) avec quality/coverage-ledger.txt :\n  " + String.join("\n  ", problems));
        }
    }
}
