package d2r.savemanager.golden;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.stream.Collectors;
import java.util.stream.Stream;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.EnumSource;
import org.junit.jupiter.params.provider.MethodSource;

import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.D2sParser;
import d2r.savemanager.parser.ParsedCharacter;
import d2r.savemanager.parser.ParsedItem;

/**
 * Fichiers golden : sortie figée du Java sur les sauvegardes de référence ({@code src/test/resources/saves/}), à
 * laquelle le futur backend Rust sera comparé au caractère près (voir {@code golden/README.md} à la racine du dépôt).
 * <p>
 * Par défaut, compare la sortie actuelle aux fichiers de {@code ../golden/parse} et {@code ../golden/describe} ;
 * avec {@code -Dgolden.update=true}, les réécrit (voir {@link Golden}).
 */
class GoldenFilesTest {

    private static final Path SAVES = Path.of("src/test/resources/saves");
    private static final Path GOLDEN = Golden.ROOT;
    /** niveau passé à la description des objets d'un coffre partagé, comme dans SaveLibrary.scanStash */
    private static final int STASH_LEVEL = 99;

    private static final GameData DATA = new GameData();
    private static final D2sParser D2S = new D2sParser(DATA);
    private static final D2iParser D2I = new D2iParser(DATA);
    private static final ItemDescriber DESCRIBER = new ItemDescriber(DATA);

    @AfterEach
    void resetLanguage() {
        Language.setCurrent(Language.EN);
    }

    static Stream<String> saves() throws IOException {
        try (Stream<Path> files = Files.list(SAVES)) {
            return files.map(p -> p.getFileName().toString()).sorted().toList().stream();
        }
    }

    @ParameterizedTest(name = "parse/{0}.json")
    @MethodSource("saves")
    void rawParse(String save) throws IOException {
        Object parsed = isStash(save) ? Map.of("tabs", D2I.parse(read(save))) : D2S.parse(read(save));
        Golden.check(GOLDEN.resolve("parse").resolve(save + ".json"), GoldenJson.write(GoldenJson.tree(parsed)));
    }

    @ParameterizedTest(name = "describe/en/{0}.json")
    @MethodSource("saves")
    void describeEnglish(String save) throws IOException {
        Golden.check(GOLDEN.resolve("describe/en").resolve(save + ".json"), describe(save, Language.EN));
    }

    @ParameterizedTest(name = "describe/fr/{0}.json")
    @MethodSource("saves")
    void describeFrench(String save) throws IOException {
        Golden.check(GOLDEN.resolve("describe/fr").resolve(save + ".json"), describe(save, Language.FR));
    }

    @ParameterizedTest(name = "describe/stats/{0}.json")
    @EnumSource(Language.class)
    void describeStats(Language itemLang) throws IOException {
        Golden.check(statsGolden(itemLang), GoldenJson.write(GoldenJson.tree(StatsGolden.build(DESCRIBER, DATA, itemLang))));
    }

    /** aucun fichier golden sans sauvegarde de référence (en mode mise à jour, les fichiers en trop sont supprimés) */
    @Test
    void noStaleGoldenFile() throws IOException {
        for (String dir : List.of("parse", "describe/en", "describe/fr")) {
            Path folder = GOLDEN.resolve(dir);
            Golden.noStaleFile(folder, saves().map(s -> folder.resolve(s + ".json")).collect(Collectors.toSet()));
        }
        Golden.noStaleFile(GOLDEN.resolve("describe/stats"),
                Stream.of(Language.values()).map(GoldenFilesTest::statsGolden).collect(Collectors.toSet()));
    }

    private static Path statsGolden(Language itemLang) {
        return GOLDEN.resolve("describe/stats").resolve(itemLang.name().toLowerCase() + ".json");
    }

    /** description de chaque objet, avec les mêmes appels que SaveLibrary (niveau du personnage, 99 pour un coffre) */
    private static String describe(String save, Language itemLang) throws IOException {
        Map<String, Object> doc = new TreeMap<>();
        if (isStash(save)) {
            List<Object> tabs = new ArrayList<>();
            for (D2iParser.StashTab tab : D2I.parse(read(save))) {
                Map<String, Object> t = new TreeMap<>();
                t.put("index", tab.index());
                t.put("type", tab.type());
                t.put("items", describeAll(tab.items(), itemLang, STASH_LEVEL));
                tabs.add(t);
            }
            doc.put("characterLevel", STASH_LEVEL);
            doc.put("tabs", tabs);
        } else {
            ParsedCharacter c = D2S.parse(read(save));
            int level = Math.max(1, c.level);
            doc.put("characterLevel", level);
            doc.put("items", describeAll(c.items, itemLang, level));
            doc.put("mercItems", describeAll(c.mercItems, itemLang, level));
            doc.put("corpseItems", describeAll(c.corpseItems, itemLang, level));
            doc.put("golemItems", describeAll(c.golemItems, itemLang, level));
        }
        return GoldenJson.write(GoldenJson.tree(doc));
    }

    private static List<Object> describeAll(List<ParsedItem> items, Language itemLang, int level) {
        return items.stream().map(i -> GoldenJson.tree(DESCRIBER.describe(i, itemLang, level))).toList();
    }

    private static boolean isStash(String save) {
        return save.endsWith(".d2i");
    }

    private static byte[] read(String save) throws IOException {
        return Files.readAllBytes(SAVES.resolve(save));
    }
}
