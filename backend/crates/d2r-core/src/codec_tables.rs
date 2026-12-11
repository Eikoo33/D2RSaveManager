//! Codec tables of the current game version (105), on the description side: stats with
//! their description fields and description groups, base items with their name, types,
//! category, tier, required level and inventory size. The game files are those of `d2r-save`, read with its `TxtTable`.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use d2r_save::codec_tables::{CodecSources, SOURCES_105};
use d2r_save::txt_table::TxtTable;
use serde::{Serialize, Serializer};

use crate::language::Language;
use crate::translations;

/// Tables of the game files of version 105, shared with `d2r-save`.
static GAME_TABLES: LazyLock<CodecTables> = LazyLock::new(|| CodecTables::parse(&SOURCES_105));

/// A stat of `itemstatcost.txt`.
#[derive(Debug, PartialEq)]
pub struct StatDef {
    /// Identifier (`*ID`, else `ID`, else the row number).
    pub id: i32,
    /// Name (`Stat`).
    pub name: String,
    /// `CSvSigned`.
    pub csv_signed: bool,
    /// `CSvBits`.
    pub csv_bits: i32,
    /// `CSvParam`.
    pub csv_param: i32,
    /// `Save Bits`.
    pub save_bits: i32,
    /// `Save Add`.
    pub save_add: i32,
    /// `Save Param Bits`.
    pub save_param_bits: i32,
    /// `ValShift`.
    pub val_shift: i32,
    /// `descpriority`.
    pub desc_priority: i32,
    /// `descfunc`.
    pub desc_func: i32,
    /// `descval`.
    pub desc_val: i32,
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
    /// `dgrpval`.
    pub dgrp_val: i32,
    /// `dgrpstrpos`.
    pub dgrp_str_pos: String,
    /// `dgrpstrneg`.
    pub dgrp_str_neg: String,
    /// `dgrpstr2`.
    pub dgrp_str2: String,
    /// `op`.
    pub op: i32,
    /// `op param`.
    pub op_param: i32,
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

    /// Label of the category in `language`.
    pub fn label(self, language: Language) -> &'static str {
        let key = match self {
            Category::Rune => "category.rune",
            Category::Gem => "category.gem",
            Category::Jewel => "category.jewel",
            Category::Charm => "category.charm",
            Category::Ring => "category.ring",
            Category::Amulet => "category.amulet",
            Category::Helm => "category.helm",
            Category::BodyArmor => "category.bodyArmor",
            Category::Shield => "category.shield",
            Category::Gloves => "category.gloves",
            Category::Boots => "category.boots",
            Category::Belt => "category.belt",
            Category::Weapon => "category.weapon",
            Category::Potion => "category.potion",
            Category::Misc => "category.misc",
        };
        translations::text(language, key)
    }
}

/// A category is written as its key of the game (`char`, `poti`…).
impl Serialize for Category {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

/// Tier of an item that has an exceptional or elite version.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// Normal version.
    Normal,
    /// Exceptional version (`ubercode`).
    Exceptional,
    /// Elite version (`ultracode`).
    Elite,
}

/// A base item of `weapons.txt`, `armor.txt` or `misc.txt`.
#[derive(Debug, PartialEq)]
pub struct ItemBase {
    /// Code (`code`).
    pub code: String,
    /// Key of the name in the strings (`namestr`).
    pub name_key: String,
    /// Type (`type`).
    pub type_code: String,
    /// Second type (`type2`).
    pub type2_code: String,
    /// Category, from the type.
    pub category: Category,
    /// Tier, `None` without `normcode`.
    pub tier: Option<Tier>,
    /// Required level (`levelreq`).
    pub level_req: i32,
    /// Type descending from `armo`.
    pub armor: bool,
    /// Type descending from `weap`.
    pub weapon: bool,
    /// Type descending from `gold`.
    pub gold: bool,
    /// Non-zero `stackable` column.
    pub stackable: bool,
    /// Type descending from `char`.
    pub charm: bool,
    /// Type descending from `body`.
    pub body_part: bool,
    /// Type descending from `play`.
    pub player_part: bool,
    /// Type descending from `scro` or from `book`.
    pub scroll_or_book: bool,
    /// Type descending from `misl`: arrows and bolts.
    pub missile: bool,
    /// Non-zero `quest` column.
    pub quest: bool,
    /// Non-zero `questdiffcheck` column.
    pub quest_difficulty: bool,
    /// Width in the inventory (`invwidth`), 0 if negative or invalid.
    pub inv_width: u32,
    /// Height in the inventory (`invheight`), 0 if negative or invalid.
    pub inv_height: u32,
}

