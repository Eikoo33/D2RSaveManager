package d2r.savemanager.gamedata;

import java.util.ArrayList;
import java.util.ArrayDeque;
import java.util.Deque;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

/**
 * Données du jeu (tables Reign of the Warlock, version de sauvegarde 105) nécessaires
 * au décodage des objets et à leur description.
 */
public final class GameData {

    private static final String EXCEL = "/gamedata/excel/";
    private static final String STRINGS = "/gamedata/strings/";

    /** Catégories d'objets, dans l'ordre de priorité de détection. */
    public static final Map<String, String[]> CATEGORIES = new LinkedHashMap<>();

    static {
        CATEGORIES.put("rune", new String[] {"Runes", "Runes"});
        CATEGORIES.put("gem", new String[] {"Gemmes", "Gems"});
        CATEGORIES.put("jewl", new String[] {"Joyaux", "Jewels"});
        CATEGORIES.put("char", new String[] {"Charmes", "Charms"});
        CATEGORIES.put("ring", new String[] {"Anneaux", "Rings"});
        CATEGORIES.put("amul", new String[] {"Amulettes", "Amulets"});
        CATEGORIES.put("helm", new String[] {"Casques", "Helms"});
        CATEGORIES.put("tors", new String[] {"Armures", "Body armor"});
        CATEGORIES.put("shld", new String[] {"Boucliers", "Shields"});
        CATEGORIES.put("glov", new String[] {"Gants", "Gloves"});
        CATEGORIES.put("boot", new String[] {"Bottes", "Boots"});
        CATEGORIES.put("belt", new String[] {"Ceintures", "Belts"});
        CATEGORIES.put("weap", new String[] {"Armes", "Weapons"});
        CATEGORIES.put("poti", new String[] {"Potions", "Potions"});
        CATEGORIES.put("misc", new String[] {"Divers", "Misc"});
    }

    public record StatDef(
            int id, String name,
            boolean csvSigned, int csvBits, int csvParam,
            int saveBits, int saveAdd, int saveParamBits, int valShift,
            int descPriority, int descFunc, int descVal, String descStrPos, String descStrNeg, String descStr2,
            int dgrp, int dgrpFunc, int dgrpVal, String dgrpStrPos, String dgrpStrNeg, String dgrpStr2,
            int op, int opParam) {
    }

    public record ItemBase(
            String code, String nameKey, String typeCode, String type2Code, String category,
            String tier, int levelReq,
            boolean armor, boolean weapon, boolean gold, boolean stackable, boolean charm,
            boolean bodyPart, boolean playerBodyPart, boolean scrollOrBook, boolean quest,
            boolean questDiffCheck, int invWidth, int invHeight) {
    }

    public record UniqueDef(int id, String nameKey, String code, int levelReq) {
    }

    public record SetItemDef(int id, String nameKey, String setKey, String code, int levelReq) {
    }

    public record RunewordDef(String nameKey, String englishName) {
    }

    public record SkillDef(int id, String nameKey, int classId) {
    }

    public record ClassDef(String allSkills, String[] skillTabs, String classOnly) {
    }

    private final CodecTables codec105 = new CodecTables(EXCEL);
    private final Lazy codec97 = new Lazy("/gamedata/codec/97/");
    private final Lazy codec99 = new Lazy("/gamedata/codec/99/");
    private final Map<Integer, UniqueDef> uniques = new HashMap<>();
    private final Map<Integer, SetItemDef> setItems = new HashMap<>();
    private final Map<String, String> setNames = new HashMap<>();
    private final Map<Integer, RunewordDef> runewordsByStringId = new HashMap<>();
    private final List<RunewordDef> runewords = new ArrayList<>();
    private final List<String> magicPrefixes = new ArrayList<>();
    private final List<String> magicSuffixes = new ArrayList<>();
    private final List<String> rareAffixes = new ArrayList<>();
    private final List<String> lowQuality = new ArrayList<>();
    private final Map<Integer, SkillDef> skills = new HashMap<>();
    private final List<ClassDef> classes = new ArrayList<>();
    private final StringTable strings;

