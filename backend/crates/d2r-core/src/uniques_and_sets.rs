//! Unique items, set items and set names of the game (`uniqueitems.txt`, `setitems.txt`,
//! `sets.txt`).

use std::collections::HashMap;

use d2r_save::txt_table::TxtTable;

use crate::game_mode::GameKind;
use crate::per_kind::{PerKind, excel};
use crate::properties::Property;
use crate::skills_and_classes::SkillsAndClasses;

/// Tables of each kind of game, parsed on first use.
static GAME_TABLES: PerKind<UniquesAndSets> = PerKind::new(
    || {
        UniquesAndSets::parse(
            excel!("expansion", "uniqueitems"),
            excel!("expansion", "setitems"),
            excel!("expansion", "sets"),
            SkillsAndClasses::game(GameKind::Expansion),
        )
    },
    || {
        UniquesAndSets::parse(
            excel!("reign-of-the-warlock", "uniqueitems"),
            excel!("reign-of-the-warlock", "setitems"),
            excel!("reign-of-the-warlock", "sets"),
            SkillsAndClasses::game(GameKind::Warlock),
        )
    },
);

/// A unique item of `uniqueitems.txt`.
#[derive(Debug, PartialEq)]
pub struct UniqueDef {
    /// Identifier (`*ID`).
    pub id: i32,
    /// Key of the name (`index`).
    pub name_key: String,
    /// Code of the base item (`code`).
    pub code: String,
    /// Required level (`lvl req`).
    pub level_req: i32,
    /// Group of the uniques an inventory holds at most one of (`carry1`), `None` if the
    /// unique is not limited.
    pub carry_group: Option<u16>,
    /// Left out of the game's Chronicle (`disableChronicle`).
    pub chronicle_disabled: bool,
}

/// An item of a set, in `setitems.txt`.
#[derive(Debug, PartialEq)]
pub struct SetItemDef {
    /// Identifier (`*ID`).
    pub id: i32,
    /// Key of the name (`index`).
    pub name_key: String,
    /// Index of its set in `sets.txt` (`set`).
    pub set_key: String,
    /// Code of the base item (`item`).
    pub code: String,
    /// Required level (`lvl req`).
    pub level_req: i32,
    /// How its own set bonuses (`aprop1a` to `aprop5b`) come (`add func`): 1 by the other
    /// items of the set worn, 2 by their number, 0 always, saved with its ordinary stats.
    pub add_func: u8,
    /// Left out of the game's Chronicle (`disableChronicle`).
    pub chronicle_disabled: bool,
}

/// The bonuses of a whole set (`sets.txt`), which come with the number of its items worn.
#[derive(Debug, Default, PartialEq)]
pub struct SetBonuses {
    /// Each partial bonus and the number of items it needs: `PCode2a` to `PCode5b`, with
    /// their `PParam`, `PMin` and `PMax`, from 2 to 5 items.
    pub partial: Vec<(usize, Property)>,
    /// The full set bonuses: `FCode1` to `FCode8`, with their `FParam`, `FMin` and `FMax`, when every
    /// item of the set is worn.
    pub full: Vec<Property>,
}

/// The parameter `text` of a property of `sets.txt`: its number, else the identifier of the
/// skill of `skills` it names (`skill` of `skills.txt`: `oskill` of Trang-Oul's Avatar), else 0.
fn param(text: &str, skills: &SkillsAndClasses) -> i32 {
    text.parse()
        .ok()
        .or_else(|| skills.skill_named(text).map(|skill| skill.id))
        .unwrap_or(0)
}

/// Unique items, set items and set names.
pub struct UniquesAndSets {
    uniques: HashMap<i32, UniqueDef>,
    set_items: HashMap<i32, SetItemDef>,
    /// Name of each set by index, sets without a name left out.
    set_names: HashMap<String, String>,
    /// Bonuses of the whole sets, by index in `sets.txt`.
    set_bonuses: HashMap<String, SetBonuses>,
}

