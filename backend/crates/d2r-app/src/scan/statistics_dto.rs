//! Statistics of a character and of its mercenary, as the API answers them: the base values
//! and the values with the active items (`d2r_core::statistics`), and the detail of these
//! values by source.

use d2r_core::codec_tables::CodecTables;
use d2r_core::game_mode::GameKind;
use d2r_core::statistics::advanced::AdvancedLine;
use d2r_core::statistics::damage::{Damage, DamageKind as CoreDamageKind, DamagePart};
use d2r_core::statistics::defense::MercenaryDefense as CoreDefense;
use d2r_core::statistics::{
    Breakdown, CharacterStatistics, Contribution, Detail, Elements as CoreElements,
    MercenaryStatistics, Source, StatValues as CoreValues,
};
use serde::Serialize;

/// A value for each element of the resistances.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Elements<T> {
    /// Fire.
    pub fire: T,
    /// Cold.
    pub cold: T,
    /// Lightning.
    pub lightning: T,
    /// Poison.
    pub poison: T,
}

impl<T> From<CoreElements<T>> for Elements<T> {
    fn from(elements: CoreElements<T>) -> Self {
        Elements {
            fire: elements.fire,
            cold: elements.cold,
            lightning: elements.lightning,
            poison: elements.poison,
        }
    }
}

/// The statistics of a wearer; `vitality`, `energy`, `mana` and `stamina` are null for a
/// mercenary.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatValues {
    /// Strength.
    pub strength: i64,
    /// Dexterity.
    pub dexterity: i64,
    /// Vitality.
    pub vitality: Option<i64>,
    /// Energy.
    pub energy: Option<i64>,
    /// Maximum life.
    pub life: i64,
    /// Maximum mana.
    pub mana: Option<i64>,
    /// Maximum stamina.
    pub stamina: Option<i64>,
    /// Resistances in Normal, Nightmare and Hell, capped.
    pub resistances: Elements<[i32; 3]>,
    /// Maximum resistances.
    pub max_resistances: Elements<i64>,
    /// Increased attack speed, in percent.
    pub attack_speed: i64,
    /// Faster cast rate, in percent.
    pub cast_rate: i64,
    /// Faster hit recovery, in percent.
    pub hit_recovery: i64,
    /// Faster run/walk, in percent.
    pub run_walk: i64,
    /// Faster block rate, in percent.
    pub block_rate: i64,
    /// Magic find, in percent.
    pub magic_find: i64,
    /// Gold find, in percent.
    pub gold_find: i64,
    /// Damage reduced, in points.
    pub damage_reduced: i64,
    /// Damage reduced, in percent.
    pub damage_reduced_percent: i64,
    /// Magic damage reduced, in points.
    pub magic_damage_reduced: i64,
}

impl From<CoreValues> for StatValues {
    fn from(values: CoreValues) -> Self {
        StatValues {
            strength: values.strength,
            dexterity: values.dexterity,
            vitality: values.vitality,
            energy: values.energy,
            life: values.life,
            mana: values.mana,
            stamina: values.stamina,
            resistances: values.resistances.into(),
            max_resistances: values.max_resistances.into(),
            attack_speed: values.attack_speed,
            cast_rate: values.cast_rate,
            hit_recovery: values.hit_recovery,
            run_walk: values.run_walk,
            block_rate: values.block_rate,
            magic_find: values.magic_find,
            gold_find: values.gold_find,
            damage_reduced: values.damage_reduced,
            damage_reduced_percent: values.damage_reduced_percent,
            magic_damage_reduced: values.magic_damage_reduced,
        }
    }
}

/// The kind of a source of a statistic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    /// The base value, without the items.
    Base,
    /// The resistances of the scrolls of Anya's quest the character read.
    Quest,
    /// An active item: its own stats, its runeword and its socketed items.
    Item,
    /// The own set bonuses of an active set item.
    OwnSetBonus,
    /// The bonuses of a whole set.
    SetBonus,
    /// The percent bonuses of the maximum life or mana, or the enhanced damage of the items
    /// other than the weapon.
    Percent,
    /// The damage the strength gives with the weapon.
    Strength,
    /// The damage the dexterity gives with the weapon, or what the dexterity of the items
    /// adds to the defense of a mercenary.
    Dexterity,
    /// The difference the rounding makes.
    Rounding,
    /// The penalty of the difficulty of a resistance.
    Penalty,
    /// The bound of a resistance.
    Cap,
}

