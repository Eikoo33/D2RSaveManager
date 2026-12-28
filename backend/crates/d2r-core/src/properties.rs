//! Properties of the game (`properties.txt`): the stats a property code of the other tables
//! (`gems.txt`, `sets.txt`…) gives to an item.

pub(crate) mod columns;
pub mod effects;
pub mod ranges;

use std::collections::HashMap;

use d2r_save::item::ItemStat;
use d2r_save::txt_table::TxtTable;

use crate::codec_tables::CodecTables;
use crate::game_mode::GameKind;
use crate::per_kind::{PerKind, excel};

/// Table of each kind of game, parsed on first use.
static GAME_TABLE: PerKind<Properties> = PerKind::new(
    || Properties::parse(excel!("expansion", "properties")),
    || Properties::parse(excel!("reign-of-the-warlock", "properties")),
);

/// Function of a property whose stat is a value per character level, valued by the
/// parameter of the property (`str/lvl`, `dex/lvl`…).
pub(crate) const PER_LEVEL: i32 = 17;

/// The stats the function `function` of a property gives without naming them in its row: the
/// minimum damage of every hand and of a throw (5, `dmg-min`), their maximum damage (6,
/// `dmg-max`) and the enhanced maximum and minimum damage (7, `dmg%`), as the game stores them
/// in an item; none for the other functions.
fn implied_stats(function: i32) -> &'static [&'static str] {
    match function {
        5 => &["mindamage", "secondary_mindamage", "item_throw_mindamage"],
        6 => &["maxdamage", "secondary_maxdamage", "item_throw_maxdamage"],
        7 => &["item_maxdamage_percent", "item_mindamage_percent"],
        _ => &[],
    }
}

/// Function of a property whose stat is a maximum damage, valued by the maximum of the
/// property (`dmg-fire`, `dmg-norm`…).
const MAX_DAMAGE: i32 = 16;

/// Function of a property that gives levels to a skill tab (`skilltab`): its parameter is the
/// class × 3 + the tab, the layer the item saves is the class × 8 + the tab.
const SKILL_TAB: i32 = 10;

/// Function of a property that gives levels to the skill of its parameter, its layer (`skill`,
/// `oskill`, `aura`).
const SKILL: i32 = 22;

/// Function of a property whose stat takes the `val` of its row as its layer: the class of
/// `item_addclassskills` (`sor`, `war`…), the element of `item_elemskill` (`fireskill`).
const LAYER_FROM_VAL: i32 = 21;

/// Function of a property whose stat is a chance to cast a skill (`gethit-skill`): the skill is
/// the parameter of the property, the chance its value and the level of the skill its maximum.
pub(crate) const CHANCE_TO_CAST: i32 = 11;

/// The functions whose stats [`Properties::stats`] gives as an item saves them, with a value or a
/// range: a plain stat (1, 3), a defense percent (2), a damage (5 to 7, 15, 16), a speed (8), a
/// skill tab (10), a chance to cast a skill (11), a value per level (17), a class (21), a skill
/// (22). A property can have several of them (15 then 16: the two ends of a damage).
pub(crate) const STAT_FUNCTIONS: [i32; 14] = [
    1,
    2,
    3,
    5,
    6,
    7,
    8,
    SKILL_TAB,
    CHANCE_TO_CAST,
    15,
    MAX_DAMAGE,
    PER_LEVEL,
    LAYER_FROM_VAL,
    SKILL,
];

/// A property of a row of a table: its code, its parameter and its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Property {
    /// Code of the property (`code` of `properties.txt`).
    pub code: String,
    /// Its parameter, 0 if empty or not a number (a skill named in `sets.txt`: its
    /// identifier).
    pub param: i32,
    /// Its value: the minimum of the row, equal to its maximum for a fixed value.
    pub value: i32,
    /// The maximum of the row, the value of a maximum damage (function 16: the fire damage of
    /// the Ral rune, 5 to 30), the level of the skill of a chance to cast (function 11).
    pub max: i32,
}

/// A stat of a property code: its function, its name and its value.
struct PropertyStat {
    /// Function (`func<n>`).
    function: i32,
    /// Name of the stat (`stat<n>`).
    stat: String,
    /// Value of the row (`val<n>`), 0 if empty.
    val: i32,
}

impl PropertyStat {
    /// The layer of the stat, as an item saves it, for `property`: the `val` of its row for a
    /// class or an element, the skill tab or the skill of the parameter, the skill × 64 + its
    /// level for a chance to cast, 0 otherwise.
    fn layer(&self, property: &Property) -> i32 {
        let param = property.param;
        match self.function {
            LAYER_FROM_VAL => self.val,
            SKILL_TAB => param / 3 * 8 + param % 3,
            SKILL => param,
            CHANCE_TO_CAST => (param << 6) + property.max,
            _ => 0,
        }
    }
}