impl UniquesAndSets {
    /// Tables of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static UniquesAndSets {
        GAME_TABLES.get(kind)
    }

    /// Parses the texts of `uniqueitems.txt`, `setitems.txt` and `sets.txt`; a skill a set
    /// bonus names is looked up in `skills`.
    pub fn parse(
        uniqueitems: &str,
        setitems: &str,
        sets: &str,
        skills: &SkillsAndClasses,
    ) -> UniquesAndSets {
        let uniques = by_identifier(uniqueitems, |table, row, id| UniqueDef {
            id,
            name_key: table.get(row, "index").to_owned(),
            code: table.get(row, "code").to_owned(),
            level_req: table.get_int(row, "lvl req"),
            carry_group: Some(table.get_number(row, "carry1")).filter(|&group| group != 0),
            chronicle_disabled: chronicle_disabled(table, row),
        });
        let set_items = by_identifier(setitems, |table, row, id| SetItemDef {
            id,
            name_key: table.get(row, "index").to_owned(),
            set_key: table.get(row, "set").to_owned(),
            code: table.get(row, "item").to_owned(),
            level_req: table.get_int(row, "lvl req"),
            add_func: table.get_number(row, "add func"),
            chronicle_disabled: chronicle_disabled(table, row),
        });
        let table = TxtTable::parse(sets);
        let set_names = (0..table.size())
            .filter(|&row| !table.get(row, "name").is_empty())
            .map(|row| {
                (
                    table.get(row, "index").to_owned(),
                    table.get(row, "name").to_owned(),
                )
            })
            .collect();
        let set_bonuses = (0..table.size())
            .map(|row| {
                // the property of the columns `<letter>Code<suffix>`, `<letter>Param<suffix>`,
                // `<letter>Min<suffix>` and `<letter>Max<suffix>`
                let property = |letter: &str, suffix: &str| {
                    let column = |name: &str| format!("{letter}{name}{suffix}");
                    let code = table.get(row, &column("Code"));
                    (!code.is_empty()).then(|| Property {
                        code: code.to_owned(),
                        param: param(table.get(row, &column("Param")), skills),
                        value: table.get_int(row, &column("Min")),
                        max: table.get_int(row, &column("Max")),
                    })
                };
                let partial = (2..=5)
                    .flat_map(|count| ["a", "b"].map(|side| (count, format!("{count}{side}"))))
                    .filter_map(|(count, suffix)| {
                        property("P", &suffix).map(|bonus| (count, bonus))
                    })
                    .collect();
                let full = (1..=8)
                    .filter_map(|n| property("F", &n.to_string()))
                    .collect();
                let bonuses = SetBonuses { partial, full };
                (table.get(row, "index").to_owned(), bonuses)
            })
            .collect();
        UniquesAndSets {
            uniques,
            set_items,
            set_names,
            set_bonuses,
        }
    }

    /// Unique item `id`, `None` if unknown.
    pub fn unique(&self, id: u16) -> Option<&UniqueDef> {
        self.uniques.get(&i32::from(id))
    }

    /// Set item `id`, `None` if unknown.
    pub fn set_item(&self, id: u16) -> Option<&SetItemDef> {
        self.set_items.get(&i32::from(id))
    }

    /// Every unique item, by identifier.
    pub fn uniques(&self) -> Vec<&UniqueDef> {
        by_id(self.uniques.values(), |unique| unique.id)
    }

    /// Every set item, by identifier.
    pub fn set_items(&self) -> Vec<&SetItemDef> {
        by_id(self.set_items.values(), |item| item.id)
    }

    /// Items of the set (index in `sets.txt`), by identifier.
    pub fn set_members(&self, set_key: &str) -> Vec<&SetItemDef> {
        by_id(
            self.set_items
                .values()
                .filter(|item| item.set_key == set_key),
            |item| item.id,
        )
    }

    /// The bonuses of the whole set `set_key` (index in `sets.txt`); none for a set without
    /// bonus or unknown.
    pub fn set_bonuses(&self, set_key: &str) -> Option<&SetBonuses> {
        self.set_bonuses.get(set_key)
    }

    /// Key of the name of the set (index in `sets.txt`), the index itself if the set is
    /// unknown or has no name.
    pub fn set_name_key<'a>(&'a self, set_key: &'a str) -> &'a str {
        self.set_names.get(set_key).map_or(set_key, String::as_str)
    }
}

/// The rows `rows`, sorted by their identifier `id`.
fn by_id<'a, T>(rows: impl Iterator<Item = &'a T>, id: impl Fn(&T) -> i32) -> Vec<&'a T> {
    let mut rows: Vec<&T> = rows.collect();
    rows.sort_by_key(|row| id(row));
    rows
}