/// A part of a statistic: what a source gives to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceLine {
    /// The kind of the source.
    pub kind: SourceKind,
    /// The name of the item (`item`, `ownSetBonus`) or of the set (`setBonus`), in the item
    /// language; null otherwise.
    pub name: Option<String>,
    /// The id (`ItemRecord.id`) of the item (`item`, `ownSetBonus`); null otherwise.
    pub item_id: Option<String>,
    /// The number of active pieces of the set (`setBonus` only); null otherwise.
    pub pieces: Option<usize>,
    /// The part, the lines of a statistic adding up to its value.
    pub value: i64,
}

/// A source named: its kind, the name of its item or of its set, the id of its item and the
/// number of active pieces of its set.
pub(crate) struct NamedSource {
    /// The kind of the source.
    pub(crate) kind: SourceKind,
    /// The name of its item (`item`, `ownSetBonus`) or of its set (`setBonus`).
    pub(crate) name: Option<String>,
    /// The id (`ItemRecord.id`) of its item (`item`, `ownSetBonus`).
    pub(crate) item_id: Option<String>,
    /// The number of active pieces of its set (`setBonus`).
    pub(crate) pieces: Option<usize>,
}

/// The names of the sources of a breakdown, in the item language.
pub struct SourceNames<'a> {
    /// Name of the item at an index in the items of the wearer.
    pub item: &'a dyn Fn(usize) -> String,
    /// Id (`ItemRecord.id`) of the item at an index in the items of the wearer.
    pub item_id: &'a dyn Fn(usize) -> String,
    /// Name of a set (index in `sets.txt`).
    pub set: &'a dyn Fn(&str) -> String,
}

/// The parts of each statistic of a wearer with its items (the fields of [`StatValues`] but
/// the maximum resistances); a statistic that is null has no part.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatBreakdown {
    /// Strength.
    pub strength: Vec<SourceLine>,
    /// Dexterity.
    pub dexterity: Vec<SourceLine>,
    /// Vitality.
    pub vitality: Vec<SourceLine>,
    /// Energy.
    pub energy: Vec<SourceLine>,
    /// Maximum life.
    pub life: Vec<SourceLine>,
    /// Maximum mana.
    pub mana: Vec<SourceLine>,
    /// Maximum stamina.
    pub stamina: Vec<SourceLine>,
    /// Resistances in Normal, Nightmare and Hell.
    pub resistances: Elements<[Vec<SourceLine>; 3]>,
    /// Increased attack speed.
    pub attack_speed: Vec<SourceLine>,
    /// Faster cast rate.
    pub cast_rate: Vec<SourceLine>,
    /// Faster hit recovery.
    pub hit_recovery: Vec<SourceLine>,
    /// Faster run/walk.
    pub run_walk: Vec<SourceLine>,
    /// Faster block rate.
    pub block_rate: Vec<SourceLine>,
    /// Magic find.
    pub magic_find: Vec<SourceLine>,
    /// Gold find.
    pub gold_find: Vec<SourceLine>,
    /// Damage reduced.
    pub damage_reduced: Vec<SourceLine>,
    /// Damage reduced, in percent.
    pub damage_reduced_percent: Vec<SourceLine>,
    /// Magic damage reduced.
    pub magic_damage_reduced: Vec<SourceLine>,
}

impl StatBreakdown {
    /// The breakdown of the API, its sources named by `names`.
    pub fn new(breakdown: Breakdown, names: &SourceNames<'_>) -> Self {
        let lines = |detail: Detail| names.lines(detail);
        let optional = |detail: Option<Detail>| detail.map(lines).unwrap_or_default();
        StatBreakdown {
            strength: lines(breakdown.strength),
            dexterity: lines(breakdown.dexterity),
            vitality: optional(breakdown.vitality),
            energy: optional(breakdown.energy),
            life: lines(breakdown.life),
            mana: optional(breakdown.mana),
            stamina: optional(breakdown.stamina),
            resistances: Elements::from(
                breakdown
                    .resistances
                    .map(|difficulties| difficulties.map(lines)),
            ),
            attack_speed: lines(breakdown.attack_speed),
            cast_rate: lines(breakdown.cast_rate),
            hit_recovery: lines(breakdown.hit_recovery),
            run_walk: lines(breakdown.run_walk),
            block_rate: lines(breakdown.block_rate),
            magic_find: lines(breakdown.magic_find),
            gold_find: lines(breakdown.gold_find),
            damage_reduced: lines(breakdown.damage_reduced),
            damage_reduced_percent: lines(breakdown.damage_reduced_percent),
            magic_damage_reduced: lines(breakdown.magic_damage_reduced),
        }
    }
}

