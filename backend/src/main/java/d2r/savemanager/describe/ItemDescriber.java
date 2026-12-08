package d2r.savemanager.describe;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.GameData.ClassDef;
import d2r.savemanager.gamedata.GameData.ItemBase;
import d2r.savemanager.gamedata.GameData.SetItemDef;
import d2r.savemanager.gamedata.GameData.SkillDef;
import d2r.savemanager.gamedata.GameData.StatDef;
import d2r.savemanager.gamedata.GameData.UniqueDef;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.gamedata.StringTable;
import d2r.savemanager.parser.ParsedItem;
import d2r.savemanager.parser.ParsedItem.Stat;

/**
 * Construit le nom et les lignes de propriétés d'un objet, dans la langue choisie.
 */
public final class ItemDescriber {

    private static final String[][] QUALITIES = {
            {"unknown", "Inconnu", "Unknown"},
            {"inferior", "Inférieur", "Low quality"},
            {"normal", "Normal", "Normal"},
            {"superior", "Supérieur", "Superior"},
            {"magic", "Magique", "Magic"},
            {"set", "Ensemble", "Set"},
            {"rare", "Rare", "Rare"},
            {"unique", "Unique", "Unique"},
            {"crafted", "Artisanal", "Crafted"},
            {"tempered", "Trempé", "Tempered"},
    };

    /**
     * Noms des monstres par indice de monstats.txt (table non embarquée), en / fr, limités à ceux que portent
     * les objets du jeu : le paramètre de la stat 155 {@code item_reanimate} (Tomb Reaver, Faith). Les stats
     * 179 et 180 (contre un type de monstre) ne sont portées par aucun objet. Source : captures du jeu D2R,
     * 2026-12-08.
     */
    private static final Map<Integer, Map<Language, String>> MONSTERS = Map.of(
            1, Map.of(Language.EN, "Returned", Language.FR, "Ranimé"));

    private final GameData data;
    private final StringTable strings;

    public ItemDescriber(GameData data) {
        this.data = data;
        this.strings = data.strings();
    }

    /** Qualité (clé, libellé français, libellé anglais) ; une qualité hors des valeurs du jeu est inconnue. */
    private static String[] quality(int quality) {
        return QUALITIES[quality < QUALITIES.length ? quality : 0];
    }

    private static String qualityLabel(int quality, boolean runeword, Language lang) {
        if (runeword) {
            return lang == Language.FR ? "Mot runique" : "Runeword";
        }
        return quality(quality)[lang == Language.FR ? 1 : 2];
    }

    /** Libellé d'une catégorie ; celle d'un objet du jeu est toujours l'une de {@link GameData#CATEGORIES}. */
    private static String categoryLabel(String category, Language lang) {
        return GameData.CATEGORIES.get(category)[lang == Language.FR ? 0 : 1];
    }

    /**
     * @param characterLevel niveau du porteur (pour les propriétés « selon le niveau »)
     */
    public DescribedItem describe(ParsedItem item, Language lang, int characterLevel) {
        // l'analyse refuse un code inconnu, et les tables des anciennes versions n'ont aucun code absent des actuelles
        ItemBase base = data.item(item.code);
        String baseRaw = strings.get(base.nameKey(), lang);
        String baseName = TextFormat.plain(baseRaw);
        String category = base.category();
        boolean runeword = item.has(ParsedItem.RUNEWORD);

        String name = buildName(item, base, baseRaw, lang);
        if (item.earName != null) {
            name = item.earName + " — " + baseName + " (" + item.earLevel + ")";
        }

        List<String> props = new ArrayList<>();
        List<Stat> stats = new ArrayList<>(item.stats);
        stats.addAll(item.runewordStats);
        props.addAll(describeStats(stats, lang, characterLevel));

        List<String> setBonuses = new ArrayList<>();
        for (List<Stat> bonus : item.setBonusStats) {
            setBonuses.addAll(describeStats(bonus, lang, characterLevel));
        }

        List<DescribedItem> socketed = new ArrayList<>();
        // dans l'ordre des sockets (la colonne d'un objet serti est l'indice de son socket)
        List<ParsedItem> children = new ArrayList<>(item.socketed);
        children.sort(java.util.Comparator.comparingInt(c -> c.x));
        for (ParsedItem child : children) {
            socketed.add(describe(child, lang, characterLevel));
        }

        Integer levelReq = null;
        if (base.levelReq() > 0) {
            levelReq = base.levelReq();
        }
        if (item.quality == ParsedItem.Q_UNIQUE && data.unique(item.fileIndex) != null) {
            levelReq = max(levelReq, data.unique(item.fileIndex).levelReq());
        } else if (item.quality == ParsedItem.Q_SET && data.setItem(item.fileIndex) != null) {
            levelReq = max(levelReq, data.setItem(item.fileIndex).levelReq());
        }

        Integer quantity = item.quantity;
        if (item.stackSize != null && item.stackSize > 0) {
            quantity = item.stackSize;
        }

        SetItemDef setDef = item.quality == ParsedItem.Q_SET ? data.setItem(item.fileIndex) : null;
        return new DescribedItem(name, baseName, item.code, category, categoryLabel(category, lang),
                quality(item.quality)[0], qualityLabel(item.quality, runeword, lang),
                base.tier(), runeword, item.has(ParsedItem.ETHEREAL),
                item.has(ParsedItem.IDENTIFIED), item.level, levelReq,
                item.defense, item.durability, item.maxDurability, quantity, item.totalSockets,
                props, setBonuses, socketed, setDef == null ? null : setDef.setKey(),
                setDef == null ? null : setDef.id(),
                item.quality == ParsedItem.Q_UNIQUE && data.unique(item.fileIndex) != null ? item.fileIndex : null,
                base.invWidth(), base.invHeight(),
                item.graphic >= 0 ? item.graphic : null);
    }

