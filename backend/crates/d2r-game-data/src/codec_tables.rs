//! Codec tables of the current game version (105), on the description side: stats with
//! their description fields and description groups, base items with their name, types,
//! category, category in the interface of the game, tier, required level, inventory size,
//! durability and, for a weapon, its damage and attribute bonuses, for an armour, its defense
//! range, and the item types with their body locations and their class. The game files are those
//! of `codec_sources`, read with `TxtTable` and with the tree of the item types (`ItemTypes`).

use std::collections::{HashMap, HashSet};

use serde::{Serialize, Serializer};

use crate::codec_sources::{
    CodecSources, ItemTypes, SOURCES_105, SOURCES_105_EXPANSION, STAT_COUNT, stat_id,
};
use crate::game_kind::GameKind;
use crate::per_kind::PerKind;
use crate::txt_table::TxtTable;

/// Tables of the game files of version 105 of each kind of game, shared with the reading of the
/// saves. The bases of Reign of the Warlock only (`cs2`) are unknown to the Expansion: the scan
/// ignores such an item in a save of the Expansion.
static GAME_TABLES: PerKind<CodecTables> = PerKind::new(
    || CodecTables::parse(&SOURCES_105_EXPANSION),
    || CodecTables::parse(&SOURCES_105),
);

/// A stat of `itemstatcost.txt`.
#[derive(Debug, PartialEq)]
pub struct StatDef {
    /// Identifier (`*ID`, else `ID`, else the row number).
    pub id: i32,
    /// Name (`Stat`).
    pub name: String,
    /// `descpriority`.
    pub desc_priority: i32,
    /// `descfunc`.
    pub desc_func: i32,
    /// `descstrpos`.
    pub desc_str_pos: String,
    /// `descstrneg`.
    pub desc_str_neg: String,
    /// `descstr2`.
    pub desc_str2: String,
    /// `dgrp`.
    pub dgrp: i32,
    /// `dgrpfunc`.
    pub dgrp_func: i32,
    /// `dgrpstrpos`.
    pub dgrp_str_pos: String,
    /// `dgrpstr2`.
    pub dgrp_str2: String,
    /// `op`: the operation that makes this stat change another one (2: a value per
    /// character level).
    pub op: i32,
    /// `op param`.
    pub op_param: i32,
    /// `op stat1`: name of the first stat the operation changes.
    pub op_stat1: String,
    /// `advdisplay`: 0 if the stat is not one of the advanced statistics (see
    /// [`CodecTables::advanced_stats`]).
    pub adv_display: i32,
    /// `damagerelated`: whether the stat acts on the hits. On a weapon, it then acts on the
    /// hits of this weapon alone.
    pub damage_related: bool,
    /// Index of its row in the table, from 0. It is not always the identifier.
    pub row: usize,
}

impl StatDef {
    /// Whether the stat makes an item act by itself, with a chance: cast a skill (`descfunc` 15) or
    /// reanimate a monster (`descfunc` 23).
    pub fn acts_by_itself(&self) -> bool {
        matches!(self.desc_func, 15 | 23)
    }
}

/// Category of an item, from its type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Category {
    /// `rune`.
    Rune,
    /// `gem`.
    Gem,
    /// `jewl`.
    Jewel,
    /// `char`.
    Charm,
    /// `ring`.
    Ring,
    /// `amul`.
    Amulet,
    /// `helm`.
    Helm,
    /// `tors`.
    BodyArmor,
    /// `shld`.
    Shield,
    /// `glov`.
    Gloves,
    /// `boot`.
    Boots,
    /// `belt`.
    Belt,
    /// `weap`.
    Weapon,
    /// `poti`.
    Potion,
    /// `misc`, also the category of an item no other one contains.
    Misc,
}

impl Category {
    /// The categories, in detection priority order.
    pub const PRIORITY: [Category; 15] = [
        Category::Rune,
        Category::Gem,
        Category::Jewel,
        Category::Charm,
        Category::Ring,
        Category::Amulet,
        Category::Helm,
        Category::BodyArmor,
        Category::Shield,
        Category::Gloves,
        Category::Boots,
        Category::Belt,
        Category::Weapon,
        Category::Potion,
        Category::Misc,
    ];

    /// Item type whose descendants make the category.
    pub fn code(self) -> &'static str {
        match self {
            Category::Rune => "rune",
            Category::Gem => "gem",
            Category::Jewel => "jewl",
            Category::Charm => "char",
            Category::Ring => "ring",
            Category::Amulet => "amul",
            Category::Helm => "helm",
            Category::BodyArmor => "tors",
            Category::Shield => "shld",
            Category::Gloves => "glov",
            Category::Boots => "boot",
            Category::Belt => "belt",
            Category::Weapon => "weap",
            Category::Potion => "poti",
            Category::Misc => "misc",
        }
    }
}

/// A category is written as its key of the game (`char`, `poti`…).
impl Serialize for Category {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

/// Tier of an item that has an exceptional or elite version, ordered normal, exceptional,
/// elite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// Normal version.
    Normal,
    /// Exceptional version (`ubercode`).
    Exceptional,
    /// Elite version (`ultracode`).
    Elite,
}

/// `value`, a defense or a damage of a base, on an ethereal item: half more, rounded down.
pub fn ethereal_value(value: u32) -> u32 {
    value + value / 2
}

