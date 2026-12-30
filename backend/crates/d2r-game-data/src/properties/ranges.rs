//! Ranges of the variable values of an item: whether a property of a row of `uniqueitems.txt`,
//! `setitems.txt` or `runes.txt` is rolled when the game makes the item, and what the item
//! saves of it.

use d2r_game_data::codec_tables::CodecTables;

use super::{LAYER_FROM_VAL, Properties, Property, SKILL, SKILL_TAB, implied_stats};

/// Function of a property that gives sockets (`sock`).
pub(super) const SOCKETS: i32 = 14;

/// Where an item saves the value of a roll.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Carrier {
    /// A stat of the item.
    Stats {
        /// Identifiers of the stats that can hold the value, each one the item holds having the
        /// same value: a weapon held in both hands saves its damage (`dmg-min`, `dmg-max`) on
        /// the stats of that weapon only. An item made with older tables can hold none.
        ids: Vec<i32>,
        /// Layer of these stats, as the item saves it.
        layer: i32,
    },
    /// The number of sockets of the item, saved apart from its stats.
    Sockets,
}

/// A value the game picks between two bounds when it makes an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roll {
    /// Where the item saves the value picked.
    pub carrier: Carrier,
    /// Lowest value, in the unit of the value saved.
    pub min: i32,
    /// Highest value, the best one, a negative range included (-90 to -70).
    pub max: i32,
}