    /** Objet d'un set : identifiant (setitems.txt), nom, type de base, code et catégorie (pour son icône). */
    public record SetMemberDef(int id, String name, String baseName, String code, String category,
                               String categoryLabel) {
    }

    /** Nom affiché d'un set. */
    public String setName(String setKey, Language lang) {
        return TextFormat.plain(strings.get(data.setNameKey(setKey), lang));
    }

    /** Objets qui composent un set, dans l'ordre du jeu. */
    public List<SetMemberDef> setMembers(String setKey, Language lang) {
        List<SetMemberDef> out = new ArrayList<>();
        for (SetItemDef s : data.setMembers(setKey)) {
            ItemBase base = data.item(s.code());
            out.add(new SetMemberDef(s.id(), TextFormat.plain(strings.get(s.nameKey(), lang)),
                    TextFormat.plain(strings.get(base.nameKey(), lang)), s.code(), base.category(),
                    categoryLabel(base.category(), lang)));
        }
        return out;
    }

    private static Integer max(Integer a, int b) {
        if (b <= 0) {
            return a;
        }
        return a == null ? b : Math.max(a, b);
    }

    // ------------------------------------------------------------------ noms

    private String buildName(ParsedItem item, ItemBase base, String baseRaw, Language lang) {
        if (item.has(ParsedItem.RUNEWORD)) {
            GameData.RunewordDef rw = data.runeword(item.runewordId);
            if (rw != null) {
                return TextFormat.plain(strings.get(rw.nameKey(), lang));
            }
            return TextFormat.plain(baseRaw);
        }
        switch (item.quality) {
            case ParsedItem.Q_UNIQUE -> {
                UniqueDef u = data.unique(item.fileIndex);
                if (u != null) {
                    return TextFormat.plain(strings.get(u.nameKey(), lang));
                }
            }
            case ParsedItem.Q_SET -> {
                SetItemDef s = data.setItem(item.fileIndex);
                if (s != null) {
                    return TextFormat.plain(strings.get(s.nameKey(), lang));
                }
            }
            case ParsedItem.Q_MAGIC -> {
                return magicName(item, baseRaw, lang);
            }
            case ParsedItem.Q_RARE, ParsedItem.Q_CRAFT, ParsedItem.Q_TEMPERED -> {
                String a = rareAffix(item.rareName1, lang);
                String b = rareAffix(item.rareName2, lang);
                if (a != null || b != null) {
                    return TextFormat.formatName(strings.get("RareFormat", lang), nz(a), nz(b));
                }
            }
            case ParsedItem.Q_INFERIOR -> {
                String low = data.lowQualityKey(item.fileIndex);
                if (low != null) {
                    return TextFormat.formatName(strings.get("LowqualityFormat", lang),
                            strings.get(low, lang), baseRaw);
                }
            }
            case ParsedItem.Q_SUPERIOR -> {
                return TextFormat.formatName(strings.get("HiqualityFormat", lang),
                        strings.get("Hiquality", lang), baseRaw);
            }
            default -> {
                // charme de qualité normale : son affixe le nomme (sans affixe, magicName rend le nom de base)
                if (base.charm()) {
                    return magicName(item, baseRaw, lang);
                }
            }
        }
        return TextFormat.plain(baseRaw);
    }