/// A base item of `weapons.txt`, `armor.txt` or `misc.txt`.
#[derive(Debug, PartialEq)]
pub struct ItemBase {
    /// Code (`code`).
    pub code: String,
    /// Key of the name in the strings (`namestr`).
    pub name_key: String,
    /// Category, from the type.
    pub category: Category,
    /// Code of the item type (`type`).
    pub type_code: String,
    /// Category of the item type in the interface of the game (`UICategory` of
    /// `itemtypes.txt`): `axes`, `bows`, `sword`…, also the key of its label in the strings;
    /// empty when the type has none.
    pub ui_category: String,
    /// Tier, `None` without `normcode`.
    pub tier: Option<Tier>,
    /// Required level (`levelreq`).
    pub level_req: i32,
    /// Required strength of the base (`reqstr`), 0 if empty, negative or invalid.
    pub required_strength: u32,
    /// Required dexterity of the base (`reqdex`), 0 if empty, negative or invalid.
    pub required_dexterity: u32,
    /// Weapon held in both hands (`2handed`).
    pub two_handed: bool,
    /// Two-handed weapon a barbarian holds in one hand (`1or2handed`).
    pub one_or_two_handed: bool,
    /// Minimum and maximum damage of a weapon held in one hand, of a shield or of boots
    /// (`mindam`, `maxdam`), 0 if empty.
    pub one_hand_damage: (u32, u32),
    /// Minimum and maximum damage of a weapon held in both hands (`2handmindam`,
    /// `2handmaxdam`), 0 if empty.
    pub two_hand_damage: (u32, u32),
    /// Minimum and maximum damage of a thrown weapon (`minmisdam`, `maxmisdam`); `None` if
    /// one is empty: only the javelins, the throwing knives and the throwing axes have them.
    pub throw_damage: Option<(u32, u32)>,
    /// Damage percent a point of strength gives with this item, in hundredths (`StrBonus`),
    /// 0 if empty.
    pub strength_bonus: u32,
    /// Damage percent a point of dexterity gives with this item, in hundredths (`DexBonus`),
    /// 0 if empty.
    pub dexterity_bonus: u32,
    /// Lowest and highest defense of an armour (`minac`, `maxac`), equal for some; `None` if
    /// one is empty: only the bases of `armor.txt` have them.
    pub defense: Option<(u32, u32)>,
    /// Maximum durability of the base (`durability`); `None` if empty: only the bases of
    /// `weapons.txt` and `armor.txt` have it. A bow has one, though `nodurability` is not 0;
    /// Phase Blade has 0.
    pub durability: Option<u32>,
    /// Type descending from `char`.
    pub charm: bool,
    /// Type descending from `tpot`: gas and oil potions.
    pub throwing_potion: bool,
    /// Miscellaneous item, hidden from the item lists by default: type descending from
    /// `poti`, `book`, `scro`, `key`, `bowq`, `xboq`, `tpot` or `play`, or one of the real
    /// quest items (`REAL_QUEST_ITEMS`).
    pub misc_item: bool,
    /// Item of a quest of the game (`quest` not 0): the Horadric Staff, Khalim's Will, the
    /// Horadric Cube…
    pub quest_item: bool,
    /// Width in the inventory (`invwidth`), 0 if negative or invalid.
    pub inv_width: u32,
    /// Height in the inventory (`invheight`), 0 if negative or invalid.
    pub inv_height: u32,
    /// Highest number of sockets it takes (`gemsockets`), 0 if empty.
    pub max_sockets: i32,
}

/// An item type: a row of `itemtypes.txt`.
#[derive(Debug, PartialEq)]
pub struct ItemTypeRow {
    /// Codes of the body locations the type goes on (`BodyLoc1`, `BodyLoc2`), empty for none.
    pub body_locations: [String; 2],
    /// Code of the class the type is restricted to (`Class`), empty for every class.
    pub class: String,
}

/// Codec tables of the description.
pub struct CodecTables {
    /// One slot per stat identifier, kept on the heap: as an array, the 512 slots (about
    /// 108 KiB) would be copied several times on the stack while the tables are built.
    stats: Box<[Option<StatDef>]>,
    desc_groups: HashMap<i32, Vec<i32>>,
    items: HashMap<String, ItemBase>,
    types: ItemTypes,
    type_rows: HashMap<String, ItemTypeRow>,
}

impl CodecTables {
    /// Tables of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static CodecTables {
        GAME_TABLES.get(kind)
    }

    /// Parses the game files.
    pub fn parse(sources: &CodecSources<'_>) -> CodecTables {
        let (stats, desc_groups) = parse_stats(sources.itemstatcost);
        CodecTables {
            stats,
            desc_groups,
            items: parse_items(sources),
            types: ItemTypes::parse(sources.itemtypes),
            type_rows: parse_type_rows(sources.itemtypes),
        }
    }

    /// Stat `id`, `None` if no row defines it.
    pub fn stat(&self, id: i32) -> Option<&StatDef> {
        let index = usize::try_from(id).ok()?;
        self.stats.get(index)?.as_ref()
    }

    /// Identifier of the stat named `name` (`Stat` of `itemstatcost.txt`), `None` if no row
    /// has this name.
    pub fn stat_id(&self, name: &str) -> Option<i32> {
        self.stats
            .iter()
            .flatten()
            .find(|stat| stat.name == name)
            .map(|stat| stat.id)
    }

    /// Stats of the advanced statistics (`advdisplay` neither empty nor 0), in row order, which is
    /// the order of the Advanced Stats screen of the game. That screen does not show the auras, the
    /// chances to cast nor the reanimations, which are among these stats.
    pub fn advanced_stats(&self) -> Vec<&StatDef> {
        let mut stats: Vec<&StatDef> = self
            .stats
            .iter()
            .flatten()
            .filter(|stat| stat.adv_display != 0)
            .collect();
        stats.sort_by_key(|stat| stat.row);
        stats
    }

    /// Stats of description group `group`, in row order.
    pub fn desc_group(&self, group: i32) -> &[i32] {
        self.desc_groups.get(&group).map_or(&[], Vec::as_slice)
    }

    /// Base item of the code, `None` if unknown.
    pub fn item(&self, code: &str) -> Option<&ItemBase> {
        self.items.get(code)
    }

    /// Whether the item type `item_type` is `root` or descends from it (`itemtypes.txt`).
    pub fn is_type(&self, item_type: &str, root: &str) -> bool {
        self.types.descends_from(item_type, root)
    }

    /// The item type of code `type_code`, `None` if unknown.
    pub fn item_type(&self, type_code: &str) -> Option<&ItemTypeRow> {
        self.type_rows.get(type_code)
    }

    /// The item type `root` and all the types that descend from it.
    pub fn type_family<'a>(&'a self, root: &'a str) -> HashSet<&'a str> {
        self.types.descendants(root)
    }

    /// Base items of the category `category`, by code.
    pub fn items_of(&self, category: Category) -> Vec<&ItemBase> {
        let mut items: Vec<&ItemBase> = self
            .items
            .values()
            .filter(|item| item.category == category)
            .collect();
        items.sort_by(|a, b| a.code.cmp(&b.code));
        items
    }
}

/// Stats and description groups.
type Stats = (Box<[Option<StatDef>]>, HashMap<i32, Vec<i32>>);

/// One stat per identifier, taken from `*ID`, else `ID`, else the row number: the last row
/// of an identifier wins, but each row with a positive `dgrp` joins its group.
/// An identifier outside 0..512 panics: the game file has none.
fn parse_stats(itemstatcost: &str) -> Stats {
    let table = TxtTable::parse(itemstatcost);
    let mut stats: Box<[Option<StatDef>]> =
        std::iter::repeat_with(|| None).take(STAT_COUNT).collect();
    let mut desc_groups: HashMap<i32, Vec<i32>> = HashMap::new();
    for row in 0..table.size() {
        let id = stat_id(&table, row);
        let text = |column| table.get(row, column).to_owned();
        let int = |column| table.get_int(row, column);
        let dgrp = int("dgrp");
        if dgrp > 0 {
            desc_groups.entry(dgrp).or_default().push(id);
        }
        stats[id as usize] = Some(StatDef {
            id,
            name: text("Stat"),
            desc_priority: int("descpriority"),
            desc_func: int("descfunc"),
            desc_str_pos: text("descstrpos"),
            desc_str_neg: text("descstrneg"),
            desc_str2: text("descstr2"),
            dgrp,
            dgrp_func: int("dgrpfunc"),
            dgrp_str_pos: text("dgrpstrpos"),
            dgrp_str2: text("dgrpstr2"),
            op: int("op"),
            op_param: int("op param"),
            op_stat1: text("op stat1"),
            adv_display: int("advdisplay"),
            damage_related: int("damagerelated") != 0,
            row,
        });
    }
    (stats, desc_groups)
}