impl SourceNames<'_> {
    /// The lines of the parts of a statistic.
    pub(crate) fn lines(&self, detail: Detail) -> Vec<SourceLine> {
        detail
            .into_iter()
            .map(|Contribution { source, value }| {
                let NamedSource {
                    kind,
                    name,
                    item_id,
                    pieces,
                } = self.name(source);
                SourceLine {
                    kind,
                    name,
                    item_id,
                    pieces,
                    value,
                }
            })
            .collect()
    }

    /// `source` named: its kind, the name and the id of its item or the name of its set and
    /// the number of its active pieces.
    pub(crate) fn name(&self, source: Source) -> NamedSource {
        let item = |kind, index| NamedSource {
            kind,
            name: Some((self.item)(index)),
            item_id: Some((self.item_id)(index)),
            pieces: None,
        };
        let unnamed = |kind| NamedSource {
            kind,
            name: None,
            item_id: None,
            pieces: None,
        };
        match source {
            Source::Base => unnamed(SourceKind::Base),
            Source::Quest => unnamed(SourceKind::Quest),
            Source::Item { index } => item(SourceKind::Item, index),
            Source::OwnSetBonus { index } => item(SourceKind::OwnSetBonus, index),
            Source::SetBonus { set_key, pieces } => NamedSource {
                kind: SourceKind::SetBonus,
                name: Some((self.set)(&set_key)),
                item_id: None,
                pieces: Some(pieces),
            },
            Source::Percent => unnamed(SourceKind::Percent),
            Source::Strength => unnamed(SourceKind::Strength),
            Source::Dexterity => unnamed(SourceKind::Dexterity),
            Source::Rounding => unnamed(SourceKind::Rounding),
            Source::Penalty => unnamed(SourceKind::Penalty),
            Source::Cap => unnamed(SourceKind::Cap),
        }
    }
}

/// A damage of the mercenary of a character, of a kind.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DamageLine {
    /// The kind of the damage.
    pub kind: DamageKind,
    /// The minimum.
    pub min: i64,
    /// The maximum.
    pub max: i64,
    /// The length of a poison damage, in seconds; null for the other kinds.
    pub seconds: Option<i64>,
    /// The parts of the damage, adding up to its minimum and to its maximum.
    pub sources: Vec<DamageSourceLine>,
}

/// The kind of a damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DamageKind {
    /// Physical damage.
    Physical,
    /// Fire damage.
    Fire,
    /// Cold damage.
    Cold,
    /// Lightning damage.
    Lightning,
    /// Poison damage, in total over its length.
    Poison,
    /// Magic damage.
    Magic,
}

/// A part of a damage: what a source gives to its minimum and its maximum.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageSourceLine {
    /// The kind of the source.
    pub kind: SourceKind,
    /// The name of the item (`item`, `ownSetBonus`) or of the set (`setBonus`), in the item
    /// language; null otherwise.
    pub name: Option<String>,
    /// The id (`ItemRecord.id`) of the item (`item`, `ownSetBonus`); null otherwise.
    pub item_id: Option<String>,
    /// The number of active pieces of the set (`setBonus` only); null otherwise.
    pub pieces: Option<usize>,
    /// The part of the minimum.
    pub min: i64,
    /// The part of the maximum.
    pub max: i64,
}

impl DamageLine {
    /// The damage of the API, its sources named by `names`.
    pub fn new(damage: Damage, names: &SourceNames<'_>) -> Self {
        DamageLine {
            kind: match damage.kind {
                CoreDamageKind::Physical => DamageKind::Physical,
                CoreDamageKind::Fire => DamageKind::Fire,
                CoreDamageKind::Cold => DamageKind::Cold,
                CoreDamageKind::Lightning => DamageKind::Lightning,
                CoreDamageKind::Poison => DamageKind::Poison,
                CoreDamageKind::Magic => DamageKind::Magic,
            },
            min: damage.min,
            max: damage.max,
            seconds: damage.seconds,
            sources: damage
                .detail
                .into_iter()
                .map(|DamagePart { source, min, max }| {
                    let NamedSource {
                        kind,
                        name,
                        item_id,
                        pieces,
                    } = names.name(source);
                    DamageSourceLine {
                        kind,
                        name,
                        item_id,
                        pieces,
                        min,
                        max,
                    }
                })
                .collect(),
        }
    }
}