    private String magicName(ParsedItem item, String baseRaw, Language lang) {
        String pre = data.magicPrefixKey(item.magicPrefix);
        String suf = data.magicSuffixKey(item.magicSuffix);
        String preText = pre == null || pre.isEmpty() ? null : strings.get(pre, lang);
        String sufText = suf == null || suf.isEmpty() ? null : strings.get(suf, lang);
        if (preText != null && sufText != null) {
            return TextFormat.formatName(strings.get("MagicFormat", lang), preText, baseRaw, sufText);
        }
        if (preText != null) {
            return TextFormat.formatName(strings.get("ItemNameMagicFormatPrefixOnly", lang), preText, baseRaw);
        }
        if (sufText != null) {
            return TextFormat.formatName(strings.get("ItemNameMagicFormatSuffixOnly", lang), baseRaw, sufText);
        }
        return TextFormat.plain(baseRaw);
    }

    private String rareAffix(int id, Language lang) {
        // aucun affixe rare des tables n'a de nom vide
        String key = data.rareAffixKey(id);
        return key == null ? null : strings.get(key, lang);
    }

    private static String nz(String s) {
        return s == null ? "" : s;
    }

    // ------------------------------------------------------------------ propriétés

    private record Line(String text, int priority) {
    }

    private record StatKey(int id, int layer) {
    }

    public List<String> describeStats(List<Stat> rawStats, Language lang, int characterLevel) {
        // fusion des statistiques identiques (objet + mot runique)
        Map<StatKey, Integer> merged = new LinkedHashMap<>();
        for (Stat s : rawStats) {
            merged.merge(new StatKey(s.id(), s.layer()), s.value(), Integer::sum);
        }
        Map<Integer, Integer> simple = new LinkedHashMap<>();
        merged.forEach((k, v) -> {
            if (k.layer() == 0) {
                simple.putIfAbsent(k.id(), v);
            }
        });

        Set<Integer> consumed = new HashSet<>();
        List<Line> lines = new ArrayList<>();

        // dégâts améliorés
        if (simple.containsKey(17) && simple.containsKey(18) && simple.get(17).equals(simple.get(18))) {
            lines.add(new Line(fmt("strModEnhancedDamage", lang, simple.get(17)), prio(17)));
            consumed.add(17);
            consumed.add(18);
        }
        // dégâts min / max
        boolean primary = simple.containsKey(21) || simple.containsKey(22);
        if (primary) {
            consumed.add(23);
            consumed.add(24);
            consumed.add(159);
            consumed.add(160);
            pair(lines, consumed, simple, 21, 22, "strModMinDamage", "strModMinDamageRange", lang);
        } else if (simple.containsKey(23) || simple.containsKey(24)) {
            consumed.add(159);
            consumed.add(160);
            pair(lines, consumed, simple, 23, 24, "strModMinDamage", "strModMinDamageRange", lang);
        }
        pair(lines, consumed, simple, 48, 49, "strModFireDamage", "strModFireDamageRange", lang);
        pair(lines, consumed, simple, 50, 51, "strModLightningDamage", "strModLightningDamageRange", lang);
        pair(lines, consumed, simple, 52, 53, "strModMagicDamage", "strModMagicDamageRange", lang);
        pair(lines, consumed, simple, 54, 55, "strModColdDamage", "strModColdDamageRange", lang);
        consumed.add(56);
        if (simple.containsKey(57) && simple.containsKey(58)) {
            int len = simple.getOrDefault(59, 0);
            int min = Math.round(simple.get(57) * len / 256f);
            int max = Math.round(simple.get(58) * len / 256f);
            int seconds = len / 25;
            String text = min == max
                    ? fmt("strModPoisonDamage", lang, min, seconds)
                    : fmt("strModPoisonDamageRange", lang, min, max, seconds);
            lines.add(new Line(text, prio(57)));
            consumed.add(57);
            consumed.add(58);
        }
        consumed.add(59);

        // groupes (toutes les résistances, toutes les caractéristiques…)
        Set<Integer> groupsDone = new HashSet<>();
        for (Integer id : simple.keySet()) {
            StatDef def = data.statOrNull(id);
            if (def == null || def.dgrp() <= 0 || !groupsDone.add(def.dgrp())) {
                continue;
            }
            List<Integer> members = data.descGroup(def.dgrp());
            Integer value = simple.get(id);
            // un groupe contient au moins la statistique qui le désigne ; aucun membre n'est une statistique
            // de dégâts déjà regroupée plus haut, et tous ont un texte (fonction 19)
            if (members.stream().allMatch(m -> value.equals(simple.get(m)))) {
                String key = value < 0 ? def.dgrpStrNeg() : def.dgrpStrPos();
                lines.add(new Line(describe(def.dgrpFunc(), key, def.dgrpStr2(), 0, value, lang),
                        def.descPriority()));
                consumed.addAll(members);
            }
        }

        // autres statistiques
        for (Map.Entry<StatKey, Integer> e : merged.entrySet()) {
            // les statistiques regroupées n'ont pas de paramètre : leur couche est toujours 0
            int id = e.getKey().id();
            if (consumed.contains(id)) {
                continue;
            }
            StatDef def = data.statOrNull(id);
            if (def == null || def.descFunc() == 0) {
                continue;
            }
            int value = e.getValue();
            // toute statistique décrite « par niveau » a un paramètre d'opération
            if (def.name().contains("perlevel")) {
                value = (int) Math.floor((double) value * characterLevel / (1 << def.opParam()));
            }
            // toute statistique décrite a un texte négatif
            String key = value < 0 ? def.descStrNeg() : def.descStrPos();
            String text = describe(def.descFunc(), key, def.descStr2(), e.getKey().layer(), value, lang);
            if (text != null) {
                lines.add(new Line(text, def.descPriority()));
            }
        }

        lines.sort(Comparator.comparingInt(Line::priority).reversed());
        List<String> result = new ArrayList<>(lines.size());
        for (Line l : lines) {
            result.add(l.text());
        }
        return result;
    }