    public GameData() {
        strings = StringTable.load(
                STRINGS + "item-names.json", STRINGS + "item-modifiers.json", STRINGS + "item-nameaffixes.json",
                STRINGS + "item-runes.json", STRINGS + "skills.json", STRINGS + "ui.json");
        loadUniquesAndSets();
        loadRunewords();
        loadAffixes();
        loadSkills();
        loadClasses();
    }

    private static final class Lazy {
        private final String dir;
        private volatile CodecTables value;

        Lazy(String dir) {
            this.dir = dir;
        }

        CodecTables get() {
            CodecTables v = value;
            if (v == null) {
                synchronized (this) {
                    if (value == null) {
                        value = new CodecTables(dir);
                    }
                    v = value;
                }
            }
            return v;
        }
    }

    public StringTable strings() {
        return strings;
    }

    // ------------------------------------------------------------------ tables de décodage

    /** Tables de décodage adaptées à la version du fichier. */
    public CodecTables codec(int saveVersion) {
        if (saveVersion <= 98) {
            return codec97.get();
        }
        if (saveVersion <= 103) {
            return codec99.get();
        }
        return codec105;
    }

    public StatDef stat(int id) {
        return codec105.stat(id);
    }

    public StatDef statOrNull(int id) {
        return codec105.statOrNull(id);
    }

    public List<Integer> descGroup(int group) {
        return codec105.descGroup(group);
    }

    public ItemBase item(String code) {
        return codec105.item(code);
    }

    public ItemBase itemOrNull(String code) {
        return codec105.itemOrNull(code);
    }

    // ------------------------------------------------------------------ uniques / sets / runewords

    private void loadUniquesAndSets() {
        TxtTable u = TxtTable.load(EXCEL + "uniqueitems.txt");
        for (int r = 0; r < u.size(); r++) {
            int id = u.getInt(r, "*ID", -1);
            if (id >= 0) {
                uniques.put(id, new UniqueDef(id, u.get(r, "index"), u.get(r, "code"), u.getInt(r, "lvl req")));
            }
        }
        TxtTable s = TxtTable.load(EXCEL + "setitems.txt");
        for (int r = 0; r < s.size(); r++) {
            int id = s.getInt(r, "*ID", -1);
            if (id >= 0) {
                setItems.put(id, new SetItemDef(id, s.get(r, "index"), s.get(r, "set"), s.get(r, "item"),
                        s.getInt(r, "lvl req")));
            }
        }
        TxtTable sets = TxtTable.load(EXCEL + "sets.txt");
        for (int r = 0; r < sets.size(); r++) {
            setNames.put(sets.get(r, "index"), sets.get(r, "name"));
        }
    }

    public UniqueDef unique(int id) {
        return uniques.get(id);
    }

    public SetItemDef setItem(int id) {
        return setItems.get(id);
    }

    /** objets d'un set (index de sets.txt), dans l'ordre de setitems.txt */
    public java.util.List<SetItemDef> setMembers(String setIndex) {
        return setItems.values().stream()
                .filter(s -> s.setKey().equals(setIndex))
                .sorted(java.util.Comparator.comparingInt(SetItemDef::id))
                .toList();
    }

    public String setNameKey(String setIndex) {
        String key = setNames.get(setIndex);
        return key == null || key.isEmpty() ? setIndex : key;
    }

    private void loadRunewords() {
        TxtTable t = TxtTable.load(EXCEL + "runes.txt");
        for (int r = 0; r < t.size(); r++) {
            String key = t.get(r, "Name");
            if (key.isEmpty()) {
                continue;
            }
            RunewordDef def = new RunewordDef(key, t.get(r, "*Rune Name"));
            runewords.add(def);
            StringTable.Entry entry = strings.entry(key);
            if (entry != null && entry.id() >= 0) {
                runewordsByStringId.put(entry.id(), def);
            }
        }
    }