/// A line of the advanced statistics of a wearer, as the Advanced Stats screen of the game
/// shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedStatLine {
    /// The name of the statistic (`Stat` of `itemstatcost.txt`).
    pub stat: &'static str,
    /// The parameter of the statistic (the skill of an aura...), 0 without one: `stat` and
    /// `layer` identify the line.
    pub layer: i32,
    /// The text of the game, in the item language.
    pub text: String,
    /// The value of the line, in the unit of its text.
    pub value: i64,
    /// Whether the text shows a number; when false, `value` is not shown.
    pub numbered: bool,
    /// The parts of the value, adding up to it.
    pub sources: Vec<SourceLine>,
}

/// The description function (`descfunc` of `itemstatcost.txt`) that shows a value in 128ths as a
/// percentage, that of the monsters that flee (`item_howl`).
const PERCENT_OF_128THS: i32 = 5;

impl AdvancedStatLine {
    /// The line of the API, its sources named by `names`, with the tables of the kind of game
    /// `kind`.
    pub fn new(kind: GameKind, line: AdvancedLine, names: &SourceNames<'_>) -> Self {
        let in_128ths = CodecTables::game(kind)
            .stat(line.stat_id)
            .is_some_and(|stat| stat.desc_func == PERCENT_OF_128THS);
        let (value, detail) = if in_128ths {
            in_percent(line.value, line.detail)
        } else {
            (line.value, line.detail)
        };
        AdvancedStatLine {
            stat: line.stat,
            layer: line.layer,
            text: line.text,
            value,
            numbered: line.numbered,
            sources: names.lines(detail),
        }
    }
}

/// The value and the parts of a line in 128ths, `value` and `detail`, in percent as the text of
/// the game shows it: each number rounded toward 0, then the difference as a rounding part, the
/// parts at 0 left out.
fn in_percent(value: i64, detail: Detail) -> (i64, Detail) {
    let percent = |value: i64| value * 100 / 128;
    let value = percent(value);
    let mut parts: Detail = detail
        .into_iter()
        .map(|part| Contribution {
            value: percent(part.value),
            ..part
        })
        .collect();
    let sum: i64 = parts.iter().map(|part| part.value).sum();
    parts.push(Contribution {
        source: Source::Rounding,
        value: value - sum,
    });
    parts.retain(|part| part.value != 0);
    (value, parts)
}

/// The statistics of a character.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterStats {
    /// Stat points not spent.
    pub unused_stat_points: u32,
    /// Skill points not spent.
    pub unused_skill_points: u32,
    /// Values of the save, without the items.
    pub base: StatValues,
    /// Values with the active items, with the weapon set I then the weapon set II.
    pub equipped: [StatValues; 2],
    /// Parts of the values with the active items, parallel to `equipped`.
    pub equipped_sources: [StatBreakdown; 2],
    /// Advanced statistics with the active items, parallel to `equipped`.
    pub advanced: [Vec<AdvancedStatLine>; 2],
    /// Ids (`ItemRecord.id`) of the active items that do not count, their requirements not
    /// met, parallel to `equipped`.
    pub unusable_items: [Vec<String>; 2],
}

impl CharacterStats {
    /// The statistics of the API, `equipped_sources` being the parts of the values with the
    /// items of each weapon set, `advanced` the advanced statistics with each weapon set and
    /// `unusable_items` the ids of the active items that do not count with each weapon set.
    pub fn new(
        statistics: CharacterStatistics,
        equipped_sources: [StatBreakdown; 2],
        advanced: [Vec<AdvancedStatLine>; 2],
        unusable_items: [Vec<String>; 2],
    ) -> Self {
        CharacterStats {
            unused_stat_points: statistics.unused_stat_points,
            unused_skill_points: statistics.unused_skill_points,
            base: statistics.base.into(),
            equipped: statistics.equipped.map(StatValues::from),
            equipped_sources,
            advanced,
            unusable_items,
        }
    }
}

/// The statistics of the mercenary of a character.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MercenaryStats {
    /// Its level, for the requirements of its items.
    pub level: u8,
    /// Values of its type at its level, without the items.
    pub base: StatValues,
    /// Values with the items it wears.
    pub equipped: StatValues,
    /// Parts of the values with the items it wears.
    pub equipped_sources: StatBreakdown,
    /// Advanced statistics with the items it wears.
    pub advanced: Vec<AdvancedStatLine>,
    /// Its defense.
    pub defense: MercenaryDefense,
    /// Its damages with the items it wears, the kinds that are not 0: physical, fire, cold,
    /// lightning, poison and magic, in this order.
    pub damage: Vec<DamageLine>,
    /// Ids (`ItemRecord.id`) of the items it wears that do not count, their requirements not
    /// met.
    pub unusable_items: Vec<String>,
}