    private void pair(List<Line> lines, Set<Integer> consumed, Map<Integer, Integer> simple,
                      int minId, int maxId, String singleKey, String rangeKey, Language lang) {
        if (!simple.containsKey(minId) || !simple.containsKey(maxId)) {
            return;
        }
        int min = simple.get(minId);
        int max = simple.get(maxId);
        String text = min == max ? fmt(singleKey, lang, min) : fmt(rangeKey, lang, min, max);
        lines.add(new Line(text, prio(minId)));
        consumed.add(minId);
        consumed.add(maxId);
    }

    private int prio(int statId) {
        return data.stat(statId).descPriority();
    }

    private String fmt(String key, Language lang, Object... args) {
        return TextFormat.format(strings.get(key, lang), args);
    }

    private String withStr2(String text, String str2, Language lang) {
        if (str2.isEmpty()) {
            return text;
        }
        return text + " " + TextFormat.plain(strings.get(str2, lang));
    }

    private String skillName(int skillId, Language lang) {
        SkillDef skill = data.skill(skillId);
        if (skill == null) {
            return "#" + skillId;
        }
        String name = strings.find(skill.nameKey(), lang);
        return TextFormat.plain(name == null ? skill.nameKey() : name);
    }

    private static String monsterName(int index, Language lang) {
        Map<Language, String> names = MONSTERS.get(index);
        return names == null ? "#" + index : names.get(lang);
    }

    private String describe(int func, String strKey, String str2, int layer, int value, Language lang) {
        String text = strings.get(strKey, lang);
        switch (func) {
            case 5, 10 -> {
                return TextFormat.format(text, value * 100 / 128);
            }
            case 11 -> {
                if (value <= 0) {
                    return fmt("ModStre9t", lang, 1);
                }
                int seconds = 2500 / value;
                return seconds > 30 ? fmt("ModStre9u", lang, 1, (seconds + 12) / 25) : fmt("ModStre9t", lang, 1);
            }
            case 13 -> {
                // le paramètre (3 bits) désigne toujours l'une des 8 classes
                return value == 0 ? null : fmt(data.classDef(layer).allSkills(), lang, value);
            }
            case 14 -> {
                ClassDef cls = data.classDef(layer >> 3);
                int tab = layer & 7;
                if (cls == null || tab > 2) {
                    return null;
                }
                return fmt(cls.skillTabs()[tab], lang, value) + " " + TextFormat.plain(strings.get(cls.classOnly(), lang));
            }
            case 15 -> {
                int skill = layer >> 6;
                int level = layer & 63;
                return TextFormat.format(text, value, level, skillName(skill, lang));
            }
            case 16, 28 -> {
                return TextFormat.format(text, value, skillName(layer, lang));
            }
            case 17, 18 -> {
                int high = ((value >> 12) & 0x3FF) - 256;
                return TextFormat.format(text, high);
            }
            case 22, 23 -> {
                return TextFormat.format(text, value, monsterName(layer, lang));
            }
            case 24 -> {
                int skill = layer >> 6;
                int level = layer & 63;
                return TextFormat.format(text, level, skillName(skill, lang), value & 0xFF, value >> 8);
            }
            case 27 -> {
                SkillDef skill = data.skill(layer);
                ClassDef cls = skill == null ? null : data.classDef(skill.classId());
                String only = cls == null ? "" : TextFormat.plain(strings.get(cls.classOnly(), lang));
                return TextFormat.format(text, value, skillName(layer, lang), only);
            }
            case 29 -> {
                return withStr2(TextFormat.format(text, Math.abs(value)), str2, lang);
            }
            case 12 -> {
                // textes sans valeur à insérer (« Freezes target ») : la valeur suit quand elle dépasse 1
                return value > 1 ? text + " +" + value : text;
            }
            default -> {
                // fonction 19, la seule autre des tables : un texte sans % est rendu tel quel par format
                return withStr2(TextFormat.format(text, value), str2, lang);
            }
        }
    }
}