/// Number of possible stat identifiers (9 bits).
const STAT_COUNT: usize = 512;

/// Codec tables of the description.
pub struct CodecTables {
    /// One slot per stat identifier, kept on the heap: as an array, the 512 slots (about
    /// 108 KiB) would be copied several times on the stack while the tables are built.
    stats: Box<[Option<StatDef>]>,
    desc_groups: HashMap<i32, Vec<i32>>,
    items: HashMap<String, ItemBase>,
}

impl CodecTables {
    /// Tables of the game, parsed on first use.
    pub fn game() -> &'static CodecTables {
        LazyLock::force(&GAME_TABLES)
    }

    /// Parses the game files.
    pub fn parse(sources: &CodecSources<'_>) -> CodecTables {
        let (stats, desc_groups) = parse_stats(sources.itemstatcost);
        CodecTables {
            stats,
            desc_groups,
            items: parse_items(sources),
        }
    }

    /// Stat `id`, `None` if no row defines it.
    pub fn stat(&self, id: i32) -> Option<&StatDef> {
        let index = usize::try_from(id).ok()?;
        self.stats.get(index)?.as_ref()
    }

    /// Stats of description group `group`, in row order.
    pub fn desc_group(&self, group: i32) -> &[i32] {
        self.desc_groups.get(&group).map_or(&[], Vec::as_slice)
    }

    /// Base item of the code, `None` if unknown.
    pub fn item(&self, code: &str) -> Option<&ItemBase> {
        self.items.get(code)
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
        let number = table.get_int_or(row, "ID", row as i32);
        let id = table.get_int_or(row, "*ID", number);
        let text = |column| table.get(row, column).to_owned();
        let int = |column| table.get_int(row, column);
        let dgrp = int("dgrp");
        if dgrp > 0 {
            desc_groups.entry(dgrp).or_default().push(id);
        }
        stats[id as usize] = Some(StatDef {
            id,
            name: text("Stat"),
            csv_signed: table.get_bool(row, "CSvSigned"),
            csv_bits: int("CSvBits"),
            csv_param: int("CSvParam"),
            save_bits: int("Save Bits"),
            save_add: int("Save Add"),
            save_param_bits: int("Save Param Bits"),
            val_shift: int("ValShift"),
            desc_priority: int("descpriority"),
            desc_func: int("descfunc"),
            desc_val: int("descval"),
            desc_str_pos: text("descstrpos"),
            desc_str_neg: text("descstrneg"),
            desc_str2: text("descstr2"),
            dgrp,
            dgrp_func: int("dgrpfunc"),
            dgrp_val: int("dgrpval"),
            dgrp_str_pos: text("dgrpstrpos"),
            dgrp_str_neg: text("dgrpstrneg"),
            dgrp_str2: text("dgrpstr2"),
            op: int("op"),
            op_param: int("op param"),
        });
    }
    (stats, desc_groups)
}

