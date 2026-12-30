//! Description of the properties a row of `uniqueitems.txt` or of `setitems.txt` gives: the lines
//! of the card of the item, each value the game picks written with its range, each value per
//! character level written with its rule.

use d2r_game_data::language::Language;
use d2r_game_data::properties::{CHANCE_TO_CAST, PER_LEVEL, Property, STAT_FUNCTIONS};

use super::item_describer::ItemDescriber;
use super::span::Span;
use super::stats::{Line, PerLevel, SpanStat, StatKey};

/// The functions of `properties.txt` outside [`STAT_FUNCTIONS`] that a property can have: a skill (12) or a class (36) picked at
/// random, sockets (14), charges (19), indestructible (20), ethereal (23), the monster an item
/// brings back (24).
const OTHER_FUNCTIONS: [i32; 7] = [12, 14, 19, 20, 23, 24, 36];

/// A line describing one or several properties.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowLine {
    /// Text of the game, with the ranges.
    pub text: String,
    /// The range of the line, as its text writes it: its lowest and its highest number. `None`
    /// for a line without range, and for a line that writes two ranges.
    pub range: Option<(i64, i64)>,
}

/// Why a property has no line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WithoutLine {
    /// The game shows nothing for it, on the card of an item either: a durability.
    NoText,
    /// Its function gives no stat with a value or a range: charges, sockets, indestructible,
    /// ethereal, a skill or a class picked at random.
    OtherFunction,
    /// Its code has no row in `properties.txt`: the tables do not tell what it does.
    UnknownCode,
    /// Its row does not tell the value the card shows: the level 0 of a skill cast, whose real
    /// level the game sets on the item, or a function that no item uses.
    UnknownValue,
}

/// Description of a list of properties.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowsDescription {
    /// The lines, in the order of the game.
    pub lines: Vec<RowLine>,
    /// The index of each property without line, in increasing order, and the reason.
    pub without_line: Vec<(usize, WithoutLine)>,
}

impl From<Line> for RowLine {
    fn from(line: Line) -> RowLine {
        RowLine {
            text: line.text,
            range: line.range.map(|range| (range.min, range.max)),
        }
    }
}

/// The stats of a list of properties.
#[derive(Default)]
pub(super) struct RowStats {
    /// The stats of each property, with its index.
    pub(super) given: Vec<(usize, Vec<SpanStat>)>,
    /// The index of each other property and the reason, never [`WithoutLine::NoText`].
    pub(super) without_line: Vec<(usize, WithoutLine)>,
}

impl ItemDescriber<'_> {
    /// Description of `rows`, the properties of one item with their index in its row.
    pub fn describe_rows(
        &self,
        rows: &[(usize, &Property)],
        language: Language,
    ) -> RowsDescription {
        let RowStats {
            given,
            mut without_line,
        } = self.rows_stats(rows);
        let keys: Vec<(usize, Vec<StatKey>)> = given
            .iter()
            .map(|(row, stats)| {
                (
                    *row,
                    stats.iter().map(|stat| (stat.id, stat.layer)).collect(),
                )
            })
            .collect();
        let stats = given.into_iter().flat_map(|(_, stats)| stats).collect();
        let lines = self.lines_as_saved(stats, language);
        let described: Vec<StatKey> = lines.iter().flat_map(|line| line.stats.clone()).collect();
        let silent = keys
            .into_iter()
            .filter(|(_, keys)| !keys.iter().any(|key| described.contains(key)))
            .map(|(row, _)| (row, WithoutLine::NoText));
        without_line.extend(silent);
        without_line.sort_by_key(|&(row, _)| row);
        RowsDescription {
            lines: lines.into_iter().map(RowLine::from).collect(),
            without_line,
        }
    }

    /// The stats of `rows`, the properties of one item with their index in its row.
    pub(super) fn rows_stats(&self, rows: &[(usize, &Property)]) -> RowStats {
        let mut stats = RowStats::default();
        for &(row, property) in rows {
            match self.row_stats(row, property) {
                Ok(given) => stats.given.push((row, given)),
                Err(reason) => stats.without_line.push((row, reason)),
            }
        }
        stats
    }

    /// The lines of `stats`, the values per character level written as their rule, in the order
    /// in which an item saves its stats: the identifier decides between equal priorities.
    pub(super) fn lines_as_saved(&self, mut stats: Vec<SpanStat>, language: Language) -> Vec<Line> {
        stats.sort_by_key(|stat| (stat.id, stat.layer));
        self.described_lines(stats, PerLevel::Rule, language)
    }

    /// The stats of `property`, at the index `row` of its item, with the values it can give them;
    /// the reason why it has no line when they are not known.
    fn row_stats(&self, row: usize, property: &Property) -> Result<Vec<SpanStat>, WithoutLine> {
        let functions = self.properties.functions(&property.code);
        let functions = functions.ok_or(WithoutLine::UnknownCode)?;
        let other = |function| OTHER_FUNCTIONS.contains(function);
        if functions.iter().any(other) {
            return Err(WithoutLine::OtherFunction);
        }
        if !functions
            .iter()
            .all(|function| STAT_FUNCTIONS.contains(function))
        {
            return Err(WithoutLine::UnknownValue);
        }
        let property = with_known_value(functions.first().copied(), property)
            .ok_or(WithoutLine::UnknownValue)?;
        let rolled = self.properties.roll(self.codec, &property).is_some();
        let highest = Property {
            value: if rolled { property.max } else { property.value },
            ..property.clone()
        };
        // the value of a property changes neither its stats nor their layers
        let lowest = self.properties.stats(self.codec, &property).into_iter();
        let highest = self.properties.stats(self.codec, &highest);
        Ok(lowest
            .zip(highest)
            .map(|(lowest, highest)| SpanStat {
                id: lowest.id,
                layer: lowest.layer,
                value: Span {
                    min: lowest.value.into(),
                    max: highest.value.into(),
                },
                rolls: rolled.then_some(row).into_iter().collect(),
            })
            .collect())
    }
}

