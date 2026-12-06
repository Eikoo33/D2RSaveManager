package d2r.savemanager.gamedata;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

import d2r.savemanager.gamedata.GameData.ItemBase;
import d2r.savemanager.gamedata.GameData.StatDef;

/**
 * Tables nécessaires au décodage binaire (statistiques et objets de base) pour une version de sauvegarde.
 */
public final class CodecTables {

    private final StatDef[] stats = new StatDef[512];
    private final Map<String, ItemBase> items = new HashMap<>();
    private final Map<Integer, List<Integer>> descGroups = new HashMap<>();

    CodecTables(String dir) {
        loadStats(dir);
        loadItems(dir);
    }


    private void loadStats(String dir) {
        TxtTable t = TxtTable.load(dir + "itemstatcost.txt");
        for (int r = 0; r < t.size(); r++) {
            int id = t.getInt(r, "*ID", t.getInt(r, "ID", r));
            if (id < 0 || id >= stats.length) {
                continue;
            }
            StatDef def = new StatDef(id, t.get(r, "Stat"),
                    t.getBool(r, "CSvSigned"), t.getInt(r, "CSvBits"), t.getInt(r, "CSvParam"),
                    t.getInt(r, "Save Bits"), t.getInt(r, "Save Add"), t.getInt(r, "Save Param Bits"),
                    t.getInt(r, "ValShift"),
                    t.getInt(r, "descpriority"), t.getInt(r, "descfunc"), t.getInt(r, "descval"),
                    t.get(r, "descstrpos"), t.get(r, "descstrneg"), t.get(r, "descstr2"),
                    t.getInt(r, "dgrp"), t.getInt(r, "dgrpfunc"), t.getInt(r, "dgrpval"),
                    t.get(r, "dgrpstrpos"), t.get(r, "dgrpstrneg"), t.get(r, "dgrpstr2"),
                    t.getInt(r, "op"), t.getInt(r, "op param"));
            stats[id] = def;
            if (def.dgrp() > 0) {
                descGroups.computeIfAbsent(def.dgrp(), k -> new ArrayList<>()).add(id);
            }
        }
    }

    public StatDef stat(int id) {
        StatDef def = id >= 0 && id < stats.length ? stats[id] : null;
        if (def == null) {
            throw new IllegalArgumentException(Language.tr("Unknown stat: ", "Statistique inconnue : ") + id);
        }
        return def;
    }

    public StatDef statOrNull(int id) {
        return id >= 0 && id < stats.length ? stats[id] : null;
    }

    public List<Integer> descGroup(int group) {
        return descGroups.getOrDefault(group, List.of());
    }


    private void loadItems(String dir) {
        TxtTable types = TxtTable.load(dir + "itemtypes.txt");
        Map<String, List<String>> children = new HashMap<>();
        for (int r = 0; r < types.size(); r++) {
            String code = types.get(r, "Code");
            if (code.isEmpty()) {
                continue;
            }
            for (String parentCol : new String[] {"Equiv1", "Equiv2"}) {
                String parent = types.get(r, parentCol);
                if (!parent.isEmpty()) {
                    children.computeIfAbsent(parent, k -> new ArrayList<>()).add(code);
                }
            }
        }
        Map<String, Set<String>> descendants = new HashMap<>();
        for (String root : new String[] {"armo", "weap", "gold", "char", "body", "play", "scro", "book"}) {
            descendants.put(root, descendants(root, children));
        }
        Map<String, Set<String>> categorySets = new LinkedHashMap<>();
        for (String cat : GameData.CATEGORIES.keySet()) {
            categorySets.put(cat, descendants(cat, children));
        }

        for (String file : new String[] {"weapons.txt", "armor.txt", "misc.txt"}) {
            TxtTable t = TxtTable.load(dir + file);
            for (int r = 0; r < t.size(); r++) {
                String code = t.get(r, "code");
                if (code.isEmpty() || items.containsKey(code)) {
                    continue;
                }
                String type = t.get(r, "type");
                String type2 = t.get(r, "type2");
                String category = "misc";
                for (Map.Entry<String, Set<String>> e : categorySets.entrySet()) {
                    if (e.getValue().contains(type) || e.getValue().contains(type2)) {
                        category = e.getKey();
                        break;
                    }
                }
                String tier = null;
                String norm = t.get(r, "normcode");
                if (!norm.isEmpty()) {
                    if (code.equals(t.get(r, "ultracode"))) {
                        tier = "elite";
                    } else if (code.equals(t.get(r, "ubercode"))) {
                        tier = "exceptional";
                    } else {
                        tier = "normal";
                    }
                }
                ItemBase base = new ItemBase(code, t.get(r, "namestr"), type, type2, category, tier,
                        t.getInt(r, "levelreq"),
                        is(descendants, "armo", type), is(descendants, "weap", type), is(descendants, "gold", type),
                        t.getInt(r, "stackable") != 0, is(descendants, "char", type),
                        is(descendants, "body", type), is(descendants, "play", type),
                        is(descendants, "scro", type) || is(descendants, "book", type),
                        t.getInt(r, "quest") != 0, t.getInt(r, "questdiffcheck") != 0,
                        t.getInt(r, "invwidth"), t.getInt(r, "invheight"));
                items.put(code, base);
            }
        }
    }

    private static boolean is(Map<String, Set<String>> sets, String root, String type) {
        return !type.isEmpty() && sets.get(root).contains(type);
    }

    private static Set<String> descendants(String root, Map<String, List<String>> children) {
        Set<String> result = new HashSet<>();
        Deque<String> stack = new ArrayDeque<>();
        stack.push(root);
        while (!stack.isEmpty()) {
            String c = stack.pop();
            if (result.add(c)) {
                children.getOrDefault(c, List.of()).forEach(stack::push);
            }
        }
        return result;
    }

    public ItemBase item(String code) {
        ItemBase base = items.get(code);
        if (base == null) {
            throw new IllegalArgumentException(Language.tr("Unknown item: '", "Objet inconnu : '") + code + "'");
        }
        return base;
    }

    public ItemBase itemOrNull(String code) {
        return items.get(code);
    }

}