/// The stats of each property code.
pub struct Properties {
    /// The function (`func1` to `func7`), the stat name (`stat1` to `stat7`) and the value
    /// (`val1` to `val7`) of each code.
    by_code: HashMap<String, Vec<PropertyStat>>,
}

impl Properties {
    /// Table of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static Properties {
        GAME_TABLE.get(kind)
    }

    /// Parses the text of `properties.txt`.
    pub fn parse(properties: &str) -> Properties {
        let table = TxtTable::parse(properties);
        let by_code = (0..table.size())
            .map(|row| {
                let stats = (1..=7)
                    .map(|n| PropertyStat {
                        function: table.get_int(row, &format!("func{n}")),
                        stat: table.get(row, &format!("stat{n}")).to_owned(),
                        val: table.get_int(row, &format!("val{n}")),
                    })
                    .collect();
                (table.get(row, "code").to_owned(), stats)
            })
            .collect();
        Properties { by_code }
    }

    /// The functions of the property code `code` (`func1` to `func7`, the empty ones left out),
    /// `None` if the code is unknown.
    pub(crate) fn functions(&self, code: &str) -> Option<Vec<i32>> {
        let definitions = self.by_code.get(code)?.iter();
        let functions = definitions.map(|definition| definition.function);
        Some(functions.filter(|&function| function != 0).collect())
    }

    /// The stats `property` gives, their identifiers from `tables`: each stat of its code and
    /// the stats its functions imply (see [`implied_stats`]), valued `param` by the function 17
    /// (a value per character level), `max` by the function 16 (a maximum damage) and `value`
    /// otherwise, on the layer an item saves (see [`PropertyStat::layer`]); none for an
    /// unknown code, a stat without name or unknown.
    pub fn stats(&self, tables: &CodecTables, property: &Property) -> Vec<ItemStat> {
        self.by_code
            .get(&property.code)
            .into_iter()
            .flatten()
            .flat_map(|definition| {
                implied_stats(definition.function)
                    .iter()
                    .copied()
                    .chain([definition.stat.as_str()])
                    .map(move |stat| (definition, stat))
            })
            .filter_map(|(definition, stat)| {
                let id = tables.stat_id(stat)?;
                let value = match definition.function {
                    PER_LEVEL => property.param,
                    MAX_DAMAGE => property.max,
                    _ => property.value,
                };
                let layer = definition.layer(property);
                Some(ItemStat { id, layer, value })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use d2r_save::item::ItemStat;
    use d2r_test_tag::tag;

    use super::{Properties, Property};
    use crate::codec_tables::CodecTables;
    use crate::describe::item_describer::ItemDescriber;
    use crate::game_mode::GameKind;
    use crate::language::Language;

    /// The stats of the property `code` of parameter `param` and of value `value`, by
    /// `properties`.
    fn stats(properties: &Properties, code: &str, param: i32, value: i32) -> Vec<(i32, i32)> {
        let property = Property {
            code: code.to_owned(),
            param,
            value,
            max: value,
        };
        properties
            .stats(CodecTables::game(GameKind::Warlock), &property)
            .into_iter()
            .map(|ItemStat { id, value, .. }| (id, value))
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn a_property_gives_its_stats_with_its_value() {
        let properties = Properties::parse(
            "code\tfunc1\tstat1\tfunc2\tstat2\tfunc3\tstat3\n\
             str\t1\tstrength\t\t\t\t\n\
             all-stats\t1\tstrength\t3\tenergy\t3\tdexterity\n",
        );
        assert_eq!(stats(&properties, "str", 0, 10), [(0, 10)]);
        assert_eq!(
            stats(&properties, "all-stats", 0, 5),
            [(0, 5), (1, 5), (2, 5)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_property_per_level_is_valued_by_its_parameter() {
        let properties = Properties::parse(
            "code\tfunc1\tstat1\n\
             dex/lvl\t17\titem_dexterity_perlevel\n",
        );
        assert_eq!(stats(&properties, "dex/lvl", 6, 0), [(221, 6)]);
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_code_or_stat_gives_nothing() {
        let properties = Properties::parse(
            "code\tfunc1\tstat1\tfunc2\tstat2\n\
             state\t14\t\t\t\n\
             odd\t1\tunknown_stat\t1\tvitality\n",
        );
        assert_eq!(stats(&properties, "nothing", 0, 3), []);
        assert_eq!(stats(&properties, "state", 0, 3), []);
        assert_eq!(stats(&properties, "odd", 0, 3), [(3, 3)]);
    }

    #[tag(unit)]
    #[test]
    fn properties_of_the_game() {
        let game = Properties::game(GameKind::Warlock);
        assert_eq!(stats(game, "str", 0, 10), [(0, 10)]);
        assert_eq!(stats(game, "dex", 0, 10), [(2, 10)]);
        assert_eq!(
            stats(game, "all-stats", 0, 2),
            [(0, 2), (1, 2), (2, 2), (3, 2)]
        );
        assert_eq!(stats(game, "str/lvl", 4, 0), [(220, 4)]);
        assert_eq!(stats(game, "dex/lvl", 4, 0), [(221, 4)]);
    }

    #[tag(unit)]
    #[test]
    fn the_damage_properties_give_the_stats_the_game_gives_them() {
        // the functions 5, 6 and 7 name no stat: the game gives the damage of every hand and
        // of a throw, and the enhanced damage on both bounds
        let game = Properties::game(GameKind::Warlock);
        assert_eq!(stats(game, "dmg-min", 0, 9), [(21, 9), (23, 9), (159, 9)]);
        assert_eq!(stats(game, "dmg-max", 0, 7), [(22, 7), (24, 7), (160, 7)]);
        assert_eq!(stats(game, "dmg%", 0, 50), [(17, 50), (18, 50)]);
    }

    #[tag(unit)]
    #[test]
    fn a_range_of_damage_gives_its_minimum_and_its_maximum() {
        let property = Property {
            code: "dmg-fire".to_owned(),
            param: 0,
            value: 5,
            max: 30,
        };
        let stats: Vec<(i32, i32)> = Properties::game(GameKind::Warlock)
            .stats(CodecTables::game(GameKind::Warlock), &property)
            .into_iter()
            .map(|ItemStat { id, value, .. }| (id, value))
            .collect();
        assert_eq!(stats, [(48, 5), (49, 30)]);
    }

    #[tag(unit)]
    #[test]
    fn a_skill_property_gives_its_stat_with_the_class_the_element_or_the_skill() {
        let stats = |code: &str, param: i32, value: i32| -> Vec<(i32, i32, i32)> {
            let property = Property {
                code: code.to_owned(),
                param,
                value,
                max: value,
            };
            Properties::game(GameKind::Warlock)
                .stats(CodecTables::game(GameKind::Warlock), &property)
                .into_iter()
                .map(|ItemStat { id, layer, value }| (id, layer, value))
                .collect()
        };
        // function 21: the layer is `val1`, the class of `item_addclassskills`, the element
        // of `item_elemskill`
        assert_eq!(stats("ama", 0, 1), [(83, 0, 1)]);
        assert_eq!(stats("sor", 0, 3), [(83, 1, 3)]);
        assert_eq!(stats("war", 0, 2), [(83, 7, 2)]);
        assert_eq!(stats("fireskill", 0, 2), [(126, 1, 2)]);
        // function 22: the layer is the parameter, a skill
        assert_eq!(stats("oskill", 54, 2), [(97, 54, 2)]);
        // the other functions: no layer
        assert_eq!(stats("str", 7, 10), [(0, 0, 10)]);
    }

    #[tag(unit)]
    #[test]
    fn a_skill_tab_with_a_range_gives_its_stat_on_the_layer_the_item_saves() {
        // function 10: the parameter counts three tabs per class, the layer eight: the tab 2 of
        // the Amazon (0), the tab 1 of the Paladin (3), the tab 2 of the Assassin (6)
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            for (param, layer) in [(2, 2), (10, 25), (20, 50)] {
                let property = Property {
                    code: "skilltab".to_owned(),
                    param,
                    value: 1,
                    max: 3,
                };
                let stats = Properties::game(kind).stats(CodecTables::game(kind), &property);
                let expected = ItemStat {
                    id: 188,
                    layer,
                    value: 1,
                };
                assert_eq!(stats, [expected], "{kind:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_chance_to_cast_gives_its_stat_with_the_skill_and_its_level() {
        // Cow King's Leathers complete: 25 % chance to cast level 5 of the skill 42 when struck,
        // the skill in the parameter, the chance in the minimum and the level in the maximum
        let property = Property {
            code: "gethit-skill".to_owned(),
            param: 42,
            value: 25,
            max: 5,
        };
        let layer = 42 * 64 + 5;
        assert_eq!(
            Properties::game(GameKind::Warlock)
                .stats(CodecTables::game(GameKind::Warlock), &property),
            [ItemStat {
                id: 201,
                layer,
                value: 25
            }]
        );
        let text = ItemDescriber::game(GameKind::Warlock)
            .summed_stat_text(201, layer, 25, Language::En)
            .map(|summed| summed.text);
        assert_eq!(
            text.as_deref(),
            Some("25% Chance to cast level 5 Static Field when struck")
        );
    }

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_properties() {
        // the Expansion holds the whole game file, Reign of the Warlock 29 columns: the stats
        // of a property are the same
        let stats = |kind| {
            let property = Property {
                code: "dmg%".to_owned(),
                param: 0,
                value: 50,
                max: 50,
            };
            Properties::game(kind).stats(CodecTables::game(kind), &property)
        };
        assert!(!stats(GameKind::Warlock).is_empty());
        assert_eq!(stats(GameKind::Expansion), stats(GameKind::Warlock));
    }
}
