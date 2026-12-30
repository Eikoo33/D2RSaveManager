//! Unique items, set items and set names of the game (`uniqueitems.txt`, `setitems.txt`,
//! `sets.txt`).

use std::collections::HashMap;

use crate::game_kind::GameKind;
use crate::per_kind::{PerKind, excel};
use crate::properties::Property;
use crate::properties::columns::{PropertyColumns, numbered_properties, property};
use crate::skills_and_classes::SkillsAndClasses;
use crate::txt_table::TxtTable;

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
    /// Its properties (`prop1` to `prop12`, with their `par`, `min` and `max`), in the order of
    /// the columns. `value` is the `min` of the table.
    pub properties: Vec<Property>,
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
    /// Its properties (`prop1` to `prop9`, with their `par`, `min` and `max`), in the order of
    /// the columns. `value` is the `min` of the table.
    pub properties: Vec<Property>,
    /// Its own set bonuses, in the order of the columns, each with the number of its list, from
    /// 1 to 5: `aprop1a` and `aprop1b` (with their `apar`, `amin` and `amax`) are the list 1.
    /// `add_func` tells when a list counts. The list `n` is the bit `n - 1` of
    /// `Item.set_bonus_mask`.
    pub own_bonuses: Vec<(u8, Property)>,
}

impl SetItemDef {
    /// Its own set bonuses that always count, saved with its ordinary stats: all of them without
    /// `add func`, none otherwise.
    pub fn permanent_bonuses(&self) -> impl Iterator<Item = &Property> {
        let bonuses = self.own_bonuses.iter().filter(|_| self.add_func == 0);
        bonuses.map(|(_, bonus)| bonus)
    }
}