impl MercenaryStats {
    /// The statistics of the API, `equipped_sources` being the parts of the values with the
    /// items, `advanced` its advanced statistics, `defense` its defense, `damage` its damages
    /// and `unusable_items` the ids of the items it wears that do not count.
    pub fn new(
        statistics: MercenaryStatistics,
        equipped_sources: StatBreakdown,
        advanced: Vec<AdvancedStatLine>,
        defense: MercenaryDefense,
        damage: Vec<DamageLine>,
        unusable_items: Vec<String>,
    ) -> Self {
        MercenaryStats {
            level: statistics.level,
            base: statistics.base.into(),
            equipped: statistics.equipped.into(),
            equipped_sources,
            advanced,
            defense,
            damage,
            unusable_items,
        }
    }
}

/// The defense of a mercenary, as the mercenary panel of the game shows it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MercenaryDefense {
    /// The defense of its type at its level and a quarter of its dexterity without the items,
    /// rounded down.
    pub base: i64,
    /// The defense with the items it wears and a quarter of its dexterity with them, rounded
    /// down.
    pub with_items: i64,
    /// Parts of the defense with the items: the base defense, then each item or set bonus
    /// that adds defense, then what the dexterity of the items adds, adding up to it.
    pub sources: Vec<SourceLine>,
}