/// One item type per code: the last row of a code wins, the rows without a code included.
fn parse_type_rows(itemtypes: &str) -> HashMap<String, ItemTypeRow> {
    let table = TxtTable::parse(itemtypes);
    (0..table.size())
        .map(|row| {
            let text = |column| table.get(row, column).to_owned();
            let item_type = ItemTypeRow {
                body_locations: [text("BodyLoc1"), text("BodyLoc2")],
                class: text("Class"),
            };
            (text("Code"), item_type)
        })
        .collect()
}

/// Root item types whose descendants are miscellaneous items: potions, tomes, scrolls, keys,
/// arrows, bolts, throwing potions and ears.
const MISC_ITEM_TYPES: [&str; 8] = [
    "poti", "book", "scro", "key", "bowq", "xboq", "tpot", "play",
];

/// Codes of the real quest items, miscellaneous items unlike the other items of type `ques`
/// (Horadric Cube, keys of Terror / Hate / Destruction, essences, Uber materials…).
const REAL_QUEST_ITEMS: [&str; 14] = [
    "bks", "bkd", "xyz", "j34", "g34", "bbb", "tr1", "mss", "ass", "qey", "qhr", "qbr", "ice",
    "tr2",
];

/// Items of `weapons`, `armor` then `misc`: the first code wins, rows without a code are
/// ignored. The families come from the descendants of the root types.
fn parse_items(sources: &CodecSources<'_>) -> HashMap<String, ItemBase> {
    let types = ItemTypes::parse(sources.itemtypes);
    let [charms, throwing_potions] = ["char", "tpot"].map(|root| types.descendants(root));
    let misc_types: Vec<_> = MISC_ITEM_TYPES
        .iter()
        .map(|root| types.descendants(root))
        .collect();
    let categories =
        Category::PRIORITY.map(|category| (category, types.descendants(category.code())));
    let type_table = TxtTable::parse(sources.itemtypes);
    let ui_categories: HashMap<&str, &str> = (0..type_table.size())
        .map(|row| {
            (
                type_table.get(row, "Code"),
                type_table.get(row, "UICategory"),
            )
        })
        .collect();
    let mut items = HashMap::new();
    for source in [sources.weapons, sources.armor, sources.misc] {
        let table = TxtTable::parse(source);
        for row in 0..table.size() {
            let code = table.get(row, "code");
            if code.is_empty() {
                continue;
            }
            let item_type = table.get(row, "type");
            let category = categories
                .iter()
                .find(|(_, types)| types.contains(item_type))
                .map_or(Category::Misc, |&(category, _)| category);
            let text = |column| table.get(row, column).to_owned();
            let int = |column| table.get_int(row, column);
            let number = |column| table.get_number(row, column);
            let filled = |column| table.get(row, column).parse::<u32>().ok();
            let range = |min, max| filled(min).zip(filled(max));
            items.entry(code.to_owned()).or_insert_with(|| ItemBase {
                code: code.to_owned(),
                name_key: text("namestr"),
                category,
                type_code: item_type.to_owned(),
                ui_category: ui_categories
                    .get(item_type)
                    .map_or_else(String::new, |&ui_category| ui_category.to_owned()),
                tier: tier(&table, row, code),
                level_req: int("levelreq"),
                required_strength: table.get_number(row, "reqstr"),
                required_dexterity: table.get_number(row, "reqdex"),
                two_handed: int("2handed") != 0,
                one_or_two_handed: int("1or2handed") != 0,
                one_hand_damage: (number("mindam"), number("maxdam")),
                two_hand_damage: (number("2handmindam"), number("2handmaxdam")),
                throw_damage: range("minmisdam", "maxmisdam"),
                strength_bonus: number("StrBonus"),
                dexterity_bonus: number("DexBonus"),
                defense: range("minac", "maxac"),
                durability: filled("durability"),
                charm: charms.contains(item_type),
                throwing_potion: throwing_potions.contains(item_type),
                misc_item: REAL_QUEST_ITEMS.contains(&code)
                    || misc_types.iter().any(|types| types.contains(item_type)),
                quest_item: int("quest") != 0,
                inv_width: table.get_number(row, "invwidth"),
                inv_height: table.get_number(row, "invheight"),
                max_sockets: int("gemsockets"),
            });
        }
    }
    items
}

/// Tier of the item: none without `normcode`, elite if its code is the `ultracode`, else
/// exceptional if it is the `ubercode`, else normal.
fn tier(table: &TxtTable, row: usize, code: &str) -> Option<Tier> {
    if table.get(row, "normcode").is_empty() {
        None
    } else if code == table.get(row, "ultracode") {
        Some(Tier::Elite)
    } else if code == table.get(row, "ubercode") {
        Some(Tier::Exceptional)
    } else {
        Some(Tier::Normal)
    }
}

#[cfg(test)]
mod tests {
    use super::{Category, CodecTables, ItemBase, ItemTypeRow, StatDef, Tier, ethereal_value};
    use crate::codec_sources::CodecSources;
    use crate::game_kind::GameKind;
    use crate::language::Language;
    use d2r_test_tag::tag;
    use std::collections::HashSet;
    use std::ptr;

