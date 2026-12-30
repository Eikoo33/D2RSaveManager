//! Properties of an item: each stat described, the stats of a group paired into one line.
//!
//! Stats 56, 159 and 160 (length of the cold, throw damages) have no description function, so they
//! are never marked as consumed. Stat 59, the length of the poison, has none either: the line of
//! the poison damage consumes it. The secondary damages are paired without checking first that
//! one of them is present, which `pair` already does.

use std::cmp::Reverse;

use d2r_game_data::item_stat::ItemStat;
use d2r_game_data::language::Language;

use super::badges::{Badge, BadgeStat};
use super::item_describer::ItemDescriber;
use super::span::Span;
use super::text_format::{Arg, format};

/// Stats described together: minimum, maximum, text of a single value, text of a range.
type Pair = (i32, i32, &'static str, &'static str);

const DAMAGE: &str = "strModMinDamage";
const DAMAGE_RANGE: &str = "strModMinDamageRange";
const PRIMARY_DAMAGE: Pair = (21, 22, DAMAGE, DAMAGE_RANGE);
const SECONDARY_DAMAGE: Pair = (23, 24, DAMAGE, DAMAGE_RANGE);
const ELEMENTAL_DAMAGES: [Pair; 4] = [
    (48, 49, "strModFireDamage", "strModFireDamageRange"),
    (
        50,
        51,
        "strModLightningDamage",
        "strModLightningDamageRange",
    ),
    (52, 53, "strModMagicDamage", "strModMagicDamageRange"),
    (54, 55, "strModColdDamage", "strModColdDamageRange"),
];
const ENHANCED_MAX_DAMAGE: i32 = 17;
const ENHANCED_MIN_DAMAGE: i32 = 18;
const POISON_MIN: i32 = 57;
const POISON_MAX: i32 = 58;
const POISON_LENGTH: i32 = 59;
const FIRE_RESIST: i32 = 39;

/// Identifier and layer of a stat.
pub(super) type StatKey = (i32, i32);

/// How the values per character level are written.
#[derive(Clone, Copy)]
pub(super) enum PerLevel {
    /// Computed for a character of this level.
    At(i32),
    /// As the number each level adds.
    Rule,
}

/// A stat to describe, with the values it can take.
pub(super) struct SpanStat {
    pub(super) id: i32,
    pub(super) layer: i32,
    pub(super) value: Span,
    /// The rows of a table whose rolls give the values, none for a single value.
    pub(super) rolls: Vec<usize>,
}

impl SpanStat {
    /// `stat`, of a single value.
    pub(super) fn fixed(stat: ItemStat) -> SpanStat {
        SpanStat {
            id: stat.id,
            layer: stat.layer,
            value: Span::fixed(stat.value),
            rolls: Vec::new(),
        }
    }

    /// Whether this stat and `other` always have the same value: a single one, or the one of the
    /// same rolls.
    fn always_equals(&self, other: &SpanStat) -> bool {
        (self.value, &self.rolls) == (other.value, &other.rolls)
    }
}

/// A property, its range, its priority, the badge of its stat, if any, and the stats it
/// describes.
pub(super) struct Line {
    pub(super) text: String,
    /// The numbers the text writes for the values of its only roll.
    pub(super) range: Option<Span>,
    priority: i32,
    badge: Option<Badge>,
    pub(super) stats: Vec<StatKey>,
}

/// Lines of properties, by decreasing priority, and the badges of their stats, each tied to its
/// line, in the order of the lines.
pub(super) struct Properties {
    pub(super) lines: Vec<String>,
    pub(super) badges: Vec<Badge>,
    /// The stats each line describes.
    pub(super) stats: Vec<Vec<StatKey>>,
}

/// Lines under construction and stats already described.
#[derive(Default)]
struct Lines {
    lines: Vec<Line>,
    consumed: Vec<i32>,
}