    /**
     * Le runeword est enregistré par l'identifiant de chaîne de son nom (D2R).
     * Repli : index de ligne dans runes.txt.
     */
    public RunewordDef runeword(int savedId) {
        RunewordDef def = runewordsByStringId.get(savedId);
        if (def == null && savedId >= 0 && savedId < runewords.size()) {
            def = runewords.get(savedId);
        }
        return def;
    }

    // ------------------------------------------------------------------ affixes

    private void loadAffixes() {
        TxtTable mp = TxtTable.load(EXCEL + "magicprefix.txt");
        for (int r = 0; r < mp.size(); r++) {
            magicPrefixes.add(mp.get(r, "Name"));
        }
        TxtTable ms = TxtTable.load(EXCEL + "magicsuffix.txt");
        for (int r = 0; r < ms.size(); r++) {
            magicSuffixes.add(ms.get(r, "Name"));
        }
        TxtTable rs = TxtTable.load(EXCEL + "raresuffix.txt");
        for (int r = 0; r < rs.size(); r++) {
            rareAffixes.add(rs.get(r, "name"));
        }
        TxtTable rp = TxtTable.load(EXCEL + "rareprefix.txt");
        for (int r = 0; r < rp.size(); r++) {
            rareAffixes.add(rp.get(r, "name"));
        }
        TxtTable lq = TxtTable.load(EXCEL + "lowqualityitems.txt");
        for (int r = 0; r < lq.size(); r++) {
            lowQuality.add(lq.get(r, "Name"));
        }
    }

    /** Préfixe magique (identifiant tel qu'enregistré, 0 = aucun). */
    public String magicPrefixKey(int id) {
        return id > 0 && id < magicPrefixes.size() ? magicPrefixes.get(id) : null;
    }

    /** Suffixe magique (identifiant tel qu'enregistré, 0 = aucun). */
    public String magicSuffixKey(int id) {
        return id > 0 && id < magicSuffixes.size() ? magicSuffixes.get(id) : null;
    }

    /** Affixe de nom rare : index 1-based sur [raresuffix][rareprefix]. */
    public String rareAffixKey(int id) {
        return id > 0 && id <= rareAffixes.size() ? rareAffixes.get(id - 1) : null;
    }

    public String lowQualityKey(int id) {
        return id >= 0 && id < lowQuality.size() ? lowQuality.get(id) : null;
    }

    // ------------------------------------------------------------------ skills / classes

    private static final List<String> CLASS_CODES = List.of("ama", "sor", "nec", "pal", "bar", "dru", "ass", "war");

    private void loadSkills() {
        TxtTable desc = TxtTable.load(EXCEL + "skilldesc.txt");
        Map<String, String> descNames = new HashMap<>();
        for (int r = 0; r < desc.size(); r++) {
            descNames.put(desc.get(r, "skilldesc"), desc.get(r, "str name"));
        }
        TxtTable t = TxtTable.load(EXCEL + "skills.txt");
        for (int r = 0; r < t.size(); r++) {
            int id = t.getInt(r, "*Id", -1);
            if (id < 0) {
                continue;
            }
            String nameKey = descNames.get(t.get(r, "skilldesc"));
            if (nameKey == null || nameKey.isEmpty()) {
                nameKey = t.get(r, "skill");
            }
            skills.put(id, new SkillDef(id, nameKey, CLASS_CODES.indexOf(t.get(r, "charclass"))));
        }
    }

    public SkillDef skill(int id) {
        return skills.get(id);
    }

    private void loadClasses() {
        TxtTable t = TxtTable.load(EXCEL + "charstats.txt");
        for (int r = 0; r < t.size(); r++) {
            if ("Expansion".equals(t.get(r, "class"))) {
                continue;
            }
            classes.add(new ClassDef(t.get(r, "StrAllSkills"),
                    new String[] {t.get(r, "StrSkillTab1"), t.get(r, "StrSkillTab2"), t.get(r, "StrSkillTab3")},
                    t.get(r, "StrClassOnly")));
        }
    }

    public ClassDef classDef(int classId) {
        return classId >= 0 && classId < classes.size() ? classes.get(classId) : null;
    }
}