/// `property`, of first function `function`, as `Properties::stats` reads it, `None` when its row
/// does not tell the value the card shows:
/// - a chance to cast a skill of level 0, whose level the game sets on the item;
/// - a value per level without parameter: it is in the bounds, which must be equal;
/// - a range that goes from a negative value to another one, whose two ends have different texts.
fn with_known_value(function: Option<i32>, property: &Property) -> Option<Property> {
    let Property {
        param, value, max, ..
    } = *property;
    let param = match function {
        Some(CHANCE_TO_CAST) if max <= 0 => return None,
        Some(PER_LEVEL) if param == 0 => (value == max).then_some(value)?,
        _ if value < 0 && max >= 0 => return None,
        _ => param,
    };
    Some(Property {
        param,
        ..property.clone()
    })
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_game_data::properties::Property;
    use d2r_test_tag::tag;

    use super::{RowLine, WithoutLine};
    use crate::describe::item_describer::ItemDescriber;

    /// A property: its code, its parameter, its minimum and its maximum.
    type Row = (&'static str, i32, i32, i32);

    type Described = (Vec<RowLine>, Vec<(usize, WithoutLine)>);

    fn describe(rows: &[Row], language: Language) -> Described {
        let properties: Vec<Property> = rows
            .iter()
            .map(|&(code, param, value, max)| Property {
                code: code.to_owned(),
                param,
                value,
                max,
            })
            .collect();
        let rows: Vec<(usize, &Property)> = properties.iter().enumerate().collect();
        let description = ItemDescriber::game(GameKind::Warlock).describe_rows(&rows, language);
        (description.lines, description.without_line)
    }

    /// The texts of `rows`, which all have a line, in English and in French.
    fn texts(rows: &[Row]) -> [Vec<String>; 2] {
        [En, Fr].map(|language| {
            let (lines, without_line) = describe(rows, language);
            assert_eq!(without_line, []);
            lines.into_iter().map(|line| line.text).collect()
        })
    }

    /// The texts and the ranges of `rows` in English.
    fn ranges(rows: &[Row]) -> Vec<(String, Option<(i64, i64)>)> {
        let (lines, _) = describe(rows, En);
        lines
            .into_iter()
            .map(|line| (line.text, line.range))
            .collect()
    }

    /// The properties of `rows` without line, and why.
    fn without_line(rows: &[Row]) -> Vec<(usize, WithoutLine)> {
        describe(rows, En).1
    }

    #[tag(unit)]
    #[test]
    fn a_fixed_value_is_written_as_on_an_item() {
        assert_eq!(
            texts(&[("str", 0, 15, 15)]),
            [["+15 to Strength"], ["+15 à la Force"]]
        );
        assert_eq!(
            ranges(&[("str", 0, 15, 15)]),
            [("+15 to Strength".to_owned(), None)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_roll_is_written_with_its_range() {
        assert_eq!(
            texts(&[("mag%", 0, 15, 30)]),
            [
                ["(15-30)% Better Chance of Getting Magic Items"],
                ["(15-30)% de chances suppl. d’obtenir des objets magiques"]
            ]
        );
        assert_eq!(ranges(&[("mag%", 0, 15, 30)])[0].1, Some((15, 30)));
    }

    #[tag(unit)]
    #[test]
    fn a_roll_of_enhanced_damage_makes_one_line() {
        assert_eq!(
            texts(&[("dmg%", 0, 150, 200)]),
            [
                ["+(150-200)% Enhanced Damage"],
                ["+(150-200)% de dégâts supplémentaires"]
            ]
        );
        assert_eq!(ranges(&[("dmg%", 0, 150, 200)])[0].1, Some((150, 200)));
    }

    #[tag(unit)]
    #[test]
    fn one_roll_of_every_resistance_makes_one_line() {
        assert_eq!(
            texts(&[("res-all", 0, 30, 50)]),
            [
                ["All Resistances +(30-50)"],
                ["+(30-50) à toutes les résistances"]
            ]
        );
        assert_eq!(ranges(&[("res-all", 0, 30, 50)])[0].1, Some((30, 50)));
    }

    #[tag(unit)]
    #[test]
    fn four_rolls_of_resistances_stay_four_lines() {
        assert_eq!(
            texts(&[
                ("res-fire", 0, 30, 50),
                ("res-ltng", 0, 30, 50),
                ("res-cold", 0, 30, 50),
                ("res-pois", 0, 30, 50),
            ]),
            [
                [
                    "Cold Resist +(30-50)%",
                    "Lightning Resist +(30-50)%",
                    "Fire Resist +(30-50)%",
                    "Poison Resist +(30-50)%"
                ],
                [
                    "Résistance au Froid\u{a0}: +(30-50)%",
                    "Résistance à la Foudre\u{a0}: +(30-50)%",
                    "Résistance au Feu\u{a0}: +(30-50)%",
                    "Résistance au Poison\u{a0}: +(30-50)%"
                ]
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn four_equal_fixed_resistances_make_one_line() {
        assert_eq!(
            texts(&[
                ("res-fire", 0, 10, 10),
                ("res-ltng", 0, 10, 10),
                ("res-cold", 0, 10, 10),
                ("res-pois", 0, 10, 10),
            ]),
            [["All Resistances +10"], ["+10 à toutes les résistances"]]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_fixed_value_added_to_a_member_of_a_roll_breaks_its_group() {
        // "10 to 20" of every resistance, and 5 more against poison
        assert_eq!(
            texts(&[("res-pois", 0, 5, 5), ("res-all", 0, 10, 20)])[0],
            [
                "Cold Resist +(10-20)%",
                "Lightning Resist +(10-20)%",
                "Fire Resist +(10-20)%",
                "Poison Resist +(15-25)%"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_same_property_on_two_rows_is_added_up() {
        assert_eq!(
            texts(&[("thorns", 0, 5, 5), ("thorns", 0, 5, 5)])[0],
            ["Attacker Takes Damage of 10"]
        );
        // two rolls: every member of the group is the sum of the same two rolls
        assert_eq!(
            ranges(&[("res-all", 0, 10, 20), ("res-all", 0, 1, 5)]),
            [("All Resistances +(11-25)".to_owned(), Some((11, 25)))]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_two_ends_of_a_damage_are_no_range() {
        let rows = [
            ("dmg-ltng", 0, 1, 40),
            ("dmg-norm", 0, 3, 3),
            ("dmg-pois", 75, 256, 256),
        ];
        assert_eq!(
            texts(&rows),
            [
                [
                    "+3 damage",
                    "Adds 1-40 lightning damage",
                    "+75 poison damage over 3 seconds"
                ],
                [
                    "+3 pts de dégâts",
                    "Ajoute 1 à 40 pts de dégâts de Foudre",
                    "+75 pts de dégâts de Poison en 3 s"
                ]
            ]
        );
        assert!(ranges(&rows).iter().all(|(_, range)| range.is_none()));
    }

    #[tag(unit)]
    #[test]
    fn a_damage_whose_two_ends_are_rolled_writes_two_ranges_and_carries_none() {
        let rows = [("dmg-min", 0, 5, 10), ("dmg-max", 0, 20, 30)];
        assert_eq!(
            texts(&rows),
            [
                ["Adds (5-10)-(20-30) damage"],
                ["Ajoute (5-10) à (20-30) pts de dégâts"]
            ]
        );
        assert_eq!(ranges(&rows)[0].1, None);
        // equal ranges, but two rolls: the two values can differ
        assert_eq!(
            texts(&[("dmg-min", 0, 5, 10), ("dmg-max", 0, 5, 10)])[0],
            ["Adds (5-10)-(5-10) damage"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_damage_with_one_end_rolled_carries_its_range() {
        for (rows, text, range) in [
            (
                [("ltng-min", 0, 1, 1), ("ltng-max", 0, 12, 15)],
                "Adds 1-(12-15) lightning damage",
                (12, 15),
            ),
            (
                [("ltng-min", 0, 1, 3), ("ltng-max", 0, 12, 12)],
                "Adds (1-3)-12 lightning damage",
                (1, 3),
            ),
        ] {
            assert_eq!(ranges(&rows), [(text.to_owned(), Some(range))]);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_rolled_poison_damage_is_spread_over_its_length() {
        // 128 to 256 over 50 frames of 256ths: 25 to 50, in 2 seconds
        let length = ("pois-len", 0, 50, 50);
        assert_eq!(
            ranges(&[("pois-min", 0, 128, 256), ("pois-max", 0, 512, 512), length]),
            [(
                "Adds (25-50)-100 poison damage over 2 seconds".to_owned(),
                Some((25, 50))
            )]
        );
        assert_eq!(
            ranges(&[("pois-min", 0, 128, 256), ("pois-max", 0, 128, 256), length]),
            [(
                "Adds (25-50)-(25-50) poison damage over 2 seconds".to_owned(),
                None
            )]
        );
        assert_eq!(
            without_line(&[("pois-min", 0, 9, 9), ("pois-max", 0, 9, 9), length]),
            []
        );
    }

    #[tag(unit)]
    #[test]
    fn a_negative_range_keeps_its_signs() {
        assert_eq!(
            texts(&[("res-fire", 0, -90, -70)]),
            [
                ["Fire Resist (-90 – -70)%"],
                ["Résistance au Feu\u{a0}: (-90 – -70)%"]
            ]
        );
        assert_eq!(ranges(&[("res-fire", 0, -90, -70)])[0].1, Some((-90, -70)));
    }

    #[tag(unit)]
    #[test]
    fn the_range_of_a_line_is_the_one_its_text_writes() {
        // the text of a negative reduction says "Increased" and writes no minus
        assert_eq!(
            ranges(&[("red-dmg%", 0, -20, -10)]),
            [(
                "Physical Damage Received Increased by (10-20)%".to_owned(),
                Some((10, 20))
            )]
        );
        // a value in 128ths
        assert_eq!(
            ranges(&[("howl", 0, 32, 64)]),
            [(
                "Hit Causes Monster to Flee +(25-50)%".to_owned(),
                Some((25, 50))
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_text_without_number_is_followed_by_the_range_once_it_goes_over_1() {
        assert_eq!(
            texts(&[("freeze", 0, 2, 4)]),
            [
                ["Freezes target +(2-4)"],
                ["Immobilise l’adversaire +(2-4)"]
            ]
        );
        assert_eq!(texts(&[("freeze", 0, 1, 3)])[0], ["Freezes target +(1-3)"]);
        assert_eq!(texts(&[("freeze", 0, 1, 1)])[0], ["Freezes target"]);
    }

    #[tag(unit)]
    #[test]
    fn a_roll_of_skill_levels_keeps_its_skill_its_tab_or_its_class() {
        // skills 61 and 119, tab 1 of the Paladin
        assert_eq!(
            texts(&[
                ("sor", 0, 1, 3),
                ("skilltab", 10, 1, 2),
                ("skill", 61, 1, 2),
                ("oskill", 61, 3, 5),
                ("aura", 119, 10, 13),
            ])[0],
            [
                "Level (10-13) Sanctuary Aura When Equipped",
                "+(1-2) to Offensive Auras (Paladin Only)",
                "+(1-3) to Sorceress Skill Levels",
                "+(3-5) to Fire Mastery",
                "+(1-2) to Fire Mastery (Sorceress Only)",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_chance_to_cast_a_skill_has_no_line_without_its_level() {
        assert_eq!(
            texts(&[("hit-skill", 44, 5, 3)]),
            [
                ["5% Chance to cast level 3 Frost Nova on striking"],
                ["5% de chances de lancer Nova de givre - niv.\u{a0}3 en touchant"]
            ]
        );
        assert_eq!(
            without_line(&[("hit-skill", 44, 5, 0)]),
            [(0, WithoutLine::UnknownValue)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_value_per_level_is_its_rule() {
        assert_eq!(
            texts(&[
                ("hp/lvl", 10, 0, 0),
                ("att/lvl", 5, 0, 0),
                ("ac/lvl", 16, 0, 0),
                ("dmg%/lvl", 24, 0, 0),
                ("deadly/lvl", 3, 0, 0),
            ]),
            [
                [
                    "+3% Enhanced Maximum Damage Per Level",
                    "+2.5 to Attack Rating Per Level",
                    "+0.375% Deadly Strike Per Level",
                    "+2 Defense Per Level",
                    "+1.25 to Life Per Level",
                ],
                [
                    "Dégâts max. améliorés de +3% par niveau",
                    "+2,5 au score d’attaque par niveau",
                    "+0,375% de chances de coup mortel par niveau",
                    "+2 à la défense par niveau",
                    "+1,25 aux points de vie par niveau",
                ]
            ]
        );
        assert_eq!(ranges(&[("hp/lvl", 10, 0, 0)])[0].1, None);
    }

    #[tag(unit)]
    #[test]
    fn a_value_per_level_without_parameter_is_in_its_equal_bounds() {
        // Griswold's Valor
        assert_eq!(
            texts(&[("abs-cold/lvl", 0, 2, 2)])[0],
            ["+0.25 Absorbs Cold Damage Per Level"]
        );
        // Fortitude, a runeword: the value picked is in eighths
        assert_eq!(
            without_line(&[("hp/lvl", 0, 8, 12)]),
            [(0, WithoutLine::UnknownValue)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_repair_over_time_is_no_value_per_level() {
        assert_eq!(
            texts(&[("rep-dur", 5, 0, 0)])[0],
            ["Repairs 1 durability in 20 seconds"]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_lines_are_in_the_order_of_the_stats_an_item_saves() {
        // equal priorities: by identifier, 108 then 117
        for rows in [
            [("noheal", 0, 1, 1), ("rip", 0, 1, 1)],
            [("rip", 0, 1, 1), ("noheal", 0, 1, 1)],
        ] {
            assert_eq!(
                texts(&rows)[0],
                ["Slain Monsters Rest in Peace", "Prevent Monster Heal"]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn each_property_without_line_gives_its_reason() {
        assert_eq!(
            without_line(&[
                ("sock", 0, 1, 2),
                ("dur", 0, 10, 15),
                ("str", 0, 5, 5),
                ("Gelid-Affix1", 0, 1, 1),
                ("charged", 54, 20, 1),
                ("ac/time", 0, 1, 1),
                ("indestruct", 0, 1, 1),
                ("ethereal", 0, 1, 1),
                ("reanimate", 1, 10, 10),
                ("skill-rand", 3, 36, 60),
                ("randclassskill", 3, 0, 7),
                // no value of one sign, no text of one sign
                ("regen", 0, -5, 5),
            ]),
            [
                (0, WithoutLine::OtherFunction),
                (1, WithoutLine::NoText),
                (3, WithoutLine::UnknownCode),
                (4, WithoutLine::OtherFunction),
                (5, WithoutLine::UnknownValue),
                (6, WithoutLine::OtherFunction),
                (7, WithoutLine::OtherFunction),
                (8, WithoutLine::OtherFunction),
                (9, WithoutLine::OtherFunction),
                (10, WithoutLine::OtherFunction),
                (11, WithoutLine::UnknownValue),
            ]
        );
    }
}