impl Lines {
    /// Adds `text`, which writes the values `shown`, with `priority` and its `badge`, the stats
    /// `ids`, without parameter, being described by it.
    fn add(
        &mut self,
        text: String,
        shown: &[Span],
        priority: i32,
        ids: &[i32],
        badge: Option<Badge>,
    ) {
        self.lines.push(Line {
            text,
            range: only_range(shown),
            priority,
            badge,
            stats: ids.iter().map(|&id| (id, 0)).collect(),
        });
        self.consumed.extend_from_slice(ids);
    }
}

impl ItemDescriber<'_> {
    /// Lines describing `stats` for a character of `character_level`, by decreasing priority.
    pub fn describe_stats(
        &self,
        stats: &[ItemStat],
        character_level: i32,
        language: Language,
    ) -> Vec<String> {
        self.describe_properties(stats, character_level, language)
            .lines
    }

    /// Lines describing `stats` for a character of `character_level`, by decreasing priority,
    /// and the badges of their stats.
    pub(super) fn describe_properties(
        &self,
        stats: &[ItemStat],
        character_level: i32,
        language: Language,
    ) -> Properties {
        let stats = stats.iter().cloned().map(SpanStat::fixed);
        let lines = self.described_lines(stats.collect(), PerLevel::At(character_level), language);
        let mut properties = Properties {
            lines: Vec::with_capacity(lines.len()),
            badges: Vec::new(),
            stats: Vec::with_capacity(lines.len()),
        };
        for (property, line) in lines.into_iter().enumerate() {
            if let Some(badge) = line.badge {
                properties.badges.push(Badge { property, ..badge });
            }
            properties.lines.push(line.text);
            properties.stats.push(line.stats);
        }
        properties
    }

    /// Lines describing `stats`, by decreasing priority, the values per character level written
    /// as `per_level` says.
    pub(super) fn described_lines(
        &self,
        stats: Vec<SpanStat>,
        per_level: PerLevel,
        language: Language,
    ) -> Vec<Line> {
        let poison_length = mean_poison_length(&stats);
        let merged = merge(stats);
        // stats without parameter, each identifier once after the merge
        let simple: Vec<&SpanStat> = merged.iter().filter(|stat| stat.layer == 0).collect();
        let find = |id: i32| simple.iter().copied().find(|stat| stat.id == id);
        let mut lines = Lines::default();

        if let (Some(max), Some(min)) = (find(ENHANCED_MAX_DAMAGE), find(ENHANCED_MIN_DAMAGE))
            && max.always_equals(min)
        {
            let damage = max.value;
            let text = format(self.text("strModEnhancedDamage", language), &[damage.arg()]);
            let priority = self.priority(ENHANCED_MAX_DAMAGE);
            let badge = Badge::new(BadgeStat::EnhancedDamage, damage.min);
            let ids = [ENHANCED_MAX_DAMAGE, ENHANCED_MIN_DAMAGE];
            lines.add(text, &[damage], priority, &ids, Some(badge));
        }
        if find(PRIMARY_DAMAGE.0).is_some() || find(PRIMARY_DAMAGE.1).is_some() {
            lines
                .consumed
                .extend([SECONDARY_DAMAGE.0, SECONDARY_DAMAGE.1]);
            self.pair(&mut lines, &find, PRIMARY_DAMAGE, language);
        } else {
            self.pair(&mut lines, &find, SECONDARY_DAMAGE, language);
        }
        for damage in ELEMENTAL_DAMAGES {
            self.pair(&mut lines, &find, damage, language);
        }
        if let (Some(min), Some(max)) = (find(POISON_MIN), find(POISON_MAX)) {
            let over_length = |stat: &SpanStat| Span {
                min: poison(stat.value.min, poison_length.min),
                max: poison(stat.value.max, poison_length.max),
            };
            let same_rolls = min.rolls == max.rolls;
            let (min, max) = (over_length(min), over_length(max));
            let seconds = poison_length.map(|frames| frames / 25).arg();
            let badge = Badge::new(BadgeStat::PoisonDamage, min.min);
            let (text, shown, badge) = if min == max && same_rolls {
                let text = format(
                    self.text("strModPoisonDamage", language),
                    &[min.arg(), seconds],
                );
                (text, vec![min], badge)
            } else {
                let text = format(
                    self.text("strModPoisonDamageRange", language),
                    &[min.arg(), max.arg(), seconds],
                );
                let highest = Some(max.max);
                (
                    text,
                    vec![min, max],
                    Badge {
                        max: highest,
                        ..badge
                    },
                )
            };
            let priority = self.priority(POISON_MIN);
            let ids = [POISON_MIN, POISON_MAX, POISON_LENGTH];
            lines.add(text, &shown, priority, &ids, Some(badge));
        }
        self.groups(&mut lines, &simple, language);

        // the grouped stats have no parameter: their layer is always 0
        for stat in merged {
            if lines.consumed.contains(&stat.id) {
                continue;
            }
            if let Some(text) = self.stat_text(stat.id, stat.layer, stat.value, per_level, language)
            {
                let badge = self.stat_badge(stat.id, stat.layer, stat.value, language);
                lines.lines.push(Line {
                    text,
                    range: only_range(&[self.shown_values(stat.id, stat.value)]),
                    priority: self.priority(stat.id),
                    badge,
                    stats: vec![(stat.id, stat.layer)],
                });
            }
        }

        // stable sort: lines of equal priority keep their order
        let mut lines = lines.lines;
        lines.sort_by_key(|line| Reverse(line.priority));
        lines
    }

    /// Adds to `lines`, by decreasing priority, a `text` written in place of that of the stat `id`,
    /// known: after the lines of its priority.
    pub(super) fn insert_line(&self, lines: &mut Vec<Line>, text: String, id: i32) {
        let priority = self.priority(id);
        let place = lines.partition_point(|line| line.priority >= priority);
        let line = Line {
            text,
            range: None,
            priority,
            badge: None,
            stats: Vec::new(),
        };
        lines.insert(place, line);
    }

    /// Line of the description groups (all resistances, all attributes): the first member met
    /// in `simple` gives the priority, if all the members have its value.
    fn groups(&self, lines: &mut Lines, simple: &[&SpanStat], language: Language) {
        let mut done = Vec::new();
        for &stat in simple {
            let Some(def) = self.codec.stat(stat.id).filter(|def| def.dgrp > 0) else {
                continue;
            };
            if done.contains(&def.dgrp) {
                continue;
            }
            done.push(def.dgrp);
            let members = self.codec.desc_group(def.dgrp);
            let has_the_value = |&member: &i32| {
                simple
                    .iter()
                    .any(|other| other.id == member && other.always_equals(stat))
            };
            if members.iter().all(has_the_value) {
                let value = stat.value;
                // the two groups of the tables have the same positive and negative texts and the
                // function 19, which always gives a text
                let text = self
                    .describe(
                        def.dgrp_func,
                        &def.dgrp_str_pos,
                        &def.dgrp_str2,
                        0,
                        value,
                        language,
                    )
                    .expect("text of a group");
                // the group of the resistances is the one holding the fire resistance
                let badge = members
                    .contains(&FIRE_RESIST)
                    .then(|| Badge::new(BadgeStat::AllResist, value.min));
                lines.add(text, &[value], def.desc_priority, members, badge);
            }
        }
    }

    /// Line of `pair` if its two stats, given by `find`, are present: single value if always
    /// equal, else range.
    fn pair<'s>(
        &self,
        lines: &mut Lines,
        find: &impl Fn(i32) -> Option<&'s SpanStat>,
        (min_id, max_id, single, range): Pair,
        language: Language,
    ) {
        let (Some(min), Some(max)) = (find(min_id), find(max_id)) else {
            return;
        };
        let (key, shown) = if min.always_equals(max) {
            (single, vec![min.value])
        } else {
            (range, vec![min.value, max.value])
        };
        let args: Vec<Arg> = shown.iter().map(|value| value.arg()).collect();
        let text = format(self.text(key, language), &args);
        lines.add(text, &shown, self.priority(min_id), &[min_id, max_id], None);
    }

    /// Description priority of stat `id`, known.
    fn priority(&self, id: i32) -> i32 {
        self.codec.stat(id).expect("described stat").desc_priority
    }
}

