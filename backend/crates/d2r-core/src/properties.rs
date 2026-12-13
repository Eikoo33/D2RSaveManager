//! Properties of the game (`properties.txt`): the stats a property code of the other tables
//! (`gems.txt`, `sets.txt`…) gives to an item.

use std::collections::HashMap;
use std::sync::LazyLock;

use d2r_save::item::ItemStat;
use d2r_save::txt_table::TxtTable;

use crate::codec_tables::CodecTables;

/// Table of the game, parsed on first use.
static GAME_TABLE: LazyLock<Properties> =
    LazyLock::new(|| Properties::parse(include_str!("../donnees/excel/properties.txt")));

/// Function of a property whose stat is a value per character level, valued by the
/// parameter of the property (`str/lvl`, `dex/lvl`…).
const PER_LEVEL: i32 = 17;

/// A property of a row of a table: its code, its parameter and its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Property {
    /// Code of the property (`code` of `properties.txt`).
    pub code: String,
    /// Its parameter, 0 if empty or not a number.
    pub param: i32,
    /// Its value: the minimum of the row (the tables read give a fixed value, minimum and
    /// maximum alike).
    pub value: i32,
}

/// The stats of each property code.
pub struct Properties {
    /// The function (`func1` to `func7`) and the stat name (`stat1` to `stat7`) of each code.
    by_code: HashMap<String, Vec<(i32, String)>>,
}

impl Properties {
    /// Table of the game, parsed on first use.
    pub fn game() -> &'static Properties {
        &GAME_TABLE
    }

    /// Parses the text of `properties.txt`.
    pub fn parse(properties: &str) -> Properties {
        let table = TxtTable::parse(properties);
        let by_code = (0..table.size())
            .map(|row| {
                let stats = (1..=7)
                    .map(|n| {
                        (
                            table.get_int(row, &format!("func{n}")),
                            table.get(row, &format!("stat{n}")).to_owned(),
                        )
                    })
                    .collect();
                (table.get(row, "code").to_owned(), stats)
            })
            .collect();
        Properties { by_code }
    }

    /// The stats `property` gives, their identifiers from `tables`: each stat of its code,
    /// valued `param` by the function 17 (a value per character level) and `value` otherwise;
    /// none for an unknown code, a stat without name or unknown.
    pub fn stats(&self, tables: &CodecTables, property: &Property) -> Vec<ItemStat> {
        self.by_code
            .get(&property.code)
            .into_iter()
            .flatten()
            .filter_map(|(function, stat)| {
                let id = tables.stat_id(stat)?;
                let value = if *function == PER_LEVEL {
                    property.param
                } else {
                    property.value
                };
                Some(ItemStat {
                    id,
                    layer: 0,
                    value,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use d2r_save::item::ItemStat;

    use super::{Properties, Property};
    use crate::codec_tables::CodecTables;

    /// The stats of the property `code` of parameter `param` and of value `value`, by
    /// `properties`.
    fn stats(properties: &Properties, code: &str, param: i32, value: i32) -> Vec<(i32, i32)> {
        let property = Property {
            code: code.to_owned(),
            param,
            value,
        };
        properties
            .stats(CodecTables::game(), &property)
            .into_iter()
            .map(|ItemStat { id, value, .. }| (id, value))
            .collect()
    }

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

    #[test]
    fn a_property_per_level_is_valued_by_its_parameter() {
        let properties = Properties::parse(
            "code\tfunc1\tstat1\n\
             dex/lvl\t17\titem_dexterity_perlevel\n",
        );
        assert_eq!(stats(&properties, "dex/lvl", 6, 0), [(221, 6)]);
    }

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

    #[test]
    fn properties_of_the_game() {
        let game = Properties::game();
        assert_eq!(stats(game, "str", 0, 10), [(0, 10)]);
        assert_eq!(stats(game, "dex", 0, 10), [(2, 10)]);
        assert_eq!(
            stats(game, "all-stats", 0, 2),
            [(0, 2), (1, 2), (2, 2), (3, 2)]
        );
        assert_eq!(stats(game, "str/lvl", 4, 0), [(220, 4)]);
        assert_eq!(stats(game, "dex/lvl", 4, 0), [(221, 4)]);
    }
}
