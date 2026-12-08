package d2r.savemanager.golden;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.stream.IntStream;

import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.GameData.StatDef;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.parser.ParsedItem.Stat;

/**
 * Contenu du golden {@code describe/stats/<langue>.json} : sortie de {@link ItemDescriber#describeStats} pour chaque
 * statistique 0 à 519 seule ({@code stats}), puis pour des combinaisons que la description regroupe
 * ({@code combinations}).
 */
final class StatsGolden {

    /** dernier identifiant vidé (les identifiants au-delà de la table du jeu donnent une liste vide) */
    private static final int LAST_ID = 519;
    private static final int LEVEL = 50;
    private static final List<Integer> VALUES = List.of(1, 7, 100, -5);
    private static final List<Integer> LEVELS = List.of(1, 50, 99);
    /** valeur des couches à paramètre */
    private static final int LAYER_VALUE = 7;
    /** compétences : sans classe (Attack), de classe (Teleport, sorcière), de la classe 7 (Eldritch Blast), inconnue */
    private static final List<Integer> SKILLS = List.of(0, 54, 384, 500);
    private static final int CLASSES = 8;
    /** charges d'une compétence à charges (fonction 24) : 15 sur 20 */
    private static final int CHARGES = (20 << 8) | 15;

    private StatsGolden() {
    }

    static Map<String, Object> build(ItemDescriber describer, GameData data, Language lang) {
        List<Object> stats = new ArrayList<>();
        for (int id = 0; id <= LAST_ID; id++) {
            stats.add(Map.of("id", id, "cases", statCases(describer, data.statOrNull(id), id, lang)));
        }
        List<Object> combinations = new ArrayList<>();
        for (List<Stat> combination : combinations(data)) {
            List<Object> raw = combination.stream()
                    .map(s -> (Object) Map.of("id", s.id(), "layer", s.layer(), "value", s.value())).toList();
            combinations.add(Map.of("stats", raw, "characterLevel", LEVEL,
                    "lines", describer.describeStats(combination, lang, LEVEL)));
        }
        return Map.of("stats", stats, "combinations", combinations);
    }

    private static List<Object> statCases(ItemDescriber describer, StatDef def, int id, Language lang) {
        List<Object> cases = new ArrayList<>();
        List<Integer> levels = def != null && def.name().contains("perlevel") ? LEVELS : List.of(LEVEL);
        for (int level : levels) {
            for (int value : VALUES) {
                cases.add(statCase(describer, id, 0, value, level, lang));
            }
        }
        for (int[] layer : def == null ? List.<int[]>of() : layers(def.descFunc())) {
            // la couche 0 est déjà vidée avec chaque valeur de VALUES
            if (layer[0] != 0) {
                cases.add(statCase(describer, id, layer[0], layer[1], LEVEL, lang));
            }
        }
        return cases;
    }

    private static Map<String, Object> statCase(ItemDescriber describer, int id, int layer, int value, int level,
                                                Language lang) {
        return Map.of("layer", layer, "value", value, "characterLevel", level,
                "lines", describer.describeStats(List.of(new Stat(id, layer, value)), lang, level));
    }

    /** couches représentatives (couche, valeur) d'une statistique à paramètre, selon sa fonction de description */
    private static List<int[]> layers(int descFunc) {
        List<int[]> layers = new ArrayList<>();
        switch (descFunc) {
            // classe (la fonction 13 lève une exception sur une classe inconnue : seules les 8 classes sont vidées)
            case 13 -> IntStream.range(0, CLASSES).forEach(c -> layers.add(new int[] {c, LAYER_VALUE}));
            // classe et onglet : onglets 0 à 2, un onglet hors table, et une classe inconnue
            case 14 -> {
                for (int c = 0; c <= CLASSES; c++) {
                    for (int tab = 0; tab <= 3; tab++) {
                        layers.add(new int[] {(c << 3) | tab, LAYER_VALUE});
                    }
                }
            }
            // compétence et niveau
            case 15, 24 -> {
                int value = descFunc == 24 ? CHARGES : LAYER_VALUE;
                for (int skill : SKILLS) {
                    layers.add(new int[] {(skill << 6) | 5, value});
                }
                layers.add(new int[] {(54 << 6) | 1, value});
                layers.add(new int[] {(54 << 6) | 63, value});
            }
            // compétence
            case 16, 27, 28 -> SKILLS.forEach(s -> layers.add(new int[] {s, LAYER_VALUE}));
            // monstre
            case 22, 23 -> List.of(1, 5).forEach(m -> layers.add(new int[] {m, LAYER_VALUE}));
            default -> {
                // pas de paramètre
            }
        }
        return layers;
    }

    private static List<List<Stat>> combinations(GameData data) {
        List<List<Stat>> all = new ArrayList<>();
        // dégâts améliorés
        all.add(stats(17, 50, 18, 50));
        all.add(stats(17, 50, 18, 60));
        // dégâts min / max, à une et deux mains
        all.add(stats(21, 5, 22, 5));
        all.add(stats(21, 3, 22, 10));
        all.add(stats(23, 5, 24, 5));
        all.add(stats(23, 3, 24, 10));
        all.add(stats(21, 3, 23, 7));
        // dégâts élémentaires
        for (int min = 48; min <= 54; min += 2) {
            all.add(stats(min, 10, min + 1, 10));
            all.add(stats(min, 10, min + 1, 25));
        }
        // poison : valeurs égales, plage, arrondi au demi (1 × 128 / 256 = 0,5 ; 3 × 128 / 256 = 1,5)
        all.add(stats(57, 512, 58, 512, 59, 75));
        all.add(stats(57, 256, 58, 512, 59, 100));
        all.add(stats(57, 1, 58, 3, 59, 128));
        // groupes : complet, incomplet (sans son dernier membre), complet négatif
        for (int group : List.of(1, 2)) {
            List<Integer> members = data.descGroup(group);
            all.add(members.stream().map(m -> new Stat(m, 0, 10)).toList());
            all.add(members.subList(0, members.size() - 1).stream().map(m -> new Stat(m, 0, 10)).toList());
        }
        all.add(data.descGroup(2).stream().map(m -> new Stat(m, 0, -10)).toList());
        // deux statistiques identiques fusionnées
        all.add(stats(0, 5, 0, 7));
        return all;
    }

    /** statistiques de couche 0, données par paires (identifiant, valeur) */
    private static List<Stat> stats(int... idValues) {
        List<Stat> stats = new ArrayList<>();
        for (int i = 0; i < idValues.length; i += 2) {
            stats.add(new Stat(idValues[i], 0, idValues[i + 1]));
        }
        return stats;
    }
}