/// The range among the values `shown` by a line, if it is the only one.
fn only_range(shown: &[Span]) -> Option<Span> {
    let mut ranges = shown.iter().filter(|value| value.min != value.max);
    match (ranges.next(), ranges.next()) {
        (Some(&range), None) => Some(range),
        _ => None,
    }
}

/// The lengths, in frames, of the poisons of `stats`, one by source: the item itself, its runeword
/// and each item in its sockets have their own. A length of 0 is left out.
pub(crate) fn poison_lengths(stats: &[ItemStat]) -> Vec<i64> {
    stats
        .iter()
        .filter(|stat| stat.id == POISON_LENGTH && stat.value > 0)
        .map(|stat| i64::from(stat.value))
        .collect()
}

/// The mean of the poison `lengths`, in whole frames, rounded down; `None` without a length.
///
/// Checked in the game between the items of a wearer and between the sockets of one item.
pub(crate) fn mean_length(lengths: &[i64]) -> Option<i64> {
    let count = i64::try_from(lengths.len()).expect("a few sources");
    lengths.iter().sum::<i64>().checked_div(count)
}

/// The mean length, in frames, of the poisons of `stats`, one by source: the mean of their lowest
/// lengths and that of their highest ones, 0 without a length. A length always 0 is left out.
fn mean_poison_length(stats: &[SpanStat]) -> Span {
    let lengths: Vec<Span> = stats
        .iter()
        .filter(|stat| stat.id == POISON_LENGTH && stat.value.max > 0)
        .map(|stat| stat.value)
        .collect();
    let mean = |end: fn(&Span) -> i64| {
        let ends: Vec<i64> = lengths.iter().map(end).collect();
        mean_length(&ends).unwrap_or(0)
    };
    Span {
        min: mean(|length| length.min),
        max: mean(|length| length.max),
    }
}