    #[tag(unit)]
    #[test]
    fn a_category_is_written_as_its_key_of_the_game() {
        let json = serde_json::to_string(&Category::PRIORITY).expect("serializable");
        assert_eq!(
            json,
            r#"["rune","gem","jewl","char","ring","amul","helm","tors","shld","glov","boot","belt","weap","poti","misc"]"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_tier_is_written_in_lower_case() {
        let json = serde_json::to_string(&[Tier::Normal, Tier::Exceptional, Tier::Elite])
            .expect("serializable");
        assert_eq!(json, r#"["normal","exceptional","elite"]"#);
    }

    const TYPES: &str = "Code\tEquiv1\tEquiv2\nweap\t\t\narmo\t\t\n";
    const NO_ITEMS: &str = "code\ttype\n";

    /// Tables whose only source is `itemstatcost`.
    fn stats(itemstatcost: &str) -> CodecTables {
        CodecTables::parse(&CodecSources {
            itemstatcost,
            itemtypes: TYPES,
            weapons: NO_ITEMS,
            armor: NO_ITEMS,
            misc: NO_ITEMS,
        })
    }

    #[tag(unit)]
    #[test]
    fn reads_every_field_of_a_stat() {
        let tables = stats(
            "Stat\t*ID\tdescpriority\tdescfunc\tdescstrpos\tdescstrneg\tdescstr2\t\
             dgrp\tdgrpfunc\tdgrpstrpos\tdgrpstr2\top\top param\top stat1\tadvdisplay\tdamagerelated\n\
             first\t7\n\
             strength\t3\t67\t19\tModStr1a\tModStr1b\tModStr1c\t\
             5\t18\tGrpPos\tGrpTwo\t2\t-3\tlevel\t2\t1\n",
        );
        assert_eq!(
            tables.stat(3),
            Some(&StatDef {
                id: 3,
                name: "strength".to_owned(),
                desc_priority: 67,
                desc_func: 19,
                desc_str_pos: "ModStr1a".to_owned(),
                desc_str_neg: "ModStr1b".to_owned(),
                desc_str2: "ModStr1c".to_owned(),
                dgrp: 5,
                dgrp_func: 18,
                dgrp_str_pos: "GrpPos".to_owned(),
                dgrp_str2: "GrpTwo".to_owned(),
                op: 2,
                op_param: -3,
                op_stat1: "level".to_owned(),
                adv_display: 2,
                damage_related: true,
                row: 1,
            })
        );
    }

    /// Names of the advanced stats of `tables`, in order.
    fn advanced(tables: &CodecTables) -> Vec<&str> {
        tables
            .advanced_stats()
            .iter()
            .map(|stat| stat.name.as_str())
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_advanced_stats_have_an_advdisplay_and_keep_the_order_of_the_rows() {
        let tables = stats(
            "Stat\t*ID\tadvdisplay\n\
             two\t9\t2\n\
             one\t3\t1\n\
             empty\t5\t\n\
             zero\t4\t0\n\
             last\t1\t2\n",
        );
        assert_eq!(advanced(&tables), ["two", "one", "last"]);
        // a row added in the middle appears at its place
        let tables = stats(
            "Stat\t*ID\tadvdisplay\n\
             two\t9\t2\n\
             added\t2\t2\n\
             one\t3\t1\n\
             empty\t5\t\n\
             zero\t4\t0\n\
             last\t1\t2\n",
        );
        assert_eq!(advanced(&tables), ["two", "added", "one", "last"]);
    }

    #[tag(unit)]
    #[test]
    fn the_advanced_stats_of_the_game_tables() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let names = advanced(CodecTables::game(kind));
            assert_eq!(names.len(), 97, "{kind:?}");
            assert_eq!(names.first(), Some(&"manarecoverybonus"), "{kind:?}");
            assert_eq!(names.last(), Some(&"passive_dmg_pierce"), "{kind:?}");
        }
    }

    /// Tables whose only sources are the item files (`itemtypes` and `TYPES`).
    fn items(itemtypes: &str, weapons: &str, armor: &str, misc: &str) -> CodecTables {
        CodecTables::parse(&CodecSources {
            itemstatcost: "Stat\n",
            itemtypes,
            weapons,
            armor,
            misc,
        })
    }

    /// Item without type nor value.
    fn item(code: &str) -> ItemBase {
        ItemBase {
            code: code.to_owned(),
            name_key: String::new(),
            category: Category::Misc,
            tier: None,
            type_code: String::new(),
            ui_category: String::new(),
            level_req: 0,
            required_strength: 0,
            required_dexterity: 0,
            two_handed: false,
            one_or_two_handed: false,
            one_hand_damage: (0, 0),
            two_hand_damage: (0, 0),
            throw_damage: None,
            strength_bonus: 0,
            dexterity_bonus: 0,
            defense: None,
            durability: None,
            charm: false,
            throwing_potion: false,
            misc_item: false,
            quest_item: false,
            inv_width: 0,
            inv_height: 0,
            max_sockets: 0,
        }
    }

    /// Identifier of the stat named `name`.
    fn id_of(tables: &CodecTables, name: &str) -> Option<i32> {
        (0..512).find(|&id| tables.stat(id).is_some_and(|stat| stat.name == name))
    }

    #[tag(unit)]
    #[test]
    fn takes_the_identifier_from_star_id_then_id_then_the_row_number() {
        let tables = stats("Stat\t*ID\tID\nfive\t5\t9\nnine\t\t9\ntwo\tx\t\n");
        assert_eq!(id_of(&tables, "five"), Some(5));
        assert_eq!(id_of(&tables, "nine"), Some(9));
        assert_eq!(id_of(&tables, "two"), Some(2));
        assert_eq!(tables.stat(9).map(|stat| stat.id), Some(9));
        let tables = stats("Stat\nzero\none\n");
        assert_eq!(id_of(&tables, "zero"), Some(0));
        assert_eq!(id_of(&tables, "one"), Some(1));
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_stat_is_none() {
        let tables = stats("Stat\t*ID\nlast\t511\n");
        assert!(tables.stat(511).is_some());
        for id in [i32::MIN, -1, 0, 510, 512, i32::MAX] {
            assert_eq!(tables.stat(id), None, "{id}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_last_row_of_an_identifier_wins_but_every_row_joins_its_group() {
        let tables = stats(
            "Stat\t*ID\tdgrp\n\
             a\t1\t2\n\
             b\t2\t0\n\
             c\t3\t2\n\
             d\t4\t1\n\
             e\t1\t0\n\
             f\t5\t2\n\
             g\t3\t2\n\
             h\t6\t-1\n",
        );
        assert_eq!(tables.stat(1).map(|stat| stat.name.as_str()), Some("e"));
        assert_eq!(tables.desc_group(2), [1, 3, 5, 3]);
        assert_eq!(tables.desc_group(1), [4]);
        for group in [0, -1, 3, 9] {
            assert!(tables.desc_group(group).is_empty(), "{group}");
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_every_column_of_an_item() {
        let tables = items(
            TYPES,
            NO_ITEMS,
            NO_ITEMS,
            "code\tnamestr\ttype\tlevelreq\treqstr\treqdex\t2handed\t1or2handed\tinvwidth\tinvheight\t\
             mindam\tmaxdam\t2handmindam\t2handmaxdam\tStrBonus\tDexBonus\tquest\tgemsockets\t\
             minmisdam\tmaxmisdam\tminac\tmaxac\tdurability\n\
             abc\tName\tswor\t12\t35\t27\t1\t1\t2\t3\t2\t9\t8\t17\t100\t50\t10\t4\t5\t6\t11\t13\t24\n",
        );
        assert_eq!(
            tables.item("abc"),
            Some(&ItemBase {
                name_key: "Name".to_owned(),
                type_code: "swor".to_owned(),
                level_req: 12,
                required_strength: 35,
                required_dexterity: 27,
                two_handed: true,
                one_or_two_handed: true,
                one_hand_damage: (2, 9),
                two_hand_damage: (8, 17),
                throw_damage: Some((5, 6)),
                strength_bonus: 100,
                dexterity_bonus: 50,
                defense: Some((11, 13)),
                durability: Some(24),
                quest_item: true,
                inv_width: 2,
                inv_height: 3,
                max_sockets: 4,
                ..item("abc")
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_ui_category_is_that_of_the_item_type_empty_without_one() {
        let tables = items(
            "Code\tEquiv1\tEquiv2\tUICategory\nweap\t\t\t\nswor\tweap\t\tsword\n",
            "code\ttype\nabc\tswor\ndef\tweap\nghi\tnone\n",
            NO_ITEMS,
            NO_ITEMS,
        );
        let ui_category = |code| tables.item(code).unwrap().ui_category.as_str();
        assert_eq!(["abc", "def", "ghi"].map(ui_category), ["sword", "", ""]);
    }

    #[tag(unit)]
    #[test]
    fn a_negative_or_invalid_inventory_size_is_zero() {
        let tables = items(
            TYPES,
            NO_ITEMS,
            NO_ITEMS,
            "code\tinvwidth\tinvheight\nabc\t-1\t2.5\n",
        );
        let item = tables.item("abc").unwrap();
        assert_eq!((item.inv_width, item.inv_height), (0, 0));
    }

    #[tag(unit)]
    #[test]
    fn the_first_code_wins_in_weapons_armor_misc_order() {
        let tables = items(
            TYPES,
            "code\tnamestr\nabc\tweapon\n",
            "code\tnamestr\nabc\tarmor\ndef\tarmor\n",
            "code\tnamestr\nabc\tmisc\ndef\tmisc\nghi\tfirst\nghi\tsecond\n\tnone\n",
        );
        let name = |code| tables.item(code).map(|item| item.name_key.as_str());
        assert_eq!(name("abc"), Some("weapon"));
        assert_eq!(name("def"), Some("armor"));
        assert_eq!(name("ghi"), Some("first"));
        // rows without a code (separators) create no item; the code is looked up as is
        assert_eq!(name(""), None);
        assert_eq!(name("ghi "), None);
        assert_eq!(name("zzz"), None);
    }

    #[tag(unit)]
    #[test]
    fn the_items_of_a_category_by_code() {
        let tables = items(
            "Code\tEquiv1\tEquiv2\nrune\t\t\nmisc\t\t\n",
            NO_ITEMS,
            NO_ITEMS,
            "code\ttype\nr02\trune\nkey\tmisc\nr01\trune\n",
        );
        let codes = |category| -> Vec<&str> {
            tables
                .items_of(category)
                .iter()
                .map(|item| item.code.as_str())
                .collect()
        };
        assert_eq!(codes(Category::Rune), ["r01", "r02"]);
        assert_eq!(codes(Category::Misc), ["key"]);
        assert_eq!(codes(Category::Gem), [""; 0]);
    }

    /// Families of the item `code`, by name.
    fn families(tables: &CodecTables, code: &str) -> Vec<&'static str> {
        let item = tables.item(code).unwrap();
        [
            ("charm", item.charm),
            ("throwing_potion", item.throwing_potion),
        ]
        .into_iter()
        .filter_map(|(name, set)| set.then_some(name))
        .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_families_come_from_the_descendants_of_their_root_types() {
        let types = "Code\tEquiv1\tEquiv2\n\
                     scha\tchar\t\n\
                     thro\tweap\t\n\
                     tpot\tthro\t\n\
                     poti\tmisc\t\n\
                     gas\ttpot\t\n";
        let tables = items(
            types,
            "code\ttype\nc\tmisc\nk\tthro\nl\ttpot\n",
            NO_ITEMS,
            "code\ttype\ne\t\nf\tscha\nm\tgas\np\tpoti\n",
        );
        let none: [&str; 0] = [];
        assert_eq!(families(&tables, "c"), none);
        assert_eq!(families(&tables, "e"), none);
        assert_eq!(families(&tables, "f"), ["charm"]);
        assert_eq!(families(&tables, "k"), none);
        assert_eq!(families(&tables, "l"), ["throwing_potion"]);
        assert_eq!(families(&tables, "m"), ["throwing_potion"]);
        assert_eq!(families(&tables, "p"), none);
    }

    #[tag(unit)]
    #[test]
    fn a_misc_item_has_a_type_descending_from_a_hidden_root_type() {
        let types = "Code\tEquiv1\tEquiv2\n\
                     misc\t\t\n\
                     poti\tmisc\t\n\
                     hpot\tpoti\t\n\
                     mpot\tpoti\t\n\
                     rpot\thpot\tmpot\n\
                     book\tmisc\t\n\
                     scro\tmisc\t\n\
                     key\tmisc\t\n\
                     misl\tmisc\t\n\
                     bowq\tmisl\tseco\n\
                     xboq\tmisl\tseco\n\
                     mboq\tbowq\t\n\
                     mxbq\txboq\t\n\
                     thro\tweap\t\n\
                     tpot\tthro\t\n\
                     jave\tthro\t\n\
                     play\tmisc\t\n\
                     torc\tmisc\t\n\
                     elix\tmisc\t\n\
                     body\tmisc\t\n\
                     ques\t\t\n\
                     weap\t\t\n";
        let hidden = [
            "poti", "hpot", "rpot", "book", "scro", "key", "bowq", "xboq", "mboq", "mxbq", "tpot",
            "play",
        ];
        let shown = [
            "misc", "misl", "thro", "jave", "torc", "elix", "body", "ques", "weap", "zzz", "",
        ];
        let misc: String = hidden
            .iter()
            .chain(&shown)
            .map(|item_type| format!("i{item_type}\t{item_type}\n"))
            .collect();
        let tables = items(types, NO_ITEMS, NO_ITEMS, &format!("code\ttype\n{misc}"));
        let misc_item = |item_type: &str| tables.item(&format!("i{item_type}")).unwrap().misc_item;
        for item_type in hidden {
            assert!(misc_item(item_type), "{item_type}");
        }
        for item_type in shown {
            assert!(!misc_item(item_type), "{item_type}");
        }
    }

    #[tag(unit)]
    #[test]
    fn only_the_real_quest_items_are_misc_items() {
        let game = CodecTables::game(GameKind::Warlock);
        let misc_item = |code| game.item(code).unwrap().misc_item;
        let real = [
            "bks", "bkd", "xyz", "j34", "g34", "bbb", "tr1", "mss", "ass", "qey", "qhr", "qbr",
            "ice", "tr2",
        ];
        for code in real {
            assert_eq!(game.item(code).unwrap().type_code, "ques", "{code}");
            assert!(misc_item(code), "{code}");
        }
        let others = [
            "box", "pk1", "pk2", "pk3", "dhn", "bey", "mbr", "toa", "tes", "ceh", "bet", "fed",
            "std", "xa1", "xa2", "xa3", "xa4", "xa5", "ua1", "ua2", "ua3", "ua4", "ua5", "um1",
            "um2", "um3", "um4", "um5", "um6",
        ];
        for code in others {
            assert_eq!(game.item(code).unwrap().type_code, "ques", "{code}");
            assert!(!misc_item(code), "{code}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_misc_items_of_the_game_tables() {
        let game = CodecTables::game(GameKind::Warlock);
        let misc_item = |code| game.item(code).unwrap().misc_item;
        // potions, tomes, scrolls, keys, arrows and bolts, throwing potions, ears
        for code in [
            "hp1", "hpf", "mp5", "mpf", "rvs", "rvl", "vps", "yps", "wms", "tbk", "ibk", "tsc",
            "isc", "0sc", "key", "luv", "aqv", "cqv", "gps", "opl", "ear",
        ] {
            assert!(misc_item(code), "{code}");
        }
        // torch, elixir, herb, body parts, rune, gem, jewel, charm, javelin, weapon, armour
        for code in [
            "tch", "elx", "hrb", "hrt", "eyz", "r01", "gcv", "jew", "cm1", "jav", "hax", "uap",
        ] {
            assert!(!misc_item(code), "{code}");
        }
    }

    #[tag(unit)]
    #[test]
    fn takes_the_first_category_containing_the_type() {
        // every category is also a descendant of misc, armo or weap; two types are in two
        // categories
        let types = "Code\tEquiv1\tEquiv2\n\
                     rune\tmisc\tweap\n\
                     gem\tmisc\t\n\
                     jewl\tmisc\t\n\
                     char\tmisc\t\n\
                     scha\tchar\t\n\
                     ring\tmisc\t\n\
                     amul\tmisc\t\n\
                     helm\tarmo\t\n\
                     tors\tarmo\t\n\
                     shld\tarmo\t\n\
                     glov\tarmo\t\n\
                     boot\tarmo\t\n\
                     belt\tarmo\t\n\
                     axe\tweap\t\n\
                     hybrid\tweap\thelm\n\
                     poti\tmisc\t\n\
                     elix\tpoti\t\n\
                     misc\t\t\n\
                     armo\t\t\n\
                     weap\t\t\n";
        let cases = [
            ("rune", Category::Rune),
            ("gem", Category::Gem),
            ("jewl", Category::Jewel),
            ("scha", Category::Charm),
            ("ring", Category::Ring),
            ("amul", Category::Amulet),
            ("helm", Category::Helm),
            ("tors", Category::BodyArmor),
            ("shld", Category::Shield),
            ("glov", Category::Gloves),
            ("boot", Category::Boots),
            ("belt", Category::Belt),
            ("axe", Category::Weapon),
            ("hybrid", Category::Helm),
            ("elix", Category::Potion),
            ("misc", Category::Misc),
            // outside every category
            ("armo", Category::Misc),
            ("zzz", Category::Misc),
            ("", Category::Misc),
        ];
        let misc: String = cases
            .iter()
            .enumerate()
            .map(|(row, (item_type, _))| format!("i{row}\t{item_type}\n"))
            .collect();
        let tables = items(types, NO_ITEMS, NO_ITEMS, &format!("code\ttype\n{misc}"));
        for (row, (item_type, category)) in cases.into_iter().enumerate() {
            let item = tables.item(&format!("i{row}")).unwrap();
            assert_eq!(item.category, category, "{item_type}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_type_is_itself_and_the_types_it_descends_from() {
        let game = CodecTables::game(GameKind::Warlock);
        // a sword, a wand; the swords and the daggers are blades, the wands are blunt weapons
        for (item_type, root, expected) in [
            ("swor", "swor", true),
            ("swor", "blde", true),
            ("wand", "blun", true),
            ("wand", "blde", false),
            ("blde", "swor", false),
        ] {
            assert_eq!(
                game.is_type(item_type, root),
                expected,
                "{item_type} {root}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_type_gives_its_body_locations_and_its_class() {
        let types = "Code\tBodyLoc1\tBodyLoc2\tClass\n\
                     ring\trrin\tlrin\t\n\
                     orb\thead\t\tama\n\
                     \tfeet\t\t\n\
                     orb\trarm\t\tsor\n";
        let tables = items(types, NO_ITEMS, NO_ITEMS, NO_ITEMS);
        let row = |first: &str, second: &str, class: &str| ItemTypeRow {
            body_locations: [first.to_owned(), second.to_owned()],
            class: class.to_owned(),
        };
        assert_eq!(tables.item_type("ring"), Some(&row("rrin", "lrin", "")));
        // the last row of a code wins, and a row without a code counts
        assert_eq!(tables.item_type("orb"), Some(&row("rarm", "", "sor")));
        assert_eq!(tables.item_type(""), Some(&row("feet", "", "")));
        assert_eq!(tables.item_type("zzz"), None);
    }

    #[tag(unit)]
    #[test]
    fn a_type_family_is_the_type_and_its_descendants() {
        let types = "Code\tEquiv1\tEquiv2\n\
                     axe\tmele\t\n\
                     mele\tweap\t\n\
                     taxe\tmisc\taxe\n\
                     misc\t\t\n\
                     weap\t\t\n";
        let tables = items(types, NO_ITEMS, NO_ITEMS, NO_ITEMS);
        for (root, family) in [
            ("weap", &["weap", "mele", "axe", "taxe"][..]),
            ("misc", &["misc", "taxe"]),
            ("taxe", &["taxe"]),
            // a type absent from the table is alone in its family
            ("zzz", &["zzz"]),
        ] {
            let expected: HashSet<&str> = family.iter().copied().collect();
            assert_eq!(tables.type_family(root), expected, "{root}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_second_type_does_not_change_the_category() {
        let types = "Code\tEquiv1\tEquiv2\nrune\t\t\naxe\tweap\t\nweap\t\t\n";
        let tables = items(
            types,
            "code\ttype\ttype2\na\taxe\trune\nb\tzzz\trune\n",
            NO_ITEMS,
            NO_ITEMS,
        );
        let category = |code| tables.item(code).unwrap().category;
        assert_eq!(category("a"), Category::Weapon);
        assert_eq!(category("b"), Category::Misc);
    }

    #[tag(unit)]
    #[test]
    fn the_tier_comes_from_the_code_columns() {
        let tables = items(
            TYPES,
            "code\tnormcode\tubercode\tultracode\n\
             hax\thax\taxe\t2ax\n\
             axe\thax\taxe\t2ax\n\
             2ax\thax\taxe\t2ax\n\
             both\tn\tboth\tboth\n\
             none\t\tnone\tnone\n\
             other\tx\t\t\n",
            NO_ITEMS,
            NO_ITEMS,
        );
        let tier = |code| tables.item(code).unwrap().tier;
        assert_eq!(tier("hax"), Some(Tier::Normal));
        assert_eq!(tier("axe"), Some(Tier::Exceptional));
        assert_eq!(tier("2ax"), Some(Tier::Elite));
        // ultracode comes first
        assert_eq!(tier("both"), Some(Tier::Elite));
        // without normcode, no tier
        assert_eq!(tier("none"), None);
        assert_eq!(tier("other"), Some(Tier::Normal));
    }

    #[tag(unit)]
    #[test]
    fn reads_the_stats_of_the_game_tables() {
        let game = CodecTables::game(GameKind::Warlock);
        assert!(ptr::eq(game, CodecTables::game(GameKind::Warlock)));
        let strength = game.stat(0).unwrap();
        assert_eq!(
            strength,
            &StatDef {
                id: 0,
                name: "strength".to_owned(),
                desc_priority: 67,
                desc_func: 19,
                desc_str_pos: "ModStr1a".to_owned(),
                desc_str_neg: "ModStr1a".to_owned(),
                desc_str2: String::new(),
                dgrp: 1,
                dgrp_func: 19,
                dgrp_str_pos: "Moditem2allattrib".to_owned(),
                dgrp_str2: String::new(),
                op: 0,
                op_param: 0,
                op_stat1: String::new(),
                adv_display: 0,
                damage_related: false,
                row: 0,
            }
        );
        // item_hp_perlevel: described by level, through its operation
        let per_level = game.stat(216).unwrap();
        assert_eq!(per_level.name, "item_hp_perlevel");
        assert_eq!(per_level.desc_str2, "increaseswithplaylevelX");
        assert_eq!(per_level.op, 2);
        assert_eq!(per_level.op_param, 3);
        assert_eq!(per_level.op_stat1, "maxhp");
        // all attributes, all resistances
        assert_eq!(game.desc_group(1), [0, 1, 2, 3]);
        assert_eq!(game.desc_group(2), [39, 41, 43, 45]);
        // the last identifier is heraldtier (367)
        assert_eq!(
            game.stat(367).map(|stat| stat.name.as_str()),
            Some("heraldtier")
        );
        for id in [-1, 368, 400, 511, 512, 99_999] {
            assert_eq!(game.stat(id), None, "{id}");
        }
    }

    #[tag(unit)]
    #[test]
    fn every_weapon_and_armour_of_the_game_has_a_ui_category_the_strings_name() {
        let strings = crate::string_table::StringTable::game();
        let categories = [
            Category::Weapon,
            Category::Helm,
            Category::BodyArmor,
            Category::Shield,
            Category::Gloves,
            Category::Boots,
            Category::Belt,
        ];
        for item in categories
            .into_iter()
            .flat_map(|category| CodecTables::game(GameKind::Warlock).items_of(category))
        {
            let key = item.ui_category.as_str();
            assert!(
                strings.find(key, Language::Fr).is_some(),
                "{} {key:?}",
                item.code
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_stat_is_found_by_its_name() {
        let game = CodecTables::game(GameKind::Warlock);
        assert_eq!(game.stat_id("strength"), Some(0));
        assert_eq!(game.stat_id("dexterity"), Some(2));
        assert_eq!(game.stat_id("item_dexterity_perlevel"), Some(221));
        assert_eq!(game.stat_id("heraldtier"), Some(367));
        assert_eq!(game.stat_id("unknown"), None);
        assert_eq!(game.stat_id(""), None);
    }

    #[tag(unit)]
    #[test]
    fn reads_the_items_of_the_game_tables() {
        let game = CodecTables::game(GameKind::Warlock);
        assert_eq!(
            game.item("uap"),
            Some(&ItemBase {
                name_key: "uap".to_owned(),
                category: Category::Helm,
                type_code: "helm".to_owned(),
                ui_category: "helms".to_owned(),
                tier: Some(Tier::Elite),
                level_req: 43,
                required_strength: 50,
                defense: Some((98, 141)),
                durability: Some(12),
                inv_width: 2,
                inv_height: 2,
                max_sockets: 2,
                ..item("uap")
            })
        );
        assert_eq!(
            game.item("gcv"),
            Some(&ItemBase {
                name_key: "gcv".to_owned(),
                category: Category::Gem,
                type_code: "gema".to_owned(),
                ui_category: "gems".to_owned(),
                level_req: 1,
                inv_width: 1,
                inv_height: 1,
                ..item("gcv")
            })
        );
        let item = |code| game.item(code).unwrap();
        let summary = |code| {
            let item = item(code);
            (
                item.category,
                item.tier,
                item.level_req,
                item.inv_width,
                item.inv_height,
            )
        };
        // values of the golden files (testdata/golden/describe/)
        assert_eq!(summary("r30"), (Category::Rune, None, 63, 1, 1));
        assert_eq!(
            summary("hax"),
            (Category::Weapon, Some(Tier::Normal), 0, 1, 3)
        );
        assert_eq!(
            summary("9ha"),
            (Category::Weapon, Some(Tier::Exceptional), 19, 1, 3)
        );
        assert_eq!(
            summary("7ha"),
            (Category::Weapon, Some(Tier::Elite), 40, 1, 3)
        );
        assert_eq!(summary("cm3"), (Category::Charm, None, 0, 1, 3));
        assert_eq!(summary("hp1"), (Category::Potion, None, 0, 1, 1));
        assert_eq!(summary("amu"), (Category::Amulet, None, 0, 1, 1));
        assert_eq!(summary("rin"), (Category::Ring, None, 0, 1, 1));
        assert_eq!(summary("jew"), (Category::Jewel, None, 0, 1, 1));
        assert_eq!(summary("box"), (Category::Misc, None, 0, 2, 2));
        assert_eq!(game.item("zzzz"), None);
    }

    #[tag(unit)]
    #[test]
    fn reads_the_required_strength_and_dexterity_of_the_game_tables() {
        let game = CodecTables::game(GameKind::Warlock);
        let required = |code| {
            let item = game.item(code).unwrap();
            (item.required_strength, item.required_dexterity)
        };
        // weapons.txt, armor.txt, misc.txt
        assert_eq!(required("am1"), (30, 45));
        assert_eq!(required("lax"), (35, 0));
        assert_eq!(required("uap"), (50, 0));
        assert_eq!(required("rin"), (0, 0));
    }

    #[tag(unit)]
    #[test]
    fn an_empty_negative_or_invalid_requirement_is_zero() {
        let tables = items(
            TYPES,
            "code\treqstr\treqdex\nabc\t\t-1\n",
            "code\treqstr\treqdex\ndef\t2.5\tx\n",
            NO_ITEMS,
        );
        for code in ["abc", "def"] {
            let item = tables.item(code).unwrap();
            assert_eq!(
                (item.required_strength, item.required_dexterity),
                (0, 0),
                "{code}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_defense_range_of_the_game_tables() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let defense = |code| CodecTables::game(kind).item(code).unwrap().defense;
            // Sacred Armor, Monarch, Shako, Sash (one possible value)
            assert_eq!(defense("uar"), Some((487, 600)), "{kind:?}");
            assert_eq!(defense("uit"), Some((133, 148)), "{kind:?}");
            assert_eq!(defense("uap"), Some((98, 141)), "{kind:?}");
            assert_eq!(defense("lbl"), Some((2, 2)), "{kind:?}");
            // Hand Axe, Ring
            assert_eq!(defense("hax"), None, "{kind:?}");
            assert_eq!(defense("rin"), None, "{kind:?}");
        }
        // Old Book: a grimoire of Reign of the Warlock, an empty row in the Expansion
        let old_book = |kind| CodecTables::game(kind).item("wa1").unwrap().defense;
        assert_eq!(old_book(GameKind::Warlock), Some((2, 5)));
        assert_eq!(old_book(GameKind::Expansion), None);
    }

    #[tag(unit)]
    #[test]
    fn a_base_without_both_defense_columns_filled_has_no_defense() {
        let tables = items(
            TYPES,
            NO_ITEMS,
            "code\tminac\tmaxac\na\t0\t3\nb\t\t3\nc\t2\t\nd\t-1\t3\ne\t2\tx\n",
            NO_ITEMS,
        );
        let defense = |code| tables.item(code).unwrap().defense;
        assert_eq!(
            ["a", "b", "c", "d", "e"].map(defense),
            [Some((0, 3)), None, None, None, None]
        );
    }

    /// Whether the items of `category` are armours of `armor.txt`.
    fn is_armour(category: Category) -> bool {
        matches!(
            category,
            Category::Helm
                | Category::BodyArmor
                | Category::Shield
                | Category::Gloves
                | Category::Boots
                | Category::Belt
        )
    }

    #[tag(unit)]
    #[test]
    fn every_armour_of_the_game_has_a_defense_range_and_no_other_base_has_one() {
        // the 15 grimoires are armours of Reign of the Warlock only
        for (kind, count) in [(GameKind::Expansion, 202), (GameKind::Warlock, 217)] {
            let mut armours = 0;
            for item in CodecTables::game(kind).items.values() {
                assert_eq!(
                    item.defense.is_some(),
                    is_armour(item.category),
                    "{}",
                    item.code
                );
                if let Some((min, max)) = item.defense {
                    assert!((1..=max).contains(&min), "{} {min} {max}", item.code);
                    armours += 1;
                }
            }
            assert_eq!(armours, count, "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_ethereal_item_has_half_more_defense_or_damage_rounded_down() {
        assert_eq!([0, 1, 6, 7].map(ethereal_value), [0, 1, 9, 10]);
    }

    #[tag(unit)]
    #[test]
    fn reads_the_durability_of_the_game_tables() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let durability = |code| CodecTables::game(kind).item(code).unwrap().durability;
            // Sacred Armor, Monarch, Shako, Hand Axe
            assert_eq!(durability("uar"), Some(60), "{kind:?}");
            assert_eq!(durability("uit"), Some(86), "{kind:?}");
            assert_eq!(durability("uap"), Some(12), "{kind:?}");
            assert_eq!(durability("hax"), Some(28), "{kind:?}");
            // Phase Blade, Hydra Bow
            assert_eq!(durability("7cr"), Some(0), "{kind:?}");
            assert_eq!(durability("6lw"), Some(55), "{kind:?}");
            // Ring
            assert_eq!(durability("rin"), None, "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_empty_negative_or_invalid_durability_is_none() {
        let tables = items(
            TYPES,
            "code\tdurability\na\t0\nb\t\nc\t-1\nd\tx\n",
            NO_ITEMS,
            NO_ITEMS,
        );
        let durability = |code| tables.item(code).unwrap().durability;
        assert_eq!(
            ["a", "b", "c", "d"].map(durability),
            [Some(0), None, None, None]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_weapons_and_the_armours_alone_have_a_durability_0_for_phase_blade() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            for item in CodecTables::game(kind).items.values() {
                let code = item.code.as_str();
                let weapon = item.category == Category::Weapon;
                assert_eq!(
                    item.durability.is_some(),
                    weapon || is_armour(item.category),
                    "{code}"
                );
                // Phase Blade is the only one whose durability is 0
                assert_eq!(item.durability == Some(0), code == "7cr", "{code}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_throw_damage_of_the_game_tables() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let damage = |code| {
                let item = CodecTables::game(kind).item(code).unwrap();
                (item.one_hand_damage, item.throw_damage)
            };
            // Flying Axe, Ceremonial Javelin, Hand Axe, Rancid Gas Potion
            assert_eq!(damage("7ta"), ((17, 65), Some((15, 66))), "{kind:?}");
            assert_eq!(damage("ama"), ((18, 35), Some((18, 54))), "{kind:?}");
            assert_eq!(damage("hax"), ((3, 6), None), "{kind:?}");
            assert_eq!(damage("gps"), ((0, 1), None), "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_base_without_both_throw_damage_columns_filled_has_no_throw_damage() {
        let tables = items(
            TYPES,
            "code\tminmisdam\tmaxmisdam\na\t0\t3\nb\t\t3\nc\t2\t\n",
            NO_ITEMS,
            NO_ITEMS,
        );
        let damage = |code| tables.item(code).unwrap().throw_damage;
        assert_eq!(["a", "b", "c"].map(damage), [Some((0, 3)), None, None]);
    }

    #[tag(unit)]
    #[test]
    fn the_javelins_and_the_throwing_knives_and_axes_are_the_bases_with_a_throw_damage() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            for item in CodecTables::game(kind).items.values() {
                let thrown = ["jave", "ajav", "tkni", "taxe"].contains(&item.type_code.as_str());
                assert_eq!(item.throw_damage.is_some(), thrown, "{}", item.code);
                if let Some((min, max)) = item.throw_damage {
                    assert!((1..max).contains(&min), "{} {min} {max}", item.code);
                }
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_description_of_the_stats() {
        // "x% chance to cast…" (`item_skillonhit`) comes after "Indestructible" (160) in Reign
        // of the Warlock only
        let priority = |kind| {
            let tables = CodecTables::game(kind);
            tables.stat(198).expect("a stat").desc_priority
        };
        assert_eq!(priority(GameKind::Expansion), 160);
        assert_eq!(priority(GameKind::Warlock), 158);
        // the bases of both have the same size
        let size = |kind| {
            let base = CodecTables::game(kind).item("uap").expect("a base");
            (base.inv_width, base.inv_height)
        };
        assert_eq!(size(GameKind::Expansion), size(GameKind::Warlock));
    }

    #[tag(unit)]
    #[test]
    fn the_crafted_sunder_charm_is_only_in_the_tables_of_reign_of_the_warlock() {
        let has_charm = |kind| CodecTables::game(kind).item("cs2").is_some();
        assert!(!has_charm(GameKind::Expansion));
        assert!(has_charm(GameKind::Warlock));
    }

    #[tag(unit)]
    #[test]
    fn a_chance_to_cast_or_to_reanimate_makes_an_item_act_by_itself() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let acts_by_itself = |name: &str| {
                let tables = CodecTables::game(kind);
                let id = tables.stat_id(name).expect(name);
                tables.stat(id).expect(name).acts_by_itself()
            };
            // `descfunc` 15 and 23
            assert!(acts_by_itself("item_skillonhit"), "{kind:?}");
            assert!(acts_by_itself("item_skillongethit"), "{kind:?}");
            assert!(acts_by_itself("item_reanimate"), "{kind:?}");
            // 19, an aura (16) and the charges of a skill (24)
            assert!(!acts_by_itself("strength"), "{kind:?}");
            assert!(!acts_by_itself("item_aura"), "{kind:?}");
            assert!(!acts_by_itself("item_charged_skill"), "{kind:?}");
        }
    }
}