impl MercenaryDefense {
    /// The defense of the API, its sources named by `names`.
    pub fn new(defense: CoreDefense, names: &SourceNames<'_>) -> Self {
        MercenaryDefense {
            base: defense.base,
            with_items: defense.with_items,
            sources: names.lines(defense.detail),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::GameKind;
    use d2r_core::statistics::advanced::AdvancedLine;
    use d2r_core::statistics::damage::{Damage, DamageKind, DamagePart};
    use d2r_core::statistics::{
        Breakdown, CharacterStatistics, Contribution, Detail, Elements, MercenaryStatistics,
        Source, StatValues as CoreValues,
    };

    use d2r_core::statistics::defense::MercenaryDefense as CoreDefense;

    use super::{
        AdvancedStatLine, CharacterStats, DamageKind as LineKind, DamageLine, MercenaryDefense,
        MercenaryStats, SourceKind, SourceLine, SourceNames, StatBreakdown,
    };

    /// A single part of `value`, from the base.
    fn base(value: i64) -> Detail {
        vec![Contribution {
            source: Source::Base,
            value,
        }]
    }

    /// [`base`] in JSON.
    fn base_json(value: i64) -> String {
        format!(r#"[{{"kind":"base","name":null,"itemId":null,"pieces":null,"value":{value}}}]"#)
    }

    /// Names of the items and of the sets, from their index.
    const NAMES: SourceNames<'static> = SourceNames {
        item: &|index| format!("Item {index}"),
        item_id: &|index| format!("/Owner#{index}"),
        set: &|set_key| format!("Set {set_key}"),
    };

    #[test]
    fn a_breakdown_names_its_items_and_its_sets_and_leaves_out_the_maximum_resistances() {
        let part = |source, value| Contribution { source, value };
        let breakdown = Breakdown {
            strength: vec![
                part(Source::Base, 30),
                part(Source::Item { index: 3 }, 5),
                part(Source::OwnSetBonus { index: 3 }, 2),
                part(
                    Source::SetBonus {
                        set_key: "Sigon".to_owned(),
                        pieces: 4,
                    },
                    1,
                ),
            ],
            dexterity: base(2),
            vitality: None,
            energy: Some(base(4)),
            life: vec![
                part(Source::Base, 50),
                part(Source::Percent, 7),
                part(Source::Rounding, -1),
            ],
            mana: None,
            stamina: Some(base(7)),
            resistances: Elements {
                fire: [
                    base(8),
                    vec![
                        part(Source::Base, 9),
                        part(Source::Quest, 30),
                        part(Source::Penalty, -40),
                    ],
                    vec![part(Source::Item { index: 0 }, 120), part(Source::Cap, -45)],
                ],
                cold: [base(11), base(12), base(13)],
                lightning: [base(14), base(15), base(16)],
                poison: [base(17), base(18), Vec::new()],
            },
            max_resistances: Elements {
                fire: base(76),
                cold: base(77),
                lightning: base(78),
                poison: base(79),
            },
            attack_speed: base(20),
            cast_rate: base(21),
            hit_recovery: base(22),
            run_walk: base(23),
            block_rate: base(24),
            magic_find: base(25),
            gold_find: base(26),
            damage_reduced: base(27),
            damage_reduced_percent: base(28),
            magic_damage_reduced: base(29),
        };
        let line = |kind: &str, name: &str, pieces: &str, value: i64| {
            let item_id = match name {
                r#""Item 3""# => r#""/Owner#3""#,
                r#""Item 0""# => r#""/Owner#0""#,
                _ => "null",
            };
            format!(
                r#"{{"kind":"{kind}","name":{name},"itemId":{item_id},"pieces":{pieces},"value":{value}}}"#
            )
        };
        let expected = format!(
            r#"{{"strength":[{},{},{},{}],"dexterity":{},"vitality":[],"energy":{},"life":[{},{},{}],"mana":[],"stamina":{},"resistances":{{"fire":[{},[{},{},{}],[{},{}]],"cold":[{},{},{}],"lightning":[{},{},{}],"poison":[{},{},[]]}},"attackSpeed":{},"castRate":{},"hitRecovery":{},"runWalk":{},"blockRate":{},"magicFind":{},"goldFind":{},"damageReduced":{},"damageReducedPercent":{},"magicDamageReduced":{}}}"#,
            line("base", "null", "null", 30),
            line("item", r#""Item 3""#, "null", 5),
            line("ownSetBonus", r#""Item 3""#, "null", 2),
            line("setBonus", r#""Set Sigon""#, "4", 1),
            base_json(2),
            base_json(4),
            line("base", "null", "null", 50),
            line("percent", "null", "null", 7),
            line("rounding", "null", "null", -1),
            base_json(7),
            base_json(8),
            line("base", "null", "null", 9),
            line("quest", "null", "null", 30),
            line("penalty", "null", "null", -40),
            line("item", r#""Item 0""#, "null", 120),
            line("cap", "null", "null", -45),
            base_json(11),
            base_json(12),
            base_json(13),
            base_json(14),
            base_json(15),
            base_json(16),
            base_json(17),
            base_json(18),
            base_json(20),
            base_json(21),
            base_json(22),
            base_json(23),
            base_json(24),
            base_json(25),
            base_json(26),
            base_json(27),
            base_json(28),
            base_json(29),
        );
        assert_eq!(
            serde_json::to_string(&StatBreakdown::new(breakdown, &NAMES)).expect("serializable"),
            expected
        );
    }

    /// Values of a character, all different.
    fn character_values(strength: i64) -> CoreValues {
        CoreValues {
            strength,
            dexterity: 2,
            vitality: Some(3),
            energy: Some(4),
            life: 5,
            mana: Some(6),
            stamina: Some(7),
            resistances: Elements {
                fire: [8, -32, -92],
                cold: [9, -31, -91],
                lightning: [10, -30, -90],
                poison: [11, -29, -89],
            },
            max_resistances: Elements {
                fire: 76,
                cold: 77,
                lightning: 78,
                poison: 79,
            },
            attack_speed: 12,
            cast_rate: 13,
            hit_recovery: 14,
            run_walk: 15,
            block_rate: 16,
            magic_find: 17,
            gold_find: 18,
            damage_reduced: 19,
            damage_reduced_percent: 20,
            magic_damage_reduced: 21,
        }
    }

    /// [`character_values`] in JSON.
    fn character_json(strength: i64) -> String {
        format!(
            r#"{{"strength":{strength},"dexterity":2,"vitality":3,"energy":4,"life":5,"mana":6,"stamina":7,"resistances":{{"fire":[8,-32,-92],"cold":[9,-31,-91],"lightning":[10,-30,-90],"poison":[11,-29,-89]}},"maxResistances":{{"fire":76,"cold":77,"lightning":78,"poison":79}},"attackSpeed":12,"castRate":13,"hitRecovery":14,"runWalk":15,"blockRate":16,"magicFind":17,"goldFind":18,"damageReduced":19,"damageReducedPercent":20,"magicDamageReduced":21}}"#
        )
    }

    /// A breakdown with only a strength of `strength`.
    fn sources(strength: i64) -> StatBreakdown {
        StatBreakdown {
            strength: vec![SourceLine {
                kind: SourceKind::Base,
                name: None,
                item_id: None,
                pieces: None,
                value: strength,
            }],
            ..StatBreakdown::default()
        }
    }

    /// [`sources`] in JSON.
    fn sources_json(strength: i64) -> String {
        serde_json::to_string(&sources(strength)).expect("serializable")
    }

    /// An advanced line of `value`.
    fn advanced(value: i64) -> AdvancedStatLine {
        AdvancedStatLine {
            stat: "item_slow",
            layer: 0,
            text: format!("Slows Target by {value}%"),
            value,
            numbered: true,
            sources: Vec::new(),
        }
    }

    /// [`advanced`] in JSON.
    fn advanced_json(value: i64) -> String {
        serde_json::to_string(&advanced(value)).expect("serializable")
    }

    #[test]
    fn character_statistics_are_written_with_the_names_of_the_api() {
        let statistics = CharacterStatistics {
            unused_stat_points: 5,
            unused_skill_points: 2,
            base: character_values(1),
            equipped: [character_values(101), character_values(201)],
        };
        assert_eq!(
            serde_json::to_string(&CharacterStats::new(
                statistics,
                [sources(1), sources(2)],
                [vec![advanced(1)], vec![advanced(2), advanced(3)]],
                [vec!["/Azula#3".to_owned()], Vec::new()]
            ))
            .expect("serializable"),
            format!(
                r#"{{"unusedStatPoints":5,"unusedSkillPoints":2,"base":{},"equipped":[{},{}],"equippedSources":[{},{}],"advanced":[[{}],[{},{}]],"unusableItems":[["/Azula#3"],[]]}}"#,
                character_json(1),
                character_json(101),
                character_json(201),
                sources_json(1),
                sources_json(2),
                advanced_json(1),
                advanced_json(2),
                advanced_json(3)
            )
        );
    }

    #[test]
    fn damages_are_written_with_the_names_of_the_api() {
        let part = |source, min, max| DamagePart { source, min, max };
        let damage = |kind, seconds, detail| Damage {
            kind,
            min: 10,
            max: 20,
            seconds,
            detail,
        };
        let damages = [
            damage(
                DamageKind::Physical,
                None,
                vec![
                    part(Source::Base, 1, 2),
                    part(Source::Item { index: 3 }, 3, 4),
                    part(Source::OwnSetBonus { index: 3 }, 0, 5),
                    part(
                        Source::SetBonus {
                            set_key: "Sigon".to_owned(),
                            pieces: 2,
                        },
                        0,
                        6,
                    ),
                    part(Source::Strength, 7, 8),
                    part(Source::Dexterity, 9, 10),
                    part(Source::Percent, 11, 12),
                    part(Source::Rounding, 0, 1),
                ],
            ),
            damage(DamageKind::Fire, None, Vec::new()),
            damage(DamageKind::Cold, None, Vec::new()),
            damage(DamageKind::Lightning, None, Vec::new()),
            damage(DamageKind::Poison, Some(3), Vec::new()),
            damage(DamageKind::Magic, None, Vec::new()),
        ];
        let lines: Vec<DamageLine> = damages
            .into_iter()
            .map(|damage| DamageLine::new(damage, &NAMES))
            .collect();
        let line = |kind: &str, name: &str, pieces: &str, min: i64, max: i64| {
            let item_id = if name == r#""Item 3""# {
                r#""/Owner#3""#
            } else {
                "null"
            };
            format!(
                r#"{{"kind":"{kind}","name":{name},"itemId":{item_id},"pieces":{pieces},"min":{min},"max":{max}}}"#
            )
        };
        let sources = [
            line("base", "null", "null", 1, 2),
            line("item", r#""Item 3""#, "null", 3, 4),
            line("ownSetBonus", r#""Item 3""#, "null", 0, 5),
            line("setBonus", r#""Set Sigon""#, "2", 0, 6),
            line("strength", "null", "null", 7, 8),
            line("dexterity", "null", "null", 9, 10),
            line("percent", "null", "null", 11, 12),
            line("rounding", "null", "null", 0, 1),
        ]
        .join(",");
        let empty = |kind: &str, seconds: &str| {
            format!(r#"{{"kind":"{kind}","min":10,"max":20,"seconds":{seconds},"sources":[]}}"#)
        };
        assert_eq!(
            serde_json::to_string(&lines).expect("serializable"),
            format!(
                r#"[{{"kind":"physical","min":10,"max":20,"seconds":null,"sources":[{sources}]}},{},{},{},{},{}]"#,
                empty("fire", "null"),
                empty("cold", "null"),
                empty("lightning", "null"),
                empty("poison", "3"),
                empty("magic", "null"),
            )
        );
    }

    #[test]
    fn an_advanced_line_is_written_with_the_names_of_the_api_and_its_sources_named() {
        let part = |source, value| Contribution { source, value };
        let line = AdvancedLine {
            stat_id: 80,
            stat: "item_magicbonus",
            layer: 0,
            value: 25,
            text: "25% Better Chance of Getting Magic Items".to_owned(),
            numbered: true,
            detail: vec![
                part(Source::Item { index: 3 }, 12),
                part(Source::OwnSetBonus { index: 3 }, 12),
                part(Source::Rounding, 1),
            ],
        };
        assert_eq!(
            serde_json::to_string(&AdvancedStatLine::new(GameKind::Warlock, line, &NAMES))
                .expect("serializable"),
            concat!(
                r#"{"stat":"item_magicbonus","layer":0,"#,
                r#""text":"25% Better Chance of Getting Magic Items","value":25,"numbered":true,"#,
                r#""sources":[{"kind":"item","name":"Item 3","itemId":"/Owner#3","pieces":null,"value":12},"#,
                r#"{"kind":"ownSetBonus","name":"Item 3","itemId":"/Owner#3","pieces":null,"value":12},"#,
                r#"{"kind":"rounding","name":null,"itemId":null,"pieces":null,"value":1}]}"#
            )
        );
    }

    /// The line of the monsters that flee (`item_howl`, in 128ths), its items giving `parts`:
    /// its value, then the kind and the value of its sources.
    fn howl(parts: &[i64]) -> (i64, Vec<(SourceKind, i64)>) {
        let line = AdvancedLine {
            stat_id: 112,
            stat: "item_howl",
            layer: 0,
            value: parts.iter().sum(),
            text: String::new(),
            numbered: true,
            detail: parts
                .iter()
                .enumerate()
                .map(|(index, &value)| Contribution {
                    source: Source::Item { index },
                    value,
                })
                .collect(),
        };
        let line = AdvancedStatLine::new(GameKind::Warlock, line, &NAMES);
        let sources = line.sources.iter().map(|part| (part.kind, part.value));
        (line.value, sources.collect())
    }

    #[test]
    fn a_line_in_128ths_is_in_percent_like_its_text_with_a_part_for_the_rounding() {
        // 20 / 128 is 15 %, 10 / 128 is 7 %
        assert_eq!(
            howl(&[10, 10]),
            (
                15,
                vec![
                    (SourceKind::Item, 7),
                    (SourceKind::Item, 7),
                    (SourceKind::Rounding, 1)
                ]
            )
        );
        // 1 / 128 is 0 %: neither its part nor a rounding at 0
        assert_eq!(howl(&[64, 1]), (50, vec![(SourceKind::Item, 50)]));
    }

    #[test]
    fn mercenary_statistics_are_written_with_their_level_and_null_attributes() {
        let values = |strength| CoreValues {
            vitality: None,
            energy: None,
            mana: None,
            stamina: None,
            ..character_values(strength)
        };
        let statistics = MercenaryStatistics {
            level: 94,
            base: values(206),
            equipped: values(211),
        };
        let json = |strength: i64| {
            character_json(strength)
                .replace(
                    r#""vitality":3,"energy":4"#,
                    r#""vitality":null,"energy":null"#,
                )
                .replace(r#""mana":6,"stamina":7"#, r#""mana":null,"stamina":null"#)
        };
        let defense = CoreDefense {
            base: 1559,
            with_items: 1659,
            detail: vec![
                Contribution {
                    source: Source::Base,
                    value: 1559,
                },
                Contribution {
                    source: Source::Item { index: 2 },
                    value: 100,
                },
            ],
        };
        assert_eq!(
            serde_json::to_string(&MercenaryStats::new(
                statistics,
                sources(3),
                vec![advanced(4)],
                MercenaryDefense::new(defense, &NAMES),
                vec![DamageLine {
                    kind: LineKind::Physical,
                    min: 67,
                    max: 74,
                    seconds: None,
                    sources: Vec::new(),
                }],
                vec!["/Azula#40".to_owned()]
            ))
            .expect("serializable"),
            format!(
                r#"{{"level":94,"base":{},"equipped":{},"equippedSources":{},"advanced":[{}],"defense":{{"base":1559,"withItems":1659,"sources":[{{"kind":"base","name":null,"itemId":null,"pieces":null,"value":1559}},{{"kind":"item","name":"Item 2","itemId":"/Owner#2","pieces":null,"value":100}}]}},"damage":[{{"kind":"physical","min":67,"max":74,"seconds":null,"sources":[]}}],"unusableItems":["/Azula#40"]}}"#,
                json(206),
                json(211),
                sources_json(3),
                advanced_json(4)
            )
        );
    }
}
