package d2r.savemanager.quality;

import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assertions.fail;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

import javax.xml.parsers.DocumentBuilderFactory;

import org.junit.jupiter.api.Test;
import org.w3c.dom.Document;
import org.w3c.dom.Element;
import org.w3c.dom.NodeList;

/**
 * Barrière de mutation : sur le code qui écrit sur le disque (cibles PIT du pom), chaque mutant survivant ou non
 * couvert est soit tué par un test, soit inscrit dans {@code quality/pit-survivors.txt} avec une justification
 * qu'un relecteur peut contester.
 *
 * <p>Pas de score ni de seuil : le registre doit correspondre exactement aux survivants. Un nouveau survivant fait
 * échouer, un survivant tué aussi (il faut retirer sa ligne).
 *
 * <p>Clé d'un mutant : {@code Classe#méthode | mutateur | description}, sans numéro de ligne pour qu'une
 * modification ailleurs dans le fichier ne change pas le registre.
 */
class PitSurvivorLedgerTest {

    private static final Path REPORT = Path.of("target/pit-reports/mutations.xml");
    private static final Set<String> NOT_KILLED = Set.of("SURVIVED", "NO_COVERAGE");

    static String key(String cls, String method, String mutator, String description) {
        String shortMutator = mutator.substring(mutator.lastIndexOf('.') + 1);
        return cls + "#" + method + " | " + shortMutator + " | " + description;
    }

    @Test
    void everySurvivingMutantIsJustified() throws Exception {
        assertTrue(Files.isRegularFile(REPORT), "rapport PIT absent : lance mvn verify");
        Document doc = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(REPORT.toFile());
        NodeList mutations = doc.getElementsByTagName("mutation");
        Map<String, Integer> survivors = new LinkedHashMap<>();
        for (int i = 0; i < mutations.getLength(); i++) {
            Element m = (Element) mutations.item(i);
            if (!NOT_KILLED.contains(m.getAttribute("status"))) {
                continue;
            }
            String k = key(text(m, "mutatedClass"), text(m, "mutatedMethod"), text(m, "mutator"),
                    text(m, "description"));
            survivors.merge(k, 1, Integer::sum);
        }

        Ledger ledger = Ledger.read("pit-survivors.txt");
        List<String> problems = new ArrayList<>(ledger.problems());
        problems.addAll(Ledger.diff(survivors, ledger.counts(),
                "mutant survivant non justifié (écris le test qui le tue, ou justifie-le ; voir target/pit-reports/index.html)",
                "mutant désormais tué : retire la ligne de pit-survivors.txt"));
        if (!problems.isEmpty()) {
            fail(problems.size() + " écart(s) avec quality/pit-survivors.txt :\n  " + String.join("\n  ", problems));
        }
    }

    private static String text(Element e, String tag) {
        return e.getElementsByTagName(tag).item(0).getTextContent().strip();
    }
}