/// Whether the game's Chronicle leaves the row out (`disableChronicle` is 1).
fn chronicle_disabled(table: &TxtTable, row: usize) -> bool {
    table.get_int(row, "disableChronicle") == 1
}

/// Rows of the table indexed by their `*ID`, rows whose `*ID` is negative or absent
/// (separators such as `Expansion`) left out.
fn by_identifier<T>(text: &str, read: impl Fn(&TxtTable, usize, i32) -> T) -> HashMap<i32, T> {
    let table = TxtTable::parse(text);
    (0..table.size())
        .filter_map(|row| {
            let id = table.get_int_or(row, "*ID", -1);
            (id >= 0).then(|| (id, read(&table, row, id)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{SetBonuses, SetItemDef, UniqueDef, UniquesAndSets};
    use crate::game_mode::GameKind;
    use crate::properties::Property;
    use crate::skills_and_classes::SkillsAndClasses;

    fn uniques(uniqueitems: &str) -> UniquesAndSets {
        UniquesAndSets::parse(
            uniqueitems,
            "",
            "",
            SkillsAndClasses::game(GameKind::Warlock),
        )
    }

    fn set_items(setitems: &str) -> UniquesAndSets {
        UniquesAndSets::parse("", setitems, "", SkillsAndClasses::game(GameKind::Warlock))
    }

    #[tag(unit)]
    #[test]
    fn reads_a_unique_by_its_identifier() {
        let tables = uniques(
            "index\t*ID\tcode\tlvl req\n\
             The Gnasher\t0\thax\t5\n\
             Harlequin Crest\t248\tuap\t62\n",
        );
        assert_eq!(
            tables.unique(248),
            Some(&UniqueDef {
                id: 248,
                name_key: "Harlequin Crest".to_owned(),
                code: "uap".to_owned(),
                level_req: 62,
                carry_group: None,
                chronicle_disabled: false,
            })
        );
        assert_eq!(
            tables.unique(0).map(|unique| unique.code.as_str()),
            Some("hax")
        );
        assert_eq!(tables.unique(1), None);
    }

    #[tag(unit)]
    #[test]
    fn reads_the_carry_group_of_a_unique() {
        let tables = uniques(
            "index\t*ID\tcode\tcarry1\n\
             Annihilus\t381\tcm1\t1002\n\
             Harlequin Crest\t248\tuap\t\n",
        );
        let group = |id| tables.unique(id).and_then(|unique| unique.carry_group);
        assert_eq!(group(381), Some(1002));
        assert_eq!(group(248), None);
    }

    #[tag(unit)]
    #[test]
    fn the_uniques_and_set_items_by_identifier_and_whether_the_chronicle_leaves_them_out() {
        let tables = UniquesAndSets::parse(
            "index\t*ID\tcode\tdisableChronicle\n\
             Harlequin Crest\t248\tuap\t\n\
             Azurewrath\t29\tcrs\t1\n",
            "index\t*ID\tset\titem\tdisableChronicle\n\
             Warlord's Conquest\t127\tWarlord's Glory\thgl\t1\n\
             Civerb's Ward\t0\tCiverb's Vestments\tlrg\t\n",
            "",
            SkillsAndClasses::game(GameKind::Warlock),
        );
        let uniques: Vec<(i32, bool)> = tables
            .uniques()
            .iter()
            .map(|unique| (unique.id, unique.chronicle_disabled))
            .collect();
        assert_eq!(uniques, [(29, true), (248, false)]);
        let set_items: Vec<(i32, bool)> = tables
            .set_items()
            .iter()
            .map(|item| (item.id, item.chronicle_disabled))
            .collect();
        assert_eq!(set_items, [(0, false), (127, true)]);
    }

    #[tag(unit)]
    #[test]
    fn ignores_a_unique_with_a_negative_or_absent_identifier() {
        let tables = uniques(
            "index\t*ID\tcode\tlvl req\n\
             Expansion\n\
             Negative\t-3\thax\t5\n",
        );
        for id in [0, 1] {
            assert_eq!(tables.unique(id), None);
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_a_set_item_by_its_identifier() {
        let tables = set_items(
            "index\t*ID\tset\titem\tlvl req\tadd func\n\
             Civerb's Ward\t0\tCiverb's Vestments\tlrg\t9\t1\n\
             Tal Rasha's Lidless Eye\t75\tTal Rasha's Wrappings\toba\t65\t2\n\
             Civerb's Cudgel\t2\tCiverb's Vestments\tgsc\t9\t\n",
        );
        assert_eq!(
            tables.set_item(75),
            Some(&SetItemDef {
                id: 75,
                name_key: "Tal Rasha's Lidless Eye".to_owned(),
                set_key: "Tal Rasha's Wrappings".to_owned(),
                code: "oba".to_owned(),
                level_req: 65,
                add_func: 2,
                chronicle_disabled: false,
            })
        );
        assert_eq!(
            tables
                .set_item(0)
                .map(|item| (item.code.as_str(), item.add_func)),
            Some(("lrg", 1))
        );
        assert_eq!(tables.set_item(2).map(|item| item.add_func), Some(0));
        assert_eq!(tables.set_item(1), None);
    }

    #[tag(unit)]
    #[test]
    fn ignores_a_set_item_with_a_negative_or_absent_identifier() {
        let tables = set_items(
            "index\t*ID\tset\titem\tlvl req\n\
             Expansion\n\
             Negative\t-3\tCiverb's Vestments\tlrg\t9\n",
        );
        for id in [0, 1] {
            assert_eq!(tables.set_item(id), None);
        }
    }

    #[tag(unit)]
    #[test]
    fn the_members_of_a_set_by_identifier() {
        let tables = set_items(
            "index\t*ID\tset\titem\tlvl req\n\
             Tal Rasha's Lidless Eye\t75\tTal Rasha's Wrappings\toba\t65\n\
             Civerb's Ward\t0\tCiverb's Vestments\tlrg\t9\n\
             Tal Rasha's Fine-Spun Cloth\t76\tTal Rasha's Wrappings\tzmb\t53\n\
             Tal Rasha's Adjudication\t74\tTal Rasha's Wrappings\tamu\t67\n",
        );
        let ids = |set_key: &str| -> Vec<i32> {
            tables
                .set_members(set_key)
                .iter()
                .map(|item| item.id)
                .collect()
        };
        assert_eq!(ids("Tal Rasha's Wrappings"), [74, 75, 76]);
        assert_eq!(ids("Civerb's Vestments"), [0]);
        assert_eq!(ids("not a set"), [0; 0]);
    }

    #[tag(unit)]
    #[test]
    fn the_name_of_a_set_or_its_index_if_it_has_none() {
        let tables = UniquesAndSets::parse(
            "",
            "",
            "index\tname\n\
             Civerb's Vestments\tCiverb's Vestments Name\n\
             Expansion\n",
            SkillsAndClasses::game(GameKind::Warlock),
        );
        assert_eq!(
            tables.set_name_key("Civerb's Vestments"),
            "Civerb's Vestments Name"
        );
        assert_eq!(tables.set_name_key("Expansion"), "Expansion");
        assert_eq!(tables.set_name_key("not a set"), "not a set");
    }

    /// Property `code` of parameter `param` and of value `value`.
    fn property(code: &str, param: i32, value: i32) -> Property {
        Property {
            code: code.to_owned(),
            param,
            value,
            max: value,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_bonuses_of_a_whole_set() {
        let tables = UniquesAndSets::parse(
            "",
            "",
            "index\tname\tPCode2a\tPParam2a\tPMin2a\tPMax2a\tPCode2b\tPParam2b\tPMin2b\t\
             PMax2b\tPCode5b\tPParam5b\tPMin5b\tPMax5b\tFCode1\tFParam1\tFMin1\tFMax1\t\
             FCode8\tFParam8\tFMin8\tFMax8\n\
             Set\tSet\tstr\t\t10\t12\tdex/lvl\t5\t\t\tdex\t\t3\t3\tall-stats\t\t2\t4\t\
             state\tfullsetgeneric\t1\t1\n\
             Plain\tPlain\n",
            SkillsAndClasses::game(GameKind::Warlock),
        );
        assert_eq!(
            tables.set_bonuses("Set"),
            Some(&SetBonuses {
                partial: vec![
                    (
                        2,
                        Property {
                            max: 12,
                            ..property("str", 0, 10)
                        }
                    ),
                    (2, property("dex/lvl", 5, 0)),
                    (5, property("dex", 0, 3)),
                ],
                full: vec![
                    Property {
                        max: 4,
                        ..property("all-stats", 0, 2)
                    },
                    property("state", 0, 1)
                ],
            })
        );
        assert_eq!(tables.set_bonuses("Plain"), Some(&SetBonuses::default()));
        assert_eq!(tables.set_bonuses("Unknown"), None);
    }

    #[tag(unit)]
    #[test]
    fn bonuses_of_the_sets_of_the_game() {
        // Isenhart's Armory: +10 strength with 2 items, +10 dexterity with 3
        let isenhart = UniquesAndSets::game(GameKind::Warlock)
            .set_bonuses("Isenhart's Armory")
            .expect("a set");
        assert_eq!(
            isenhart.partial[..2],
            [(2, property("str", 0, 10)), (3, property("dex", 0, 10))]
        );
        // Civerb's Vestments: +15 strength with the full set
        let civerb = UniquesAndSets::game(GameKind::Warlock)
            .set_bonuses("Civerb's Vestments")
            .expect("a set");
        assert_eq!(civerb.full[0], property("str", 0, 15));
        // Trang-Oul's Avatar: +18 to Fire Ball with 2 items, +3 to Fire Mastery with the full
        // set, the skills named by their `skill` in `skills.txt`
        let trang_oul = UniquesAndSets::game(GameKind::Warlock)
            .set_bonuses("Trang-Oul's Avatar")
            .expect("a set");
        assert_eq!(trang_oul.partial[1], (2, property("oskill", 47, 18)));
        assert_eq!(trang_oul.full[6], property("oskill", 61, 3));
    }

    #[tag(unit)]
    #[test]
    fn uniques_of_the_game() {
        let harlequin_crest = UniquesAndSets::game(GameKind::Warlock).unique(248);
        assert_eq!(
            harlequin_crest,
            Some(&UniqueDef {
                id: 248,
                name_key: "Harlequin Crest".to_owned(),
                code: "uap".to_owned(),
                level_req: 62,
                carry_group: None,
                chronicle_disabled: false,
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn sets_of_the_game() {
        let tables = UniquesAndSets::game(GameKind::Warlock);
        assert_eq!(
            tables.set_item(92),
            Some(&SetItemDef {
                id: 92,
                name_key: "M'avina's Icy Clutch".to_owned(),
                set_key: "M'avina's Battle Hymn".to_owned(),
                code: "xtg".to_owned(),
                level_req: 32,
                add_func: 2,
                chronicle_disabled: false,
            })
        );
        let members: Vec<&str> = tables
            .set_members("M'avina's Battle Hymn")
            .iter()
            .map(|item| item.name_key.as_str())
            .collect();
        assert_eq!(
            members,
            [
                "M'avina's True Sight",
                "M'avina's Embrace",
                "M'avina's Icy Clutch",
                "M'avina's Tenet",
                "M'avina's Caster",
            ]
        );
        assert_eq!(tables.set_members("Tal Rasha's Wrappings").len(), 5);
        assert_eq!(
            tables.set_name_key("M'avina's Battle Hymn"),
            "M'avina's Battle Hymn"
        );
        assert_eq!(tables.set_name_key("Expansion"), "Expansion");
    }

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_uniques_and_sets() {
        let expansion = UniquesAndSets::game(GameKind::Expansion);
        let warlock = UniquesAndSets::game(GameKind::Warlock);
        // The Battlebranch: the patch 3.4 lowered its required level in Reign of the Warlock
        let level = |tables: &UniquesAndSets| tables.unique(51).map(|unique| unique.level_req);
        assert_eq!(level(expansion), Some(25));
        assert_eq!(level(warlock), Some(17));
        // Angelical Raiment: +1 to all skills with the full set in Reign of the Warlock only
        let full =
            |tables: &'static UniquesAndSets, set| &tables.set_bonuses(set).expect("a set").full;
        assert!(!full(expansion, "Angelical Raiment").contains(&property("allskills", 0, 1)));
        assert!(full(warlock, "Angelical Raiment").contains(&property("allskills", 0, 1)));
        // the rupture charms of Reign of the Warlock are not in the Expansion
        assert!(expansion.unique(430).is_none());
        assert!(warlock.unique(430).is_some());
    }
}
