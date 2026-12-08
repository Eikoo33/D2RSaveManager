package d2r.savemanager.golden;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.fail;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Set;
import java.util.stream.Stream;

/**
 * Comparaison aux fichiers golden de {@code ../golden} (voir {@code golden/README.md} à la racine du dépôt).
 * <p>
 * Par défaut, compare ; avec {@code -Dgolden.update=true}, réécrit les fichiers et supprime ceux qui ne correspondent
 * plus à rien : c'est le seul cas où un test écrit hors d'un {@code @TempDir}, et il n'est jamais actif sous PIT.
 */
final class Golden {

    static final Path ROOT = Path.of("../golden");
    static final boolean UPDATE = Boolean.getBoolean("golden.update");

    private Golden() {
    }

    /** compare au fichier golden (ou le réécrit en mode mise à jour), en signalant la première ligne différente */
    static void check(Path golden, String actual) throws IOException {
        if (UPDATE) {
            Files.createDirectories(golden.getParent());
            Files.writeString(golden, actual, StandardCharsets.UTF_8);
            return;
        }
        if (!Files.exists(golden)) {
            fail("Fichier golden manquant : " + golden.normalize() + " (régénérer avec -Dgolden.update=true)");
        }
        String expected = Files.readString(golden, StandardCharsets.UTF_8);
        if (expected.equals(actual)) {
            return;
        }
        String[] e = expected.split("\n", -1);
        String[] a = actual.split("\n", -1);
        int line = 0;
        while (line < e.length && line < a.length && e[line].equals(a[line])) {
            line++;
        }
        assertEquals(line < e.length ? e[line] : "<fin du fichier>", line < a.length ? a[line] : "<fin du fichier>",
                "Fichier golden différent : " + golden.normalize() + ", ligne " + (line + 1));
    }

    /**
     * Aucun fichier de {@code folder} (sous-dossiers compris) hors de {@code expected} : en mode mise à jour, les
     * fichiers en trop sont supprimés, sinon le test échoue. Un dossier absent est ignoré (les fichiers manquants sont
     * signalés par {@link #check}).
     */
    static void noStaleFile(Path folder, Set<Path> expected) throws IOException {
        if (!Files.isDirectory(folder)) {
            return;
        }
        Set<Path> wanted = Set.copyOf(expected.stream().map(Path::normalize).toList());
        try (Stream<Path> files = Files.walk(folder)) {
            for (Path file : files.filter(Files::isRegularFile).toList()) {
                if (wanted.contains(file.normalize())) {
                    continue;
                }
                if (UPDATE) {
                    Files.delete(file);
                } else {
                    fail("Fichier golden sans requête ni sauvegarde de référence : " + file.normalize());
                }
            }
        }
    }
}
