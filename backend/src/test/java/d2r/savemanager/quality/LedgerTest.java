package d2r.savemanager.quality;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.List;
import java.util.Map;

import org.junit.jupiter.api.Test;

/** La comparaison rapport / registre : écarts dans les deux sens, en tenant compte des répétitions. */
class LedgerTest {

    @Test
    void identicalSetsHaveNoDifference() {
        assertEquals(List.of(), Ledger.diff(Map.of("a", 2), Map.of("a", 2), "nouveau", "périmé"));
    }

    @Test
    void reportsNewAndStaleEntriesWithMultiplicity() {
        List<String> d = Ledger.diff(Map.of("a", 3, "b", 1), Map.of("a", 1, "c", 1), "nouveau", "périmé");
        assertEquals(List.of("nouveau : a", "nouveau : a", "nouveau : b", "périmé : c").stream().sorted().toList(),
                d.stream().sorted().toList());
    }

    @Test
    void pitKeyHasNoLineNumberAndAShortMutatorName() {
        assertEquals("p.C#m | NegateConditionalsMutator | negated conditional", PitSurvivorLedgerTest.key("p.C", "m",
                "org.pitest.mutationtest.engine.gregor.mutators.NegateConditionalsMutator", "negated conditional"));
    }
}