/// What an own set bonus of a set item needs to count.
#[derive(Debug, PartialEq)]
pub enum OwnBonusCondition<'a> {
    /// This number of pieces of its set worn, itself included.
    Pieces(u8),
    /// This other piece of its set worn.
    Piece(&'a SetItemDef),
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

/// A property of a unique or of a set item (`prop1`…).
const ITEM_PROPERTY: PropertyColumns = ["prop", "par", "min", "max"];

/// An own set bonus of a set item (`aprop1a`…).
const OWN_BONUS: PropertyColumns = ["aprop", "apar", "amin", "amax"];

/// A partial bonus of a whole set (`PCode2a`…).
const PARTIAL_BONUS: PropertyColumns = ["PCode", "PParam", "PMin", "PMax"];

/// A full bonus of a whole set (`FCode1`…).
const FULL_BONUS: PropertyColumns = ["FCode", "FParam", "FMin", "FMax"];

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

    /// Parses the texts of `uniqueitems.txt`, `setitems.txt` and `sets.txt`; a skill a
    /// property names is looked up in `skills`.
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
            properties: numbered_properties(table, row, ITEM_PROPERTY, 12, skills),
        });
        let set_items = by_identifier(setitems, |table, row, id| SetItemDef {
            id,
            name_key: table.get(row, "index").to_owned(),
            set_key: table.get(row, "set").to_owned(),
            code: table.get(row, "item").to_owned(),
            level_req: table.get_int(row, "lvl req"),
            add_func: table.get_number(row, "add func"),
            chronicle_disabled: chronicle_disabled(table, row),
            properties: numbered_properties(table, row, ITEM_PROPERTY, 9, skills),
            own_bonuses: (1..=5)
                .flat_map(|list| ["a", "b"].map(|side| (list, format!("{list}{side}"))))
                .filter_map(|(list, suffix)| {
                    property(table, row, OWN_BONUS, &suffix, skills).map(|bonus| (list, bonus))
                })
                .collect(),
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
                let partial = (2..=5)
                    .flat_map(|count| ["a", "b"].map(|side| (count, format!("{count}{side}"))))
                    .filter_map(|(count, suffix)| {
                        property(&table, row, PARTIAL_BONUS, &suffix, skills)
                            .map(|bonus| (count, bonus))
                    })
                    .collect();
                let full = numbered_properties(&table, row, FULL_BONUS, 8, skills);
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

    /// What the list `list` (1 to 5) of the own set bonuses of `item` needs: by `add func` 2,
    /// `list + 1` pieces of its set; by `add func` 1, the `list`-th other piece of its set, in
    /// the order of their identifiers. `None` for a list that never counts.
    pub fn own_bonus_condition(
        &self,
        item: &SetItemDef,
        list: u8,
    ) -> Option<OwnBonusCondition<'_>> {
        match item.add_func {
            1 => self
                .set_members(&item.set_key)
                .into_iter()
                .filter(|member| member.id != item.id)
                .nth(usize::from(list) - 1)
                .map(OwnBonusCondition::Piece),
            2 => Some(OwnBonusCondition::Pieces(list + 1)),
            _ => None,
        }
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
    use std::collections::HashSet;

    use d2r_test_tag::tag;

    use super::{OwnBonusCondition, SetBonuses, SetItemDef, UniqueDef, UniquesAndSets};
    use crate::game_kind::GameKind;
    use crate::per_kind::excel;
    use crate::properties::Property;
    use crate::skills_and_classes::SkillsAndClasses;
    use crate::txt_table::TxtTable;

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
                properties: Vec::new(),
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
    fn an_empty_property_of_a_unique_does_not_hide_the_next_ones() {
        let tables = uniques(
            "index\t*ID\tprop1\tpar1\tmin1\tmax1\tprop2\tpar2\tmin2\tmax2\t\
             prop12\tpar12\tmin12\tmax12\n\
             Charm\t7\tstr\t\t1\t2\t\t\t\t\t*hp\t5\t-10\t-3\n",
        );
        assert_eq!(
            tables.unique(7).expect("a unique").properties,
            [range("str", 0, 1, 2), range("*hp", 5, -10, -3)]
        );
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
                properties: Vec::new(),
                own_bonuses: Vec::new(),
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
    fn reads_the_properties_of_a_set_item() {
        let tables = set_items(
            "index\t*ID\tprop1\tpar1\tmin1\tmax1\tprop2\tpar2\tmin2\tmax2\t\
             prop9\tpar9\tmin9\tmax9\n\
             Boots\t7\tstr\t\t1\t2\t\t\t\t\toskill\tGuided Arrow\t3\t5\n",
        );
        assert_eq!(
            tables.set_item(7).expect("a set item").properties,
            [range("str", 0, 1, 2), range("oskill", 22, 3, 5)]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_own_set_bonus_needs_a_number_of_pieces_or_a_given_piece() {
        let tables = UniquesAndSets::game(GameKind::Warlock);
        let [ward, icon, cudgel] = [0, 1, 2].map(|id| tables.set_item(id).expect("a set item"));
        let condition = |item, list| tables.own_bonus_condition(item, list);
        assert_eq!(condition(icon, 1), Some(OwnBonusCondition::Pieces(2)));
        assert_eq!(condition(icon, 5), Some(OwnBonusCondition::Pieces(6)));
        // Civerb's Vestments has three pieces
        assert_eq!(condition(ward, 1), Some(OwnBonusCondition::Piece(icon)));
        assert_eq!(condition(ward, 2), Some(OwnBonusCondition::Piece(cudgel)));
        assert_eq!(condition(ward, 3), None);
        assert_eq!(condition(cudgel, 1), None);
    }

    #[tag(unit)]
    #[test]
    fn reads_the_own_set_bonuses_of_a_set_item_with_the_number_of_their_list() {
        let tables = set_items(
            "index\t*ID\taprop2a\tapar2a\tamin2a\tamax2a\taprop2b\tapar2b\tamin2b\tamax2b\t\
             aprop5b\tapar5b\tamin5b\tamax5b\n\
             Boots\t7\tstr\t\t1\t2\toskill\tGuided Arrow\t3\t5\tdex\t4\t6\t7\n",
        );
        assert_eq!(
            tables.set_item(7).expect("a set item").own_bonuses,
            [
                (2, range("str", 0, 1, 2)),
                (2, range("oskill", 22, 3, 5)),
                (5, range("dex", 4, 6, 7)),
            ]
        );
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

    /// Property `code` of parameter `param`, from `min` to `max`.
    fn range(code: &str, param: i32, min: i32, max: i32) -> Property {
        Property {
            code: code.to_owned(),
            param,
            value: min,
            max,
        }
    }

    /// Property `code` of parameter `param` and of value `value`.
    fn property(code: &str, param: i32, value: i32) -> Property {
        range(code, param, value, value)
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
                properties: vec![
                    property("allskills", 0, 2),
                    property("hp/lvl", 12, 0),
                    property("mana/lvl", 12, 0),
                    property("mag%", 0, 50),
                    property("red-dmg%", 0, 10),
                    property("str", 0, 2),
                    property("dex", 0, 2),
                    property("vit", 0, 2),
                    property("enr", 0, 2),
                ],
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_range_of_each_property_of_a_unique_of_the_game() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let war_traveler = UniquesAndSets::game(kind).unique(240).expect("a unique");
            assert_eq!(war_traveler.name_key, "Wartraveler");
            assert_eq!(
                war_traveler.properties,
                [
                    range("vit", 0, 10, 10),
                    range("str", 0, 10, 10),
                    range("mag%", 0, 30, 50),
                    range("dur", 0, 30, 30),
                    range("move2", 0, 25, 25),
                    range("ac%", 0, 150, 190),
                    range("dmg-norm", 0, 15, 25),
                    range("thorns", 0, 5, 10),
                    range("stamdrain", 0, 40, 40),
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_parameter_of_a_property_of_a_unique_is_a_number_or_the_skill_it_names() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let properties = |id| {
                &UniquesAndSets::game(kind)
                    .unique(id)
                    .expect("a unique")
                    .properties
            };
            // Widowmaker: +3 to +5 to Guided Arrow, skill 22 of `skills.txt`
            assert_eq!(properties(331)[4], range("oskill", 22, 3, 5));
            // Harlequin Crest: 12 eighths of a point of life per level
            assert_eq!(properties(248)[1], property("hp/lvl", 12, 0));
        }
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
                properties: vec![
                    range("ac", 0, 45, 50),
                    range("dmg-cold", 150, 6, 18),
                    property("half-freeze", 0, 1),
                    property("gold%", 0, 56),
                    property("str", 0, 10),
                    property("dex", 0, 15),
                ],
                own_bonuses: vec![
                    (3, range("dmg-cold", 100, 131, 252)),
                    (4, property("extra-cold", 0, 20)),
                ],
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
    fn the_rows_of_the_game_that_have_a_property() {
        // the uniques, the set items and the set items with an own set bonus
        let counts = |kind| {
            let tables = UniquesAndSets::game(kind);
            let (uniques, set_items) = (tables.uniques(), tables.set_items());
            [
                uniques
                    .iter()
                    .filter(|row| !row.properties.is_empty())
                    .count(),
                set_items
                    .iter()
                    .filter(|row| !row.properties.is_empty())
                    .count(),
                set_items
                    .iter()
                    .filter(|row| !row.own_bonuses.is_empty())
                    .count(),
            ]
        };
        assert_eq!(counts(GameKind::Expansion), [393, 132, 89]);
        assert_eq!(counts(GameKind::Warlock), [423, 140, 97]);
    }

    /// The properties of the uniques and of the set items of the game whose code is not in
    /// `properties.txt` (its text), as `<*ID> <code>`.
    fn unknown_codes(kind: GameKind, properties: &str) -> Vec<String> {
        let table = TxtTable::parse(properties);
        let known: HashSet<&str> = (0..table.size())
            .map(|row| table.get(row, "code"))
            .collect();
        let tables = UniquesAndSets::game(kind);
        let of_uniques = tables.uniques().into_iter().flat_map(|unique| {
            unique
                .properties
                .iter()
                .map(|property| (unique.id, property))
        });
        let of_set_items = tables.set_items().into_iter().flat_map(|item| {
            item.properties
                .iter()
                .chain(item.own_bonuses.iter().map(|(_, bonus)| bonus))
                .map(|property| (item.id, property))
        });
        of_uniques
            .chain(of_set_items)
            .filter(|(_, property)| !known.contains(property.code.as_str()))
            .map(|(id, property)| format!("{id} {}", property.code))
            .collect()
    }

    #[tag(integration)]
    #[test]
    fn the_codes_of_the_game_that_properties_txt_does_not_have_are_kept() {
        // every one of them belongs to a unique
        assert_eq!(
            unknown_codes(GameKind::Expansion, excel!("expansion", "properties")),
            ["22 *enr", "36 *hp", "53 *hp", "214 *charged"]
        );
        assert_eq!(
            unknown_codes(
                GameKind::Warlock,
                excel!("reign-of-the-warlock", "properties")
            ),
            [
                "22 *enr",
                "36 *hp",
                "53 *hp",
                "62 roguesbow-affix1",
                "214 *charged",
                "413 skilltab-war",
                "416 magdam-rand",
                "420 Gethit-skill",
                "421 Gethit-skill",
                "422 Gethit-skill",
                "423 Gethit-skill",
                "424 Gethit-skill",
                "425 Gethit-skill",
                "427 Gelid-Affix1",
                "427 Gelid-Affix2",
                "427 Gelid-Affix3",
                "427 Gelid-Affix4",
                "427 Gelid-Affix5",
                "427 Gelid-Affix6",
                "433 Incendiary-Affix1",
                "433 Incendiary-Affix2",
                "433 Incendiary-Affix3",
                "433 Incendiary-Affix4",
                "433 Incendiary-Affix6",
                "434 Magnetic-Affix1",
                "434 Magnetic-Affix2",
                "434 Magnetic-Affix3",
                "434 Magnetic-Affix4",
                "434 Magnetic-Affix6",
                "435 Virulent-Affix1",
                "435 Virulent-Affix2",
                "435 Virulent-Affix3",
                "435 Virulent-Affix4",
                "435 Virulent-Affix6",
                "436 Breaching-Affix1",
                "436 Breaching-Affix2",
                "436 Breaching-Affix3",
                "436 Breaching-Affix4",
                "436 Breaching-Affix6",
                "437 Mystical-Affix1",
                "437 Mystical-Affix2",
                "437 Mystical-Affix3",
                "437 Mystical-Affix4",
                "437 Mystical-Affix6",
            ]
        );
    }

    /// Checks that every parameter of `table`, in the columns `columns`, is a number or the name
    /// of a skill of the game `kind`.
    fn assert_known_parameters(kind: GameKind, table: &str, columns: &[String]) {
        let skills = SkillsAndClasses::game(kind);
        let table = TxtTable::parse(table);
        let unknown: Vec<(&str, &str)> = (0..table.size())
            .flat_map(|row| columns.iter().map(move |column| (row, column)))
            .map(|(row, column)| (table.get(row, "*ID"), table.get(row, column)))
            .filter(|(_, text)| !text.is_empty() && text.parse::<i32>().is_err())
            .filter(|(_, text)| skills.skill_named(text).is_none())
            .collect();
        assert_eq!(unknown, []);
    }

    #[tag(integration)]
    #[test]
    fn every_skill_name_of_the_game_gives_its_skill() {
        let of_uniques: Vec<String> = (1..=12).map(|n| format!("par{n}")).collect();
        let of_set_items: Vec<String> = (1..=9)
            .map(|n| format!("par{n}"))
            .chain((1..=5).flat_map(|list| ["a", "b"].map(|side| format!("apar{list}{side}"))))
            .collect();
        let of_runewords: Vec<String> = (1..=7).map(|n| format!("T1Param{n}")).collect();
        for (kind, uniqueitems, setitems, runes) in [
            (
                GameKind::Expansion,
                excel!("expansion", "uniqueitems"),
                excel!("expansion", "setitems"),
                excel!("expansion", "runes"),
            ),
            (
                GameKind::Warlock,
                excel!("reign-of-the-warlock", "uniqueitems"),
                excel!("reign-of-the-warlock", "setitems"),
                excel!("reign-of-the-warlock", "runes"),
            ),
        ] {
            assert_known_parameters(kind, uniqueitems, &of_uniques);
            assert_known_parameters(kind, setitems, &of_set_items);
            assert_known_parameters(kind, runes, &of_runewords);
            // Cerebus writes `feral rage` the skill 232, `Feral Rage` in `skills.txt`
            let cerebus = UniquesAndSets::game(kind).unique(310).expect("a unique");
            assert_eq!(cerebus.properties[5], range("skill", 232, 1, 2));
        }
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

    #[tag(unit)]
    #[test]
    fn the_own_bonuses_of_a_set_item_always_count_without_an_add_func_alone() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let permanent = |id| -> Vec<&Property> {
                let item = UniquesAndSets::game(kind).set_item(id).expect("a set item");
                assert!(!item.own_bonuses.is_empty());
                item.permanent_bonuses().collect()
            };
            // Civerb's Cudgel (`aprop1a`) and Trang-Oul's Claws (`aprop3a`)
            assert_eq!(permanent(2), [&range("dmg/lvl", 8, 0, 0)]);
            assert_eq!(permanent(88), [&range("extra-pois", 0, 25, 25)]);
            // `add func` 1, Civerb's Ward, then 2, Civerb's Icon
            assert!(permanent(0).is_empty());
            assert!(permanent(1).is_empty());
        }
    }
}
