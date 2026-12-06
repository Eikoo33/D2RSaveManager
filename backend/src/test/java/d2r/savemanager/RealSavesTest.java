package d2r.savemanager;

import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.stream.Stream;

import org.junit.jupiter.api.Assumptions;
import org.junit.jupiter.api.Test;

import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.D2sParser;
import d2r.savemanager.parser.ParsedCharacter;

/**
 * Lit (sans jamais écrire) toutes les sauvegardes du dossier indiqué par la variable
 * d'environnement D2R_SAVES_DIR. Ignoré si la variable n'est pas définie.
 */
class RealSavesTest {

    @Test
    void parsesAllRealSaves() throws IOException {
        String dir = System.getenv("D2R_SAVES_DIR");
        Assumptions.assumeTrue(dir != null && Files.isDirectory(Path.of(dir)), "D2R_SAVES_DIR non défini");
        GameData data = new GameData();
        D2sParser d2s = new D2sParser(data);
        D2iParser d2i = new D2iParser(data);
        List<String> failures = new ArrayList<>();
        int chars = 0;
        int items = 0;
        try (Stream<Path> files = Files.walk(Path.of(dir), 2)) {
            for (Path p : files.filter(Files::isRegularFile).toList()) {
                if (p.toString().contains("/.git/")) {
                    continue;
                }
                String name = p.getFileName().toString();
                try {
                    if (name.endsWith(".d2s")) {
                        ParsedCharacter c = d2s.parse(Files.readAllBytes(p));
                        chars++;
                        items += c.items.size() + c.mercItems.size() + c.corpseItems.size();
                        if (c.itemError != null) {
                            failures.add(name + " : " + c.itemError);
                        }
                    } else if (name.endsWith(".d2i")) {
                        for (D2iParser.StashTab tab : d2i.parse(Files.readAllBytes(p))) {
                            items += tab.items().size();
                            if (tab.error() != null) {
                                failures.add(name + " onglet " + tab.index() + " : " + tab.error());
                            }
                        }
                    }
                } catch (RuntimeException e) {
                    failures.add(name + " : " + e);
                }
            }
        }
        System.out.println("Personnages : " + chars + ", objets : " + items);
        failures.forEach(f -> System.out.println("ECHEC " + f));
        assertTrue(failures.isEmpty(), failures.size() + " fichier(s) en échec");
    }
}