/// Stats of identical identifier and layer summed, with their rolls, in order of first
/// appearance. The sum of the lengths of a poison means nothing: see [`mean_length`].
fn merge(stats: Vec<SpanStat>) -> Vec<SpanStat> {
    let mut merged: Vec<SpanStat> = Vec::new();
    for stat in stats {
        match merged
            .iter_mut()
            .find(|m| m.id == stat.id && m.layer == stat.layer)
        {
            Some(m) => {
                m.value = m.value.plus(stat.value);
                m.rolls.extend(stat.rolls);
            }
            None => merged.push(stat),
        }
    }
    merged
}

/// Poison damage over `length` frames: `value * length / 256`, rounded half up (adding half
/// of 256 before rounding down).
fn poison(value: i64, length: i64) -> i64 {
    (value * length + 128).div_euclid(256)
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use super::{PerLevel, Span, SpanStat};
    use crate::describe::item_describer::ItemDescriber;

    // itemstatcost.txt
    const STRENGTH: i32 = 0;
    const ENERGY: i32 = 1;
    const DEXTERITY: i32 = 2;
    const VITALITY: i32 = 3;
    const HITPOINTS: i32 = 6;
    const ITEM_MAXDAMAGE_PERCENT: i32 = 17;
    const ITEM_MINDAMAGE_PERCENT: i32 = 18;
    const MINDAMAGE: i32 = 21;
    const MAXDAMAGE: i32 = 22;
    const SECONDARY_MINDAMAGE: i32 = 23;
    const SECONDARY_MAXDAMAGE: i32 = 24;
    const FIRERESIST: i32 = 39;
    const LIGHTRESIST: i32 = 41;
    const COLDRESIST: i32 = 43;
    const POISONRESIST: i32 = 45;
    const FIREMINDAM: i32 = 48;
    const FIREMAXDAM: i32 = 49;
    const LIGHTMINDAM: i32 = 50;
    const LIGHTMAXDAM: i32 = 51;
    const MAGICMINDAM: i32 = 52;
    const MAGICMAXDAM: i32 = 53;
    const COLDMINDAM: i32 = 54;
    const COLDMAXDAM: i32 = 55;
    const POISONMINDAM: i32 = 57;
    const POISONMAXDAM: i32 = 58;
    const POISONLENGTH: i32 = 59;
    const ITEM_SINGLESKILL: i32 = 107;
    const ITEM_RESTINPEACE: i32 = 108;
    const ITEM_PREVENTHEAL: i32 = 117;
    const ITEM_INDESCTRUCTIBLE: i32 = 152;
    const ITEM_SKILLONHIT: i32 = 198;
    const ITEM_RESIST_COLD_PERLEVEL: i32 = 230;

    // skills.txt
    const FIRE_WALL: i32 = 51;
    const BLIZZARD: i32 = 59;
    const FROST_NOVA: i32 = 44;

    /// Properties of the stats `(id, layer, value)`, in English and in French, for a character
    /// of level 50.
    fn lines(stats: &[(i32, i32, i32)]) -> (Vec<String>, Vec<String>) {
        let stats: Vec<ItemStat> = stats
            .iter()
            .map(|&(id, layer, value)| ItemStat { id, layer, value })
            .collect();
        let describer = ItemDescriber::game(GameKind::Warlock);
        (
            describer.describe_stats(&stats, 50, En),
            describer.describe_stats(&stats, 50, Fr),
        )
    }

    fn expected(en: &[&str], fr: &[&str]) -> (Vec<String>, Vec<String>) {
        let owned = |texts: &[&str]| texts.iter().map(|&text| text.to_owned()).collect();
        (owned(en), owned(fr))
    }

    #[tag(unit)]
    #[test]
    fn identical_stats_are_merged_by_id_and_layer_in_order_of_appearance() {
        assert_eq!(
            lines(&[
                (ITEM_SINGLESKILL, BLIZZARD, 1),
                (ITEM_SINGLESKILL, FIRE_WALL, 1),
                (ITEM_SINGLESKILL, BLIZZARD, 2),
            ]),
            expected(
                &[
                    "+3 to Blizzard (Sorceress Only)",
                    "+1 to Fire Wall (Sorceress Only)"
                ],
                &[
                    "+3 à Blizzard (Sorcière uniquement)",
                    "+1 à Mur de Feu (Sorcière uniquement)"
                ],
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn lines_are_sorted_by_decreasing_priority() {
        assert_eq!(
            lines(&[(FIRERESIST, 0, 10), (STRENGTH, 0, 5), (COLDRESIST, 0, 15)]),
            expected(
                &["+5 to Strength", "Cold Resist +15%", "Fire Resist +10%"],
                &[
                    "+5 à la Force",
                    "Résistance au Froid\u{a0}: +15%",
                    "Résistance au Feu\u{a0}: +10%"
                ],
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn equal_priorities_keep_the_order_of_the_stats() {
        assert_eq!(
            lines(&[(ITEM_PREVENTHEAL, 0, 1), (ITEM_RESTINPEACE, 0, 1)]),
            expected(
                &["Prevent Monster Heal", "Slain Monsters Rest in Peace"],
                &[
                    "Empêche les monstres de guérir",
                    "Les monstres tués reposent en paix"
                ],
            )
        );
        assert_eq!(
            lines(&[(ITEM_RESTINPEACE, 0, 1), (ITEM_PREVENTHEAL, 0, 1)]),
            expected(
                &["Slain Monsters Rest in Peace", "Prevent Monster Heal"],
                &[
                    "Les monstres tués reposent en paix",
                    "Empêche les monstres de guérir"
                ],
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_lines_are_ordered_by_the_priorities_of_the_kind_of_game() {
        // "Indestructible" (160) and "10% Chance to cast level 3 Frost Nova on striking": 158
        // in Reign of the Warlock, 160 in the Expansion, where the stats keep their order
        let stats = [
            ItemStat {
                id: ITEM_SKILLONHIT,
                layer: (FROST_NOVA << 6) | 3,
                value: 10,
            },
            ItemStat {
                id: ITEM_INDESCTRUCTIBLE,
                layer: 0,
                value: 1,
            },
        ];
        let lines = |kind| ItemDescriber::game(kind).describe_stats(&stats, 50, En);
        let warlock = lines(GameKind::Warlock);
        assert_eq!(
            warlock,
            [
                "Indestructible",
                "10% Chance to cast level 3 Frost Nova on striking"
            ]
        );
        assert_eq!(
            lines(GameKind::Expansion),
            [warlock[1].clone(), warlock[0].clone()]
        );
    }

    #[tag(unit)]
    #[test]
    fn unknown_stats_and_stats_without_description_have_no_line() {
        assert_eq!(
            lines(&[(9999, 0, 1), (HITPOINTS, 0, 10)]),
            expected(&[], &[])
        );
    }

    #[tag(unit)]
    #[test]
    fn equal_enhanced_damages_make_one_line() {
        assert_eq!(
            lines(&[
                (ITEM_MAXDAMAGE_PERCENT, 0, 150),
                (ITEM_MINDAMAGE_PERCENT, 0, 150)
            ]),
            expected(
                &["+150% Enhanced Damage"],
                &["+150% de dégâts supplémentaires"]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn different_enhanced_damages_stay_apart() {
        assert_eq!(
            lines(&[
                (ITEM_MAXDAMAGE_PERCENT, 0, 150),
                (ITEM_MINDAMAGE_PERCENT, 0, 120)
            ]),
            expected(
                &[
                    "+120% Enhanced Minimum Damage",
                    "+150% Enhanced Maximum Damage"
                ],
                &[
                    "Dégâts min. améliorés de +120%",
                    "Dégâts max. améliorés de +150%"
                ],
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn equal_minimum_and_maximum_damages_make_a_single_value() {
        assert_eq!(
            lines(&[(MINDAMAGE, 0, 5), (MAXDAMAGE, 0, 5)]),
            expected(&["+5 damage"], &["+5 pts de dégâts"])
        );
    }

    #[tag(unit)]
    #[test]
    fn primary_damages_make_a_range_and_hide_the_secondary_ones() {
        assert_eq!(
            lines(&[
                (SECONDARY_MINDAMAGE, 0, 3),
                (MINDAMAGE, 0, 5),
                (SECONDARY_MAXDAMAGE, 0, 7),
                (MAXDAMAGE, 0, 10),
            ]),
            expected(&["Adds 5-10 damage"], &["Ajoute 5 à 10 pts de dégâts"])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_primary_damage_alone_hides_the_secondary_ones() {
        assert_eq!(
            lines(&[(MINDAMAGE, 0, 5), (SECONDARY_MINDAMAGE, 0, 3)]),
            expected(&["+5 to Minimum Damage"], &["+5 aux dégâts min."])
        );
        assert_eq!(
            lines(&[(MAXDAMAGE, 0, 7), (SECONDARY_MAXDAMAGE, 0, 9)]),
            expected(&["+7 to Maximum Damage"], &["+7 aux dégâts max."])
        );
    }

    #[tag(unit)]
    #[test]
    fn secondary_damages_without_primary_ones_make_a_range() {
        assert_eq!(
            lines(&[(SECONDARY_MINDAMAGE, 0, 3), (SECONDARY_MAXDAMAGE, 0, 7)]),
            expected(&["Adds 3-7 damage"], &["Ajoute 3 à 7 pts de dégâts"])
        );
        assert_eq!(
            lines(&[(SECONDARY_MAXDAMAGE, 0, 7)]),
            expected(&["+7 to Maximum Damage"], &["+7 aux dégâts max."])
        );
    }

    #[tag(unit)]
    #[test]
    fn elemental_damages_make_ranges() {
        assert_eq!(
            lines(&[
                (FIREMINDAM, 0, 5),
                (FIREMAXDAM, 0, 10),
                (LIGHTMINDAM, 0, 1),
                (LIGHTMAXDAM, 0, 200),
                (MAGICMINDAM, 0, 6),
                (MAGICMAXDAM, 0, 10),
                (COLDMINDAM, 0, 15),
                (COLDMAXDAM, 0, 45),
            ]),
            expected(
                &[
                    "Adds 6-10 magic damage",
                    "Adds 5-10 fire damage",
                    "Adds 1-200 lightning damage",
                    "Adds 15-45 cold damage"
                ],
                &[
                    "Ajoute 6 à 10 pts de dégâts magiques",
                    "Ajoute 5 à 10 pts de dégâts de Feu",
                    "Ajoute 1 à 200 pts de dégâts de Foudre",
                    "Ajoute 15 à 45 pts de dégâts de Froid"
                ],
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn equal_elemental_damages_make_single_values() {
        assert_eq!(
            lines(&[
                (FIREMINDAM, 0, 5),
                (FIREMAXDAM, 0, 5),
                (COLDMINDAM, 0, 7),
                (COLDMAXDAM, 0, 7),
                (LIGHTMINDAM, 0, 3),
                (LIGHTMAXDAM, 0, 3),
                (MAGICMINDAM, 0, 2),
                (MAGICMAXDAM, 0, 2),
            ]),
            expected(
                &[
                    "+2 magic damage",
                    "+5 fire damage",
                    "+3 lightning damage",
                    "+7 cold damage"
                ],
                &[
                    "+2 pts de dégâts magiques",
                    "+5 pts de dégâts de Feu",
                    "+3 pts de dégâts de Foudre",
                    "+7 pts de dégâts de Froid"
                ],
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_elemental_damage_alone_is_described_alone() {
        assert_eq!(
            lines(&[(FIREMINDAM, 0, 5)]),
            expected(
                &["+5 to Minimum Fire Damage"],
                &["+5 aux dégâts de Feu min."]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn poison_damages_are_spread_over_their_length() {
        // 51 * 125 / 256 = 24.9 rounds to 25, over 125 / 25 = 5 seconds
        assert_eq!(
            lines(&[
                (POISONMINDAM, 0, 51),
                (POISONMAXDAM, 0, 51),
                (POISONLENGTH, 0, 125)
            ]),
            expected(
                &["+25 poison damage over 5 seconds"],
                &["+25 pts de dégâts de Poison en 5 s"]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn poison_damages_make_a_range_rounded_half_up() {
        // 1 * 128 / 256 = 0.5 rounds to 1, 3 * 128 / 256 = 1.5 rounds to 2: half up
        assert_eq!(
            lines(&[
                (POISONMINDAM, 0, 1),
                (POISONMAXDAM, 0, 3),
                (POISONLENGTH, 0, 128)
            ]),
            expected(
                &["Adds 1-2 poison damage over 5 seconds"],
                &["Ajoute 1 à 2 pts de dégâts de Poison en 5 s"]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_poison_damage_alone_is_described_alone() {
        assert_eq!(
            lines(&[(POISONMINDAM, 0, 51), (POISONLENGTH, 0, 125)]),
            expected(
                &["+51 to Minimum Poison Damage"],
                &["+51 au min. de dégâts de Poison"]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn equal_members_of_a_group_make_one_line() {
        assert_eq!(
            lines(&[
                (FIRERESIST, 0, 10),
                (LIGHTRESIST, 0, 10),
                (COLDRESIST, 0, 10),
                (POISONRESIST, 0, 10),
            ]),
            expected(&["All Resistances +10"], &["+10 à toutes les résistances"])
        );
        assert_eq!(
            lines(&[
                (FIRERESIST, 0, 10),
                (STRENGTH, 0, 5),
                (LIGHTRESIST, 0, 10),
                (ENERGY, 0, 5),
                (COLDRESIST, 0, 10),
                (DEXTERITY, 0, 5),
                (POISONRESIST, 0, 10),
                (VITALITY, 0, 5),
            ]),
            expected(
                &["+5 to all Attributes", "All Resistances +10"],
                &[
                    "+5 à toutes les caractéristiques",
                    "+10 à toutes les résistances"
                ],
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn different_members_of_a_group_stay_apart() {
        assert_eq!(
            lines(&[
                (FIRERESIST, 0, 10),
                (LIGHTRESIST, 0, 10),
                (COLDRESIST, 0, 10),
                (POISONRESIST, 0, 9),
            ]),
            expected(
                &[
                    "Cold Resist +10%",
                    "Lightning Resist +10%",
                    "Fire Resist +10%",
                    "Poison Resist +9%"
                ],
                &[
                    "Résistance au Froid\u{a0}: +10%",
                    "Résistance à la Foudre\u{a0}: +10%",
                    "Résistance au Feu\u{a0}: +10%",
                    "Résistance au Poison\u{a0}: +9%"
                ],
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_group_takes_the_priority_of_its_first_member() {
        let resists = |first, second| {
            lines(&[
                (first, 0, 10),
                (second, 0, 10),
                (LIGHTRESIST, 0, 10),
                (POISONRESIST, 0, 10),
                // priority 39, between cold resist (40) and fire resist (36)
                (ITEM_RESIST_COLD_PERLEVEL, 0, 8),
            ])
        };
        let group = ("All Resistances +10", "+10 à toutes les résistances");
        let per_level = (
            "Cold Resist +50% (Based on Character Level)",
            "Résistance au Froid\u{a0}: +50% (Selon niv. du perso.)",
        );
        assert_eq!(
            resists(COLDRESIST, FIRERESIST),
            expected(&[group.0, per_level.0], &[group.1, per_level.1])
        );
        assert_eq!(
            resists(FIRERESIST, COLDRESIST),
            expected(&[per_level.0, group.0], &[per_level.1, group.1])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_line_written_in_place_of_a_stat_comes_after_those_of_its_priority() {
        let describer = ItemDescriber::game(GameKind::Warlock);
        let fixed = |id, layer, value| SpanStat::fixed(ItemStat { id, layer, value });
        let stats = vec![fixed(ITEM_SINGLESKILL, FIRE_WALL, 1), fixed(STRENGTH, 0, 5)];
        let mut lines = describer.described_lines(stats, PerLevel::Rule, En);
        describer.insert_line(&mut lines, "a random skill".to_owned(), ITEM_SINGLESKILL);
        let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "+1 to Fire Wall (Sorceress Only)",
                "a random skill",
                "+5 to Strength"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn ranges_of_poison_add_up_over_the_mean_of_the_lengths_of_their_sources() {
        let describer = ItemDescriber::game(GameKind::Warlock);
        let rolled = |id, (min, max), row| SpanStat {
            id,
            layer: 0,
            value: Span { min, max },
            rolls: vec![row],
        };
        let fixed = |id, value| {
            SpanStat::fixed(ItemStat {
                id,
                layer: 0,
                value,
            })
        };
        let poisons = |length| {
            vec![
                rolled(POISONMINDAM, (128, 256), 0),
                rolled(POISONMAXDAM, (128, 256), 0),
                length,
                fixed(POISONMINDAM, 128),
                fixed(POISONMAXDAM, 128),
                fixed(POISONLENGTH, 151),
                // a source without a length does not count in the mean
                fixed(POISONLENGTH, 0),
            ]
        };
        let cases = [
            // the mean is 100.5, 100 in whole frames: 256 * 100 / 256 and 384 * 100 / 256
            (
                fixed(POISONLENGTH, 50),
                "+(100-150) poison damage over 4 seconds",
            ),
            // the means are 100 and 125 frames: 384 * 125 / 256 = 187.5
            (
                rolled(POISONLENGTH, (50, 100), 1),
                "+(100-188) poison damage over (4-5) seconds",
            ),
        ];
        for (length, text) in cases {
            let lines = describer.described_lines(poisons(length), PerLevel::Rule, En);
            let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
            assert_eq!(texts, [text]);
        }
    }
}