impl Properties {
    /// The roll of `property`, from the first function of its code; its stats from `tables`.
    /// None when the property gives the same value to every item: equal bounds, or bounds that
    /// mean something else (the two ends of a damage, the chance and the level of a skill cast,
    /// the charges and the level of a skill). None too for a skill or a class picked at random,
    /// for a value per character level (function 17), saved in another unit than the one of the
    /// card, and for a code unknown to `properties.txt`.
    pub fn roll(&self, tables: &CodecTables, property: &Property) -> Option<Roll> {
        if property.value == property.max {
            return None;
        }
        let definition = self.by_code.get(&property.code)?.first()?;
        let carrier = match definition.function {
            // a plain stat, a defense percent, a minimum, maximum or enhanced damage, a speed
            1 | 2 | 5 | 6 | 7 | 8 | SKILL_TAB | LAYER_FROM_VAL | SKILL => Carrier::Stats {
                ids: implied_stats(definition.function)
                    .iter()
                    .copied()
                    .chain([definition.stat.as_str()])
                    .filter_map(|stat| tables.stat_id(stat))
                    .collect(),
                layer: definition.layer(property),
            },
            SOCKETS => Carrier::Sockets,
            _ => return None,
        };
        Some(Roll {
            carrier,
            min: property.value,
            max: property.max,
        })
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_save::txt_table::TxtTable;
    use d2r_test_tag::tag;

    use super::{Carrier, Roll};
    use crate::properties::{Properties, Property};

    /// The roll of the property `code` of parameter `param`, from `min` to `max`, by the
    /// tables of the kind of game `kind`.
    fn roll_of(kind: GameKind, code: &str, param: i32, min: i32, max: i32) -> Option<Roll> {
        let property = Property {
            code: code.to_owned(),
            param,
            value: min,
            max,
        };
        Properties::game(kind).roll(CodecTables::game(kind), &property)
    }

    /// The roll of [`roll_of`], the same in both kinds of game.
    fn roll(code: &str, param: i32, min: i32, max: i32) -> Option<Roll> {
        let warlock = roll_of(GameKind::Warlock, code, param, min, max);
        assert_eq!(roll_of(GameKind::Expansion, code, param, min, max), warlock);
        warlock
    }

    /// A roll from `min` to `max` saved on one of the stats `ids`, on the layer `layer`.
    fn on_stats(ids: &[i32], layer: i32, min: i32, max: i32) -> Option<Roll> {
        let carrier = Carrier::Stats {
            ids: ids.to_vec(),
            layer,
        };
        Some(Roll { carrier, min, max })
    }

    #[tag(unit)]
    #[test]
    fn a_plain_property_whose_bounds_differ_is_a_roll_on_its_stat() {
        // function 1: Nagelring, The Minataur
        assert_eq!(roll("mag%", 0, 15, 30), on_stats(&[80], 0, 15, 30));
        assert_eq!(roll("str", 0, 15, 20), on_stats(&[0], 0, 15, 20));
    }

    #[tag(unit)]
    #[test]
    fn a_roll_repeated_on_several_stats_is_read_on_the_first_one() {
        // functions 1 then 3: The Ward, Annihilus
        assert_eq!(roll("res-all", 0, 30, 50), on_stats(&[39], 0, 30, 50));
        assert_eq!(roll("all-stats", 0, 10, 20), on_stats(&[0], 0, 10, 20));
    }

    #[tag(unit)]
    #[test]
    fn an_enhanced_defense_whose_bounds_differ_is_a_roll() {
        // function 2: Arachnid Mesh
        assert_eq!(roll("ac%", 0, 90, 120), on_stats(&[16], 0, 90, 120));
    }

    #[tag(unit)]
    #[test]
    fn a_roll_of_damage_is_saved_on_the_stats_its_function_implies() {
        // function 7: The Gnasher
        assert_eq!(roll("dmg%", 0, 60, 70), on_stats(&[17, 18], 0, 60, 70));
        // functions 5 and 6: Cliffkiller, a bow, saves the damage of a weapon held in both
        // hands only (23 and 24); a ring saves the three stats
        assert_eq!(
            roll("dmg-min", 0, 5, 10),
            on_stats(&[21, 23, 159], 0, 5, 10)
        );
        assert_eq!(
            roll("dmg-max", 0, 20, 30),
            on_stats(&[22, 24, 160], 0, 20, 30)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_speed_whose_bounds_differ_is_a_roll() {
        // function 8: the three speeds of Gheed's Wager
        assert_eq!(roll("cast1", 0, 10, 20), on_stats(&[105], 0, 10, 20));
        assert_eq!(roll("move1", 0, 10, 20), on_stats(&[96], 0, 10, 20));
        assert_eq!(roll("balance1", 0, 10, 20), on_stats(&[99], 0, 10, 20));
    }

    #[tag(unit)]
    #[test]
    fn a_roll_of_class_skills_is_saved_on_the_layer_of_the_class() {
        // function 21: Eschuta's temper, Alma Negra; no row rolls `fireskill`
        assert_eq!(roll("sor", 0, 1, 3), on_stats(&[83], 1, 1, 3));
        assert_eq!(roll("pal", 0, 1, 2), on_stats(&[83], 3, 1, 2));
        assert_eq!(roll("fireskill", 0, 1, 2), on_stats(&[126], 1, 1, 2));
        // the row of the Warlock has no function in the Expansion
        assert_eq!(
            roll_of(GameKind::Warlock, "war", 0, 1, 2),
            on_stats(&[83], 7, 1, 2)
        );
        assert_eq!(roll_of(GameKind::Expansion, "war", 0, 1, 2), None);
    }

    #[tag(unit)]
    #[test]
    fn a_roll_of_a_skill_or_of_an_aura_is_saved_on_the_layer_of_the_skill() {
        // function 22: Fire Mastery of Tal Rasha's Lidless Eye, Guided Arrow of Widowmaker,
        // Sanctuary of Azurewrath
        assert_eq!(roll("skill", 61, 1, 2), on_stats(&[107], 61, 1, 2));
        assert_eq!(roll("oskill", 22, 3, 5), on_stats(&[97], 22, 3, 5));
        assert_eq!(roll("aura", 119, 10, 13), on_stats(&[151], 119, 10, 13));
    }

    #[tag(unit)]
    #[test]
    fn a_roll_of_a_skill_tab_is_saved_on_the_layer_of_the_class_and_of_the_tab() {
        // function 10: Stoneraven (Amazon), Seraph's Hymn (Paladin), Jadetalon (Assassin); the
        // table counts three tabs per class, the save eight
        assert_eq!(roll("skilltab", 2, 1, 3), on_stats(&[188], 2, 1, 3));
        assert_eq!(roll("skilltab", 11, 1, 2), on_stats(&[188], 26, 1, 2));
        assert_eq!(roll("skilltab", 19, 1, 2), on_stats(&[188], 49, 1, 2));
    }

    #[tag(unit)]
    #[test]
    fn a_roll_of_sockets_is_the_number_of_sockets_of_the_item() {
        // function 14: Crown of Ages; the item saves no stat for it
        let sockets = Roll {
            carrier: Carrier::Sockets,
            min: 1,
            max: 2,
        };
        assert_eq!(roll("sock", 0, 1, 2), Some(sockets));
    }

    #[tag(unit)]
    #[test]
    fn a_property_whose_bounds_are_equal_is_never_a_roll() {
        assert_eq!(roll("str", 0, 10, 10), None);
        assert_eq!(roll("sock", 0, 2, 2), None);
        // a value per level (function 17): Harlequin Crest, its value is the parameter
        assert_eq!(roll("hp/lvl", 12, 0, 0), None);
    }

    #[tag(unit)]
    #[test]
    fn the_two_bounds_of_a_damage_are_no_roll() {
        // function 15, then 16: Hellplague, Rusthandle, Azurewrath, Hellrack
        assert_eq!(roll("dmg-fire", 0, 25, 75), None);
        assert_eq!(roll("dmg-norm", 0, 3, 7), None);
        assert_eq!(roll("dmg-cold", 100, 3, 6), None);
        assert_eq!(roll("dmg-elem", 33, 63, 324), None);
    }

    #[tag(unit)]
    #[test]
    fn the_chance_and_the_level_of_a_skill_cast_are_no_roll() {
        // function 11: Pompe's Wrath, Stormrider
        assert_eq!(roll("hit-skill", 244, 4, 8), None);
        assert_eq!(roll("gethit-skill", 38, 15, 5), None);
    }

    #[tag(unit)]
    #[test]
    fn the_charges_and_the_level_of_a_skill_are_no_roll() {
        // function 19: Spellsteel
        assert_eq!(roll("charged", 54, 20, 1), None);
    }

    #[tag(unit)]
    #[test]
    fn a_skill_or_a_class_picked_at_random_is_no_roll() {
        // function 12: the skills 36 to 60 of Ormus' Robes, whose level is the parameter
        assert_eq!(roll("skill-rand", 3, 36, 60), None);
        // function 36: the class of Hellfire Torch, the Warlock in his game only
        for (kind, last_class) in [(GameKind::Expansion, 6), (GameKind::Warlock, 7)] {
            assert_eq!(roll_of(kind, "randclassskill", 3, 0, last_class), None);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_fixed_property_is_no_roll_whatever_its_bounds() {
        // functions 20, 23 and 24: no row gives them two bounds that differ
        assert_eq!(roll("indestruct", 0, 0, 1), None);
        assert_eq!(roll("ethereal", 0, 0, 1), None);
        assert_eq!(roll("reanimate", 1, 10, 15), None);
    }

    #[tag(unit)]
    #[test]
    fn a_value_per_level_is_no_roll_whatever_its_bounds() {
        // function 17: the runeword Fortitude, the only row of the game with such bounds, and
        // another property of the function
        assert_eq!(roll("hp/lvl", 0, 8, 12), None);
        assert_eq!(roll("str/lvl", 0, 4, 8), None);
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_code_is_no_roll() {
        // Reign of the Warlock: codes of `uniqueitems.txt` without row in `properties.txt`
        for code in [
            "Gethit-skill",
            "*hp",
            "Gelid-Affix1",
            "magdam-rand",
            "skilltab-war",
        ] {
            assert_eq!(roll(code, 0, 1, 2), None, "{code}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_negative_range_keeps_the_order_of_the_table() {
        // the sunder charm Flame Rift: -70 is better than -90
        assert_eq!(roll("res-fire", 0, -90, -70), on_stats(&[39], 0, -90, -70));
    }

    /// What a table of items holds.
    #[derive(Debug, Default, PartialEq)]
    struct Count {
        /// Items: rows with an identifier, runewords.
        items: usize,
        /// Items with at least one roll.
        rolled_items: usize,
        /// Rolls saved on a stat.
        stats: usize,
        /// Rolls of a number of sockets.
        sockets: usize,
        /// Properties whose code is unknown to `properties.txt`.
        unknown: usize,
    }

    /// Classifies the properties of every item of the table `text`, as [`count_rows`]: its rows
    /// with an identifier.
    fn count(kind: GameKind, text: &str, columns: &[[String; 3]]) -> Count {
        let table = TxtTable::parse(text);
        let identified = |&row: &usize| table.get_int_or(row, "*ID", -1) >= 0;
        let rows = (0..table.size()).filter(identified);
        count_rows(kind, &table, rows, columns)
    }

    /// Classifies the properties of the rows `rows` of `table`, whose columns are the names given
    /// by `columns` (code, minimum, maximum). The parameter only names a layer: it is not read.
    fn count_rows(
        kind: GameKind,
        table: &TxtTable,
        rows: impl Iterator<Item = usize>,
        columns: &[[String; 3]],
    ) -> Count {
        let properties = Properties::game(kind);
        let mut count = Count::default();
        for row in rows {
            let mut rolls = 0;
            for [code, min, max] in columns {
                let code = table.get(row, code);
                let known = properties.by_code.contains_key(code);
                count.unknown += usize::from(!code.is_empty() & !known);
                let (min, max) = (table.get_int(row, min), table.get_int(row, max));
                if let Some(roll) = roll_of(kind, code, 0, min, max) {
                    rolls += 1;
                    assert!(roll.min < roll.max, "{code} of the row {row}");
                    match roll.carrier {
                        Carrier::Sockets => count.sockets += 1,
                        Carrier::Stats { ids, .. } => {
                            assert_ne!(ids, [0; 0], "{code} of the row {row}");
                            count.stats += 1;
                        }
                    }
                }
            }
            count.items += 1;
            count.rolled_items += usize::from(rolls > 0);
        }
        count
    }

    /// The columns `<prefix>prop<n>`, `<prefix>min<n>` and `<prefix>max<n>` of each suffix.
    fn columns(prefix: &str, suffixes: impl Iterator<Item = String>) -> Vec<[String; 3]> {
        suffixes
            .map(|n| ["prop", "min", "max"].map(|name| format!("{prefix}{name}{n}")))
            .collect()
    }

    #[tag(integration)]
    #[test]
    fn every_unique_item_is_classified() {
        let columns = columns("", (1..=12).map(|n| n.to_string()));
        assert_eq!(
            count(
                GameKind::Expansion,
                include_str!("../../../d2r-game-data/donnees/excel/expansion/uniqueitems.txt"),
                &columns
            ),
            Count {
                items: 421,
                rolled_items: 323,
                stats: 651,
                sockets: 7,
                unknown: 4,
            }
        );
        assert_eq!(
            count(
                GameKind::Warlock,
                include_str!(
                    "../../../d2r-game-data/donnees/excel/reign-of-the-warlock/uniqueitems.txt"
                ),
                &columns
            ),
            Count {
                items: 433,
                rolled_items: 350,
                stats: 756,
                sockets: 7,
                unknown: 44,
            }
        );
    }

    #[tag(integration)]
    #[test]
    fn every_set_item_is_classified() {
        let expansion = include_str!("../../../d2r-game-data/donnees/excel/expansion/setitems.txt");
        let warlock =
            include_str!("../../../d2r-game-data/donnees/excel/reign-of-the-warlock/setitems.txt");
        let own = columns("", (1..=9).map(|n| n.to_string()));
        assert_eq!(
            count(GameKind::Expansion, expansion, &own),
            Count {
                items: 140,
                rolled_items: 27,
                stats: 37,
                sockets: 3,
                unknown: 0,
            }
        );
        assert_eq!(
            count(GameKind::Warlock, warlock, &own),
            Count {
                items: 140,
                rolled_items: 32,
                stats: 52,
                sockets: 3,
                unknown: 0,
            }
        );
        // the bonuses an item gains with the other items of its set: Civerb's Ward only
        let suffixes = (1..=5).flat_map(|n| ["a", "b"].map(|side| format!("{n}{side}")));
        let bonuses = columns("a", suffixes);
        for (kind, text) in [
            (GameKind::Expansion, expansion),
            (GameKind::Warlock, warlock),
        ] {
            assert_eq!(
                count(kind, text, &bonuses),
                Count {
                    items: 140,
                    rolled_items: 1,
                    stats: 2,
                    sockets: 0,
                    unknown: 0,
                }
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn every_runeword_is_classified() {
        let columns: Vec<[String; 3]> = (1..=7)
            .map(|n| ["Code", "Min", "Max"].map(|name| format!("T1{name}{n}")))
            .collect();
        let count = |kind, text| {
            let table = TxtTable::parse(text);
            count_rows(kind, &table, 0..table.size(), &columns)
        };
        assert_eq!(
            count(
                GameKind::Expansion,
                include_str!("../../../d2r-game-data/donnees/excel/expansion/runes.txt")
            ),
            Count {
                items: 181,
                rolled_items: 62,
                stats: 123,
                sockets: 0,
                unknown: 0,
            }
        );
        assert_eq!(
            count(
                GameKind::Warlock,
                include_str!("../../../d2r-game-data/donnees/excel/reign-of-the-warlock/runes.txt")
            ),
            Count {
                items: 181,
                rolled_items: 67,
                stats: 138,
                sockets: 0,
                unknown: 1,
            }
        );
    }
}
