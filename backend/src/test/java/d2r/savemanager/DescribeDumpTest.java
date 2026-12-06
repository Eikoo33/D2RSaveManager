package d2r.savemanager;

import java.nio.file.Files;
import java.nio.file.Path;

import org.junit.jupiter.api.Assumptions;
import org.junit.jupiter.api.Test;

import d2r.savemanager.describe.DescribedItem;
import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.parser.D2sParser;
import d2r.savemanager.parser.ParsedCharacter;
import d2r.savemanager.parser.ParsedItem;

/**
 * Affiche les objets décrits de quelques personnages (diagnostic manuel).
 * Activé seulement si D2R_DUMP contient une liste de fichiers .d2s séparés par des virgules.
 */
class DescribeDumpTest {

    @Test
    void dump() throws Exception {
        String dir = System.getenv("D2R_SAVES_DIR");
        String list = System.getenv("D2R_DUMP");
        Assumptions.assumeTrue(dir != null && list != null);
        GameData data = new GameData();
        D2sParser parser = new D2sParser(data);
        ItemDescriber describer = new ItemDescriber(data);
        Language lang = Language.parse(System.getenv().getOrDefault("D2R_LANG", "fr"));
        boolean onlyRunewords = "RW".equals(list);
        java.util.List<Path> files = onlyRunewords
                ? Files.walk(Path.of(dir), 2).filter(p -> p.toString().endsWith(".d2s")).toList()
                : java.util.Arrays.stream(list.split(",")).map(f -> Path.of(dir, f)).toList();
        for (Path file : files) {
            ParsedCharacter c = parser.parse(Files.readAllBytes(file));
            System.out.println("=== " + c.name + " classe " + c.classId + " niv " + c.level + " v" + c.version);
            java.util.List<ParsedItem> all = new java.util.ArrayList<>(c.items);
            all.addAll(c.mercItems);
            for (ParsedItem item : all) {
                if (!onlyRunewords || item.has(ParsedItem.RUNEWORD)) {
                    print(describer.describe(item, lang, c.level), item, "  ");
                }
            }
        }
    }

    private static void print(DescribedItem d, ParsedItem raw, String indent) {
        System.out.println(indent + "* " + d.name() + " [" + d.baseName() + ", " + d.qualityLabel() + ", "
                + d.categoryLabel() + "] q=" + raw.quality + " fi=" + raw.fileIndex + " mp=" + raw.magicPrefix
                + " ms=" + raw.magicSuffix + " rw=" + raw.runewordId + " r=" + raw.rareName1 + "/" + raw.rareName2);
        for (String p : d.properties()) {
            System.out.println(indent + "    " + p);
        }
        for (String p : d.setBonuses()) {
            System.out.println(indent + "    (set) " + p);
        }
        for (int i = 0; i < d.socketed().size(); i++) {
            print(d.socketed().get(i), raw.socketed.get(i), indent + "    ");
        }
    }
}