/// Items of `weapons`, `armor` then `misc`: the first code wins, rows without a code are
/// ignored. The families come from the descendants of the root types.
fn parse_items(sources: &CodecSources<'_>) -> HashMap<String, ItemBase> {
    let types = TxtTable::parse(sources.itemtypes);
    let links: Vec<_> = (0..types.size())
        .map(|row| {
            (
                types.get(row, "Code"),
                types.get(row, "Equiv1"),
                types.get(row, "Equiv2"),
            )
        })
        .filter(|(code, _, _)| !code.is_empty())
        .collect();
    let [
        armors,
        weapons,
        golds,
        charms,
        bodies,
        players,
        scrolls,
        books,
        missiles,
    ] = [
        "armo", "weap", "gold", "char", "body", "play", "scro", "book", "misl",
    ]
    .map(|root| descendants(root, &links));
    let categories =
        Category::PRIORITY.map(|category| (category, descendants(category.code(), &links)));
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
            items.entry(code.to_owned()).or_insert_with(|| ItemBase {
                code: code.to_owned(),
                name_key: text("namestr"),
                type_code: item_type.to_owned(),
                type2_code: text("type2"),
                category,
                tier: tier(&table, row, code),
                level_req: int("levelreq"),
                armor: armors.contains(item_type),
                weapon: weapons.contains(item_type),
                gold: golds.contains(item_type),
                stackable: int("stackable") != 0,
                charm: charms.contains(item_type),
                body_part: bodies.contains(item_type),
                player_part: players.contains(item_type),
                scroll_or_book: scrolls.contains(item_type) || books.contains(item_type),
                missile: missiles.contains(item_type),
                quest: int("quest") != 0,
                quest_difficulty: int("questdiffcheck") != 0,
                inv_width: table.get_number(row, "invwidth"),
                inv_height: table.get_number(row, "invheight"),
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

/// The root and all its descendants through `Equiv1` / `Equiv2`, computed in passes, as in
/// `d2r-save`: each one adds the types one of whose parents is already in the set. An
/// incomplete pass adds at least one type, so as many passes as links are enough, cycles
/// included (an early exit would make the mutant of its condition loop forever).
fn descendants<'a>(root: &'a str, links: &[(&'a str, &'a str, &'a str)]) -> HashSet<&'a str> {
    let mut set = HashSet::from([root]);
    for _ in 0..links.len() {
        for &(code, parent1, parent2) in links {
            if set.contains(parent1) || set.contains(parent2) {
                set.insert(code);
            }
        }
    }
    set
}

#[cfg(test)]
mod tests {
    use super::{Category, CodecTables, ItemBase, StatDef, Tier};
    use crate::language::Language;
    use d2r_save::codec_tables::CodecSources;
    use std::ptr;

    #[test]
    fn a_category_is_written_as_its_key_of_the_game() {
        let json = serde_json::to_string(&Category::PRIORITY).expect("serializable");
        assert_eq!(
            json,
            r#"["rune","gem","jewl","char","ring","amul","helm","tors","shld","glov","boot","belt","weap","poti","misc"]"#
        );
    }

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

    #[test]
    fn reads_every_field_of_a_stat() {
        let tables = stats(
            "Stat\t*ID\tCSvSigned\tCSvBits\tCSvParam\tSave Bits\tSave Add\tSave Param Bits\t\
             ValShift\tdescpriority\tdescfunc\tdescval\tdescstrpos\tdescstrneg\tdescstr2\t\
             dgrp\tdgrpfunc\tdgrpval\tdgrpstrpos\tdgrpstrneg\tdgrpstr2\top\top param\n\
             strength\t3\t1\t10\t2\t8\t32\t6\t4\t67\t19\t1\tModStr1a\tModStr1b\tModStr1c\t\
             5\t18\t2\tGrpPos\tGrpNeg\tGrpTwo\t13\t-3\n",
        );
        assert_eq!(
            tables.stat(3),
            Some(&StatDef {
                id: 3,
                name: "strength".to_owned(),
                csv_signed: true,
                csv_bits: 10,
                csv_param: 2,
                save_bits: 8,
                save_add: 32,
                save_param_bits: 6,
                val_shift: 4,
                desc_priority: 67,
                desc_func: 19,
                desc_val: 1,
                desc_str_pos: "ModStr1a".to_owned(),
                desc_str_neg: "ModStr1b".to_owned(),
                desc_str2: "ModStr1c".to_owned(),
                dgrp: 5,
                dgrp_func: 18,
                dgrp_val: 2,
                dgrp_str_pos: "GrpPos".to_owned(),
                dgrp_str_neg: "GrpNeg".to_owned(),
                dgrp_str2: "GrpTwo".to_owned(),
                op: 13,
                op_param: -3,
            })
        );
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
            type_code: String::new(),
            type2_code: String::new(),
            category: Category::Misc,
            tier: None,
            level_req: 0,
            armor: false,
            weapon: false,
            gold: false,
            stackable: false,
            charm: false,
            body_part: false,
            player_part: false,
            scroll_or_book: false,
            missile: false,
            quest: false,
            quest_difficulty: false,
            inv_width: 0,
            inv_height: 0,
        }
    }

    /// Identifier of the stat named `name`.
    fn id_of(tables: &CodecTables, name: &str) -> Option<i32> {
        (0..512).find(|&id| tables.stat(id).is_some_and(|stat| stat.name == name))
    }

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

    #[test]
    fn an_unknown_stat_is_none() {
        let tables = stats("Stat\t*ID\nlast\t511\n");
        assert!(tables.stat(511).is_some());
        for id in [i32::MIN, -1, 0, 510, 512, i32::MAX] {
            assert_eq!(tables.stat(id), None, "{id}");
        }
    }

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

    #[test]
    fn reads_every_column_of_an_item() {
        let tables = items(
            TYPES,
            NO_ITEMS,
            NO_ITEMS,
            "code\tnamestr\ttype\ttype2\tlevelreq\tstackable\tquest\tquestdiffcheck\t\
             invwidth\tinvheight\n\
             abc\tName\tfoo\tbar\t12\t1\t1\t1\t2\t3\n",
        );
        assert_eq!(
            tables.item("abc"),
            Some(&ItemBase {
                name_key: "Name".to_owned(),
                type_code: "foo".to_owned(),
                type2_code: "bar".to_owned(),
                level_req: 12,
                stackable: true,
                quest: true,
                quest_difficulty: true,
                inv_width: 2,
                inv_height: 3,
                ..item("abc")
            })
        );
    }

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

    /// Families of the item `code`, by name.
    fn families(tables: &CodecTables, code: &str) -> Vec<&'static str> {
        let item = tables.item(code).unwrap();
        [
            ("armor", item.armor),
            ("weapon", item.weapon),
            ("gold", item.gold),
            ("charm", item.charm),
            ("body", item.body_part),
            ("player", item.player_part),
            ("scroll_or_book", item.scroll_or_book),
            ("missile", item.missile),
        ]
        .into_iter()
        .filter_map(|(name, set)| set.then_some(name))
        .collect()
    }

    #[test]
    fn follows_types_through_equiv1_and_equiv2_over_several_levels() {
        // children are listed before their parents, with a cycle and a row without a code
        let types = "Code\tEquiv1\tEquiv2\n\
                     axe\tmelee\t\n\
                     melee\tweap\t\n\
                     hybrid\tmisc\taxe\n\
                     cycle1\tcycle2\t\n\
                     cycle2\tcycle1\tarmo\n\
                     \tweap\t\n\
                     scha\tchar\t\n\
                     tome\tbook\t\n\
                     bowq\tmisl\tseco\n\
                     weap\t\t\n";
        let tables = items(
            types,
            "code\ttype\na\taxe\nb\thybrid\nc\tmisc\n",
            "code\ttype\nd\tcycle1\n",
            "code\ttype\ne\t\nf\tscha\ng\ttome\nh\tscro\ni\tbody\nj\tplay\nk\tgold\nl\tbowq\nm\tmisl\n",
        );
        let none: [&str; 0] = [];
        assert_eq!(families(&tables, "a"), ["weapon"]);
        assert_eq!(families(&tables, "b"), ["weapon"]);
        assert_eq!(families(&tables, "c"), none);
        assert_eq!(families(&tables, "d"), ["armor"]);
        // an empty type does not inherit from the row without a code
        assert_eq!(families(&tables, "e"), none);
        assert_eq!(families(&tables, "f"), ["charm"]);
        assert_eq!(families(&tables, "g"), ["scroll_or_book"]);
        assert_eq!(families(&tables, "h"), ["scroll_or_book"]);
        assert_eq!(families(&tables, "i"), ["body"]);
        assert_eq!(families(&tables, "j"), ["player"]);
        assert_eq!(families(&tables, "k"), ["gold"]);
        assert_eq!(families(&tables, "l"), ["missile"]);
        assert_eq!(families(&tables, "m"), ["missile"]);
    }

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

    #[test]
    fn reads_the_stats_of_the_game_tables() {
        let game = CodecTables::game();
        assert!(ptr::eq(game, CodecTables::game()));
        let strength = game.stat(0).unwrap();
        assert_eq!(
            strength,
            &StatDef {
                id: 0,
                name: "strength".to_owned(),
                csv_signed: false,
                csv_bits: 10,
                csv_param: 0,
                save_bits: 8,
                save_add: 32,
                save_param_bits: 0,
                val_shift: 0,
                desc_priority: 67,
                desc_func: 19,
                desc_val: 0,
                desc_str_pos: "ModStr1a".to_owned(),
                desc_str_neg: "ModStr1a".to_owned(),
                desc_str2: String::new(),
                dgrp: 1,
                dgrp_func: 19,
                dgrp_val: 0,
                dgrp_str_pos: "Moditem2allattrib".to_owned(),
                dgrp_str_neg: "Moditem2allattrib".to_owned(),
                dgrp_str2: String::new(),
                op: 0,
                op_param: 0,
            }
        );
        // item_hp_perlevel: described by level, through its operation
        let per_level = game.stat(216).unwrap();
        assert_eq!(per_level.name, "item_hp_perlevel");
        assert_eq!(per_level.val_shift, 8);
        assert_eq!(per_level.desc_str2, "increaseswithplaylevelX");
        assert_eq!((per_level.op, per_level.op_param), (2, 3));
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

    #[test]
    fn reads_the_items_of_the_game_tables() {
        let game = CodecTables::game();
        assert_eq!(
            game.item("uap"),
            Some(&ItemBase {
                name_key: "uap".to_owned(),
                type_code: "helm".to_owned(),
                category: Category::Helm,
                tier: Some(Tier::Elite),
                level_req: 43,
                armor: true,
                inv_width: 2,
                inv_height: 2,
                ..item("uap")
            })
        );
        assert_eq!(
            game.item("gcv"),
            Some(&ItemBase {
                name_key: "gcv".to_owned(),
                type_code: "gema".to_owned(),
                type2_code: "gem0".to_owned(),
                category: Category::Gem,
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
        assert!(item("box").quest);
        assert_eq!((item("gld").gold, item("gld").stackable), (true, true));
        assert_eq!(
            (item("ass").quest, item("ass").quest_difficulty),
            (true, true)
        );
        assert_eq!(game.item("zzzz"), None);
    }

    #[test]
    fn labels_of_the_categories_in_french_and_in_english() {
        let labels: Vec<_> = Category::PRIORITY
            .iter()
            .map(|category| (category.label(Language::Fr), category.label(Language::En)))
            .collect();
        assert_eq!(
            labels,
            [
                ("Runes", "Runes"),
                ("Gemmes", "Gems"),
                ("Joyaux", "Jewels"),
                ("Charmes", "Charms"),
                ("Anneaux", "Rings"),
                ("Amulettes", "Amulets"),
                ("Casques", "Helms"),
                ("Armures", "Body armor"),
                ("Boucliers", "Shields"),
                ("Gants", "Gloves"),
                ("Bottes", "Boots"),
                ("Ceintures", "Belts"),
                ("Armes", "Weapons"),
                ("Potions", "Potions"),
                ("Divers", "Misc"),
            ]
        );
    }
}
