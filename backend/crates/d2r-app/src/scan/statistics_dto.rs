//! Statistics of a character and of its mercenary, as the API answers them: the base values
//! and the values with the active items (`d2r_core::statistics`), and the detail of these
//! values by source.

use d2r_core::statistics::advanced::AdvancedLine;
use d2r_core::statistics::attack::AttackRating;
use d2r_core::statistics::damage::{Damage, DamageKind as CoreDamageKind, DamagePart};
use d2r_core::statistics::defense::Defense as CoreDefense;
use d2r_core::statistics::two_weapons::{HeldWeapon, HeldWeaponWithSkills};
use d2r_core::statistics::with_skills::{ValueWithSkills as CoreValue, WithSkills};
use d2r_core::statistics::{
    Breakdown, CharacterStatistics, Contribution, Detail, MercenaryStatistics, Source,
    StatValues as CoreValues,
};
use d2r_game_data::elements::Elements as CoreElements;
use serde::Serialize;

use crate::scan::auras_dto::origin_text;
use crate::scan::mercenary_skills_dto::MercenarySkills;
use crate::scan::passive_chances_dto::PassiveChance;
use crate::scan::passive_skills_dto::PassiveSkill;
use crate::scan::skill_buttons_dto::SkillButtons;
use crate::scan::timed_skills_dto::TimedSkillOption;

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
    /// A passive skill or an aura, at its level with the items.
    Skill,
    /// Another skill whose points invested raise the damage of a skill.
    Synergy,
    /// The percent bonuses of the maximum life or mana or of the attack rating, or the
    /// enhanced damage of the items other than the weapon, or their percents of the damage of an
    /// element.
    Percent,
    /// The damage the strength gives with the weapon, or with the bare hands.
    Strength,
    /// The damage the dexterity gives with the weapon, or what the dexterity of the items
    /// adds to the defense or to the attack rating of the character or of its mercenary.
    Dexterity,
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
    /// The name of the item (`item`, `ownSetBonus`), of the set (`setBonus`) or of the skill
    /// (`skill`), in the item language; null otherwise.
    pub name: Option<String>,
    /// The id (`ItemRecord.id`) of the item (`item`, `ownSetBonus`); null otherwise.
    pub item_id: Option<String>,
    /// The number of active pieces of the set (`setBonus` only); null otherwise.
    pub pieces: Option<usize>,
    /// The level of the skill with the items (`skill` only); absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i64>,
    /// The origin of the aura (`skill` of an aura only): `own`, `item`, `mercenary` or
    /// `mercenaryItem`; absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<&'static str>,
    /// The points invested in the aura (`skill` of the passive bonus of an aura that is not active
    /// only); absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passive_aura_points: Option<i64>,
    /// The part, the lines of a statistic adding up to its value.
    pub value: i64,
}

/// A source named: its kind, the name of its item, of its set or of its skill, the id of its
/// item, the number of active pieces of its set, the level of its skill, the origin of its aura and
/// the points invested in an aura that is not active.
pub(crate) struct NamedSource {
    /// The kind of the source.
    pub(crate) kind: SourceKind,
    /// The name of its item (`item`, `ownSetBonus`), of its set (`setBonus`) or of its skill
    /// (`skill`).
    pub(crate) name: Option<String>,
    /// The id (`ItemRecord.id`) of its item (`item`, `ownSetBonus`).
    pub(crate) item_id: Option<String>,
    /// The number of active pieces of its set (`setBonus`).
    pub(crate) pieces: Option<usize>,
    /// The level of its skill (`skill`).
    pub(crate) level: Option<i64>,
    /// The origin of its aura ([`origin_text`]), none for a skill that is not one.
    pub(crate) origin: Option<&'static str>,
    /// The points invested in its aura, for the passive bonus of an aura that is not active.
    pub(crate) passive_aura_points: Option<i64>,
    /// The points invested in its skill (`synergy`).
    pub(crate) points: Option<i64>,
}

/// The names of the sources of a breakdown, in the item language.
pub struct SourceNames<'a> {
    /// Name of the item at an index in the items of the wearer.
    pub item: &'a dyn Fn(usize) -> String,
    /// Id (`ItemRecord.id`) of the item at an index in the items of the wearer.
    pub item_id: &'a dyn Fn(usize) -> String,
    /// Slot number of the item at an index in the items of the wearer, `None` for one not worn.
    pub item_slot: &'a dyn Fn(usize) -> Option<u16>,
    /// Name of a set (index in `sets.txt`).
    pub set: &'a dyn Fn(&str) -> String,
    /// Name of a skill (`*Id` of `skills.txt`).
    pub skill: &'a dyn Fn(i32) -> String,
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
                    level,
                    origin,
                    passive_aura_points,
                    // a synergy only raises a damage
                    points: _,
                } = self.name(source);
                SourceLine {
                    kind,
                    name,
                    item_id,
                    pieces,
                    level,
                    origin,
                    passive_aura_points,
                    value,
                }
            })
            .collect()
    }

    /// The lines of `damages`.
    pub(crate) fn damages(&self, damages: Vec<Damage>) -> Vec<DamageLine> {
        damages
            .into_iter()
            .map(|damage| DamageLine::new(damage, self))
            .collect()
    }

    /// `source` named: its kind, the name and the id of its item, the name of its set and the
    /// number of its active pieces, or the name and the level of its skill and the origin of its
    /// aura.
    pub(crate) fn name(&self, source: Source) -> NamedSource {
        let item = |kind, index| NamedSource {
            kind,
            name: Some((self.item)(index)),
            item_id: Some((self.item_id)(index)),
            pieces: None,
            level: None,
            origin: None,
            passive_aura_points: None,
            points: None,
        };
        let unnamed = |kind| NamedSource {
            kind,
            name: None,
            item_id: None,
            pieces: None,
            level: None,
            origin: None,
            passive_aura_points: None,
            points: None,
        };
        let skill = |skill_id, level| NamedSource {
            name: Some((self.skill)(skill_id)),
            level: Some(level),
            ..unnamed(SourceKind::Skill)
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
                level: None,
                origin: None,
                passive_aura_points: None,
                points: None,
            },
            Source::Skill { skill_id, level } => skill(skill_id, level),
            Source::Synergy { skill_id, points } => NamedSource {
                name: Some((self.skill)(skill_id)),
                points: Some(points),
                ..unnamed(SourceKind::Synergy)
            },
            Source::PassiveAura {
                skill_id,
                level,
                points,
            } => NamedSource {
                passive_aura_points: Some(points),
                ..skill(skill_id, level)
            },
            Source::Aura {
                skill_id,
                level,
                origin,
            } => NamedSource {
                origin: Some(origin_text(origin)),
                ..skill(skill_id, level)
            },
            Source::Percent => unnamed(SourceKind::Percent),
            Source::Strength => unnamed(SourceKind::Strength),
            Source::Dexterity => unnamed(SourceKind::Dexterity),
            Source::Penalty => unnamed(SourceKind::Penalty),
            Source::Cap => unnamed(SourceKind::Cap),
        }
    }
}

/// A damage of a character or of its mercenary, of a kind.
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
    /// The length of a poison damage of less than a second, in tenths of a second; absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tenths: Option<i64>,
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
    /// Magic damage, of a skill only.
    Magic,
}

impl From<CoreDamageKind> for DamageKind {
    fn from(kind: CoreDamageKind) -> Self {
        match kind {
            CoreDamageKind::Physical => DamageKind::Physical,
            CoreDamageKind::Fire => DamageKind::Fire,
            CoreDamageKind::Cold => DamageKind::Cold,
            CoreDamageKind::Lightning => DamageKind::Lightning,
            CoreDamageKind::Poison => DamageKind::Poison,
            CoreDamageKind::Magic => DamageKind::Magic,
        }
    }
}

/// A part of a damage: what a source gives to its minimum and its maximum.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageSourceLine {
    /// The kind of the source.
    pub kind: SourceKind,
    /// The name of the item (`item`, `ownSetBonus`), of the set (`setBonus`) or of the skill
    /// (`skill`, `synergy`), in the item language; null otherwise.
    pub name: Option<String>,
    /// The id (`ItemRecord.id`) of the item (`item`, `ownSetBonus`); null otherwise.
    pub item_id: Option<String>,
    /// The number of active pieces of the set (`setBonus` only); null otherwise.
    pub pieces: Option<usize>,
    /// The level of the skill with the items (`skill` only); absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i64>,
    /// The origin of the aura (`skill` of an aura only): `own`, `item`, `mercenary` or
    /// `mercenaryItem`; absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<&'static str>,
    /// The points invested in the skill (`synergy` only); absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<i64>,
    /// The part of the minimum.
    pub min: i64,
    /// The part of the maximum.
    pub max: i64,
}

impl DamageLine {
    /// The damage of the API, its sources named by `names`.
    pub fn new(damage: Damage, names: &SourceNames<'_>) -> Self {
        DamageLine {
            kind: damage.kind.into(),
            min: damage.min,
            max: damage.max,
            seconds: damage.seconds(),
            tenths: damage.tenths(),
            sources: damage
                .detail
                .into_iter()
                .map(|DamagePart { source, min, max }| {
                    let NamedSource {
                        kind,
                        name,
                        item_id,
                        pieces,
                        level,
                        origin,
                        points,
                        // the passive bonus of an aura never changes a damage
                        passive_aura_points: _,
                    } = names.name(source);
                    DamageSourceLine {
                        kind,
                        name,
                        item_id,
                        pieces,
                        level,
                        origin,
                        points,
                        min,
                        max,
                    }
                })
                .collect(),
        }
    }
}

/// A line of the advanced statistics of a wearer. The Advanced Stats screen of the game shows
/// these lines, except those of the auras, the chances to cast and the reanimations, which the
/// application adds.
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

impl AdvancedStatLine {
    /// The line of the API, its sources named by `names`.
    pub fn new(line: AdvancedLine, names: &SourceNames<'_>) -> Self {
        AdvancedStatLine {
            stat: line.stat,
            layer: line.layer,
            text: line.text,
            value: line.value,
            numbered: line.numbered,
            sources: names.lines(line.detail),
        }
    }
}

/// The values of a wearer that the passive skills of the character and the auras change, with the
/// items of a weapon set of the character: each one replaces the value with the items. A value
/// that no skill changes is null. For its mercenary, the auras alone count.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsWithSkills {
    /// The maximum life.
    pub life: Option<ValueWithSkills>,
    /// The maximum mana, null for a mercenary.
    pub mana: Option<ValueWithSkills>,
    /// The maximum stamina, null for a mercenary.
    pub stamina: Option<ValueWithSkills>,
    /// Resistances in Normal, Nightmare and Hell, capped; null for an element that no skill
    /// raises.
    pub resistances: Elements<Option<[ValueWithSkills; 3]>>,
    /// Maximum resistances; null for an element whose maximum no skill raises.
    pub max_resistances: Elements<Option<ValueWithSkills>>,
    /// The defense.
    pub defense: Option<ValueWithSkills>,
    /// The attack rating.
    pub attack_rating: Option<ValueWithSkills>,
    /// The damages, every kind that is not 0, that the mastery of the only weapon of the wearer,
    /// an elemental mastery or an aura changes; null with a weapon it can use in each hand, whose damages are in
    /// `two_weapons`.
    pub damage: Option<Vec<DamageLine>>,
    /// The advanced statistics that the skills change or add, in the order of the game; the
    /// others are not there.
    pub advanced: Vec<AdvancedStatLine>,
}

/// A value with the items and the skills, and its detail.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ValueWithSkills {
    /// The value.
    pub value: i64,
    /// Its parts, a line per skill among them, adding up to it.
    pub sources: Vec<SourceLine>,
}

impl ValueWithSkills {
    /// The value of the API, its sources named by `names`.
    pub(crate) fn new(value: CoreValue, names: &SourceNames<'_>) -> Self {
        ValueWithSkills {
            value: value.value,
            sources: names.lines(value.detail),
        }
    }
}

impl StatsWithSkills {
    /// The values of the API, their sources named by `names`.
    pub fn new(values: WithSkills, names: &SourceNames<'_>) -> Self {
        let named = |value| ValueWithSkills::new(value, names);
        StatsWithSkills {
            life: values.life.map(named),
            mana: values.mana.map(named),
            stamina: values.stamina.map(named),
            resistances: values
                .resistances
                .map(|difficulties| difficulties.map(|values| values.map(named)))
                .into(),
            max_resistances: values.max_resistances.map(|value| value.map(named)).into(),
            defense: values.defense.map(named),
            attack_rating: values.attack_rating.map(named),
            damage: values.damage.map(|damages| names.damages(damages)),
            advanced: values
                .advanced
                .into_iter()
                .map(|line| AdvancedStatLine::new(line, names))
                .collect(),
        }
    }
}

/// The values of a character with one of the two weapons it holds.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStats {
    /// The name of the weapon, in the item language.
    pub name: String,
    /// The id (`ItemRecord.id`) of the weapon.
    pub item_id: String,
    /// The attack rating with this weapon, without the skills.
    pub attack_rating: DetailedValue,
    /// The damages with this weapon, without the skills: the kinds that are not 0, in the
    /// order of [`CharacterStats::damage`].
    pub damage: Vec<DamageLine>,
    /// The values that the passive skills and the auras change: null when they change none.
    pub with_skills: Option<WeaponStatsWithSkills>,
}

/// The values of a wearer with one of the two weapons it holds that the passive skills of the
/// character, its masteries among them, and the auras change. A value that no skill changes is null.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStatsWithSkills {
    /// The attack rating.
    pub attack_rating: Option<ValueWithSkills>,
    /// The damages, every kind that is not 0.
    pub damage: Option<Vec<DamageLine>>,
}

impl WeaponStats {
    /// The values of the API, their sources and the weapon named by `names`.
    pub fn new(weapon: HeldWeapon, names: &SourceNames<'_>) -> Self {
        WeaponStats {
            name: (names.item)(weapon.index),
            item_id: (names.item_id)(weapon.index),
            attack_rating: DetailedValue::of_attack_rating(weapon.attack_rating, names),
            damage: names.damages(weapon.damage),
            with_skills: weapon
                .with_skills
                .map(|values| WeaponStatsWithSkills::new(values, names)),
        }
    }
}

impl WeaponStatsWithSkills {
    /// The values of the API, their sources named by `names`.
    fn new(values: HeldWeaponWithSkills, names: &SourceNames<'_>) -> Self {
        WeaponStatsWithSkills {
            attack_rating: values
                .attack_rating
                .map(|rating| ValueWithSkills::new(rating, names)),
            damage: values.damage.map(|damages| names.damages(damages)),
        }
    }
}

/// The values of a mercenary with one of the two weapons it holds.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MercenaryWeaponStats {
    /// The name of the weapon, in the item language.
    pub name: String,
    /// The id (`ItemRecord.id`) of the weapon.
    pub item_id: String,
    /// The attack rating with this weapon, without the auras.
    pub attack_rating: DetailedValue,
    /// The damages with this weapon, without the auras: the kinds that are not 0, in the order
    /// of [`MercenaryStats::damage`].
    pub damage: Vec<DamageLine>,
    /// The values that the auras change, with the weapon set I of its character, then II: null
    /// for a weapon set with which they change none.
    pub with_skills: [Option<WeaponStatsWithSkills>; 2],
}

impl MercenaryWeaponStats {
    /// The values of the API, their sources and the weapon named by `names`; `weapons` is the
    /// same weapon with the auras of the weapon set I of its character, then II.
    pub fn new(weapons: [HeldWeapon; 2], names: &SourceNames<'_>) -> Self {
        let [first, second] = weapons.map(|weapon| WeaponStats::new(weapon, names));
        MercenaryWeaponStats {
            name: first.name,
            item_id: first.item_id,
            attack_rating: first.attack_rating,
            damage: first.damage,
            with_skills: [first.with_skills, second.with_skills],
        }
    }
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
    /// Advanced statistics with the active items, parallel to `equipped`, but the lines that
    /// `passive_chances` counts.
    pub advanced: [Vec<AdvancedStatLine>; 2],
    /// The chances of critical strike and of pierce that the passive skills give, with those of
    /// the items, parallel to `equipped`.
    pub passive_chances: [Vec<PassiveChance>; 2],
    /// What the passive skills give that no other value shows, parallel to `equipped`: the
    /// skills that give something, those of the class then those of the items.
    pub passive_skills: [Vec<PassiveSkill>; 2],
    /// The skills with a duration that it can have active, with weapon set I, then II.
    pub timed_skills: [Vec<TimedSkillOption>; 2],
    /// The skills with a duration that the items of its mercenary cast, for the mercenary alone.
    pub mercenary_timed_skills: Vec<TimedSkillOption>,
    /// Defenses, parallel to `equipped`.
    pub defense: [DetailedValue; 2],
    /// Attack ratings without the skills, parallel to `equipped`.
    pub attack_rating: [DetailedValue; 2],
    /// Damages without the skills, parallel to `equipped`: the kinds that are not 0, in the
    /// order of the damages of a mercenary. None with a weapon it can use in each hand, whose
    /// damages are in `two_weapons`, and when the save could not be read.
    pub damage: [Option<Vec<DamageLine>>; 2],
    /// Ids (`ItemRecord.id`) of the active items that do not count, their requirements not
    /// met, parallel to `equipped`.
    pub unusable_items: [Vec<String>; 2],
    /// The values that the passive skills and the auras that count change, parallel to
    /// `equipped`: null for a weapon set with which they change none, and when the save could not
    /// be read.
    pub with_skills: [Option<StatsWithSkills>; 2],
    /// The attack ratings and the damages of the weapon of the right hand, then of the left
    /// hand, parallel to `equipped`: null for a weapon set without a weapon it can use in each
    /// hand. Absent when neither weapon set has two.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_weapons: Option<[Option<[WeaponStats; 2]>; 2]>,
    /// The skills of its two buttons and their values, parallel to `equipped`: null when the save
    /// could not be read.
    pub skill_buttons: [Option<SkillButtons>; 2],
}

impl CharacterStats {
    /// The statistics of the API, `equipped_sources` being the parts of the values with the
    /// items of each weapon set; `advanced` the advanced statistics, `defense` the defense,
    /// `attack_rating` the attack rating, `damage` the damages and `unusable_items` the ids of
    /// the active items that do not count, with each weapon set. No value is changed by the
    /// skills, no passive skill is listed nor gives a chance, no weapon set has two weapons, and the buttons have no
    /// skill.
    pub fn new(
        statistics: CharacterStatistics,
        equipped_sources: [StatBreakdown; 2],
        advanced: [Vec<AdvancedStatLine>; 2],
        defense: [DetailedValue; 2],
        attack_rating: [DetailedValue; 2],
        damage: [Option<Vec<DamageLine>>; 2],
        unusable_items: [Vec<String>; 2],
    ) -> Self {
        CharacterStats {
            unused_stat_points: statistics.unused_stat_points,
            unused_skill_points: statistics.unused_skill_points,
            base: statistics.base.into(),
            equipped: statistics.equipped.map(StatValues::from),
            equipped_sources,
            advanced,
            passive_chances: [Vec::new(), Vec::new()],
            passive_skills: [Vec::new(), Vec::new()],
            timed_skills: [Vec::new(), Vec::new()],
            mercenary_timed_skills: Vec::new(),
            defense,
            attack_rating,
            damage,
            unusable_items,
            with_skills: [None, None],
            two_weapons: None,
            skill_buttons: [None, None],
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
    pub defense: DetailedValue,
    /// Its attack rating without the skills, with all the items it wears: both weapons when it
    /// holds two.
    pub attack_rating: DetailedValue,
    /// Its damages with the items it wears, the kinds that are not 0: physical, fire, cold,
    /// lightning, poison and magic, in this order. None with a weapon it can use in each hand,
    /// whose damages are in `two_weapons`.
    pub damage: Option<Vec<DamageLine>>,
    /// Ids (`ItemRecord.id`) of the items it wears that do not count, their requirements not
    /// met.
    pub unusable_items: Vec<String>,
    /// The values that its passive skill and the auras that count change, with the weapon set I of its
    /// character, then II: null for a weapon set with which they change none.
    pub with_skills: [Option<StatsWithSkills>; 2],
    /// The attack rating and the damages of the weapon of its right hand, then of its left hand.
    /// Absent without a weapon it can use in each hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_weapons: Option<[MercenaryWeaponStats; 2]>,
    /// Its skills, the values of its attack skill and those of its aura.
    pub skills: MercenarySkills,
}

impl MercenaryStats {
    /// The statistics of the API, `equipped_sources` being the parts of the values with the
    /// items, `advanced` its advanced statistics, `defense` its defense, `attack_rating` its attack
    /// rating, `damage` its damages and `unusable_items` the ids of the items it wears that do
    /// not count. No value is changed by the auras, it does not hold two
    /// weapons, and its skills are not given.
    pub fn new(
        statistics: MercenaryStatistics,
        equipped_sources: StatBreakdown,
        advanced: Vec<AdvancedStatLine>,
        defense: DetailedValue,
        attack_rating: DetailedValue,
        damage: Option<Vec<DamageLine>>,
        unusable_items: Vec<String>,
    ) -> Self {
        MercenaryStats {
            level: statistics.level,
            base: statistics.base.into(),
            equipped: statistics.equipped.into(),
            equipped_sources,
            advanced,
            defense,
            attack_rating,
            damage,
            unusable_items,
            with_skills: [None, None],
            two_weapons: None,
            skills: MercenarySkills::default(),
        }
    }
}

/// A value of a wearer without and with its items, and the detail of the latter: a defense or an
/// attack rating.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailedValue {
    /// The value without the items.
    pub base: i64,
    /// The value with the items.
    pub with_items: i64,
    /// Parts of the value with the items, the base first, adding up to it.
    pub sources: Vec<SourceLine>,
}

impl DetailedValue {
    /// The defense of the API, its sources named by `names`.
    pub fn of_defense(defense: CoreDefense, names: &SourceNames<'_>) -> Self {
        DetailedValue {
            base: defense.base,
            with_items: defense.with_items,
            sources: names.lines(defense.detail),
        }
    }

    /// The attack rating of the API, its sources named by `names`.
    pub fn of_attack_rating(rating: AttackRating, names: &SourceNames<'_>) -> Self {
        DetailedValue {
            base: rating.base,
            with_items: rating.with_items,
            sources: names.lines(rating.detail),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use d2r_core::statistics::advanced::AdvancedLine;
    use d2r_core::statistics::attack::AttackRating;
    use d2r_core::statistics::auras::AuraOrigin;
    use d2r_core::statistics::damage::{Damage, DamageKind, DamagePart};
    use d2r_core::statistics::two_weapons::{HeldWeapon, HeldWeaponWithSkills};
    use d2r_core::statistics::with_skills::{ValueWithSkills as CoreValue, WithSkills};
    use d2r_core::statistics::{
        Breakdown, CharacterStatistics, Contribution, Detail, MercenaryStatistics, Source,
        StatValues as CoreValues,
    };
    use d2r_game_data::elements::Elements;
    use d2r_test_tag::tag;

    use d2r_core::statistics::defense::Defense as CoreDefense;

    use super::{
        AdvancedStatLine, CharacterStats, DamageKind as LineKind, DamageLine, DetailedValue,
        MercenaryStats, MercenaryWeaponStats, SourceKind, SourceLine, SourceNames, StatBreakdown,
        StatsWithSkills, WeaponStats,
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
    pub(crate) const NAMES: SourceNames<'static> = SourceNames {
        item: &|index| format!("Item {index}"),
        item_id: &|index| format!("/Owner#{index}"),
        // the item 0 is not worn
        item_slot: &|index| u16::try_from(index).ok().filter(|slot| *slot > 0),
        set: &|set_key| format!("Set {set_key}"),
        skill: &|skill_id| format!("Skill {skill_id}"),
    };

    #[tag(unit)]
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
            life: vec![part(Source::Base, 50), part(Source::Percent, 7)],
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
            r#"{{"strength":[{},{},{},{}],"dexterity":{},"vitality":[],"energy":{},"life":[{},{}],"mana":[],"stamina":{},"resistances":{{"fire":[{},[{},{},{}],[{},{}]],"cold":[{},{},{}],"lightning":[{},{},{}],"poison":[{},{},[]]}},"attackSpeed":{},"castRate":{},"hitRecovery":{},"runWalk":{},"blockRate":{},"magicFind":{},"goldFind":{},"damageReduced":{},"damageReducedPercent":{},"magicDamageReduced":{}}}"#,
            line("base", "null", "null", 30),
            line("item", r#""Item 3""#, "null", 5),
            line("ownSetBonus", r#""Item 3""#, "null", 2),
            line("setBonus", r#""Set Sigon""#, "4", 1),
            base_json(2),
            base_json(4),
            line("base", "null", "null", 50),
            line("percent", "null", "null", 7),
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
                level: None,
                origin: None,
                passive_aura_points: None,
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

    /// A value of `with_items` with the items and of 5 without them, without detail.
    fn detailed(with_items: i64) -> DetailedValue {
        DetailedValue {
            base: 5,
            with_items,
            sources: Vec::new(),
        }
    }

    /// [`detailed`] in JSON.
    fn detailed_json(with_items: i64) -> String {
        format!(r#"{{"base":5,"withItems":{with_items},"sources":[]}}"#)
    }

    /// A physical damage from `min` to `max`, without detail.
    fn physical(min: i64, max: i64) -> DamageLine {
        DamageLine {
            kind: LineKind::Physical,
            min,
            max,
            seconds: None,
            tenths: None,
            sources: Vec::new(),
        }
    }

    #[tag(unit)]
    #[test]
    fn character_statistics_are_written_with_the_names_of_the_api() {
        let statistics = CharacterStatistics {
            unused_stat_points: 5,
            unused_skill_points: 2,
            base: character_values(1),
            equipped: [character_values(101), character_values(201)],
        };
        assert_eq!(
            serde_json::to_string(&CharacterStats {
                with_skills: [Some(StatsWithSkills::default()), None],
                ..CharacterStats::new(
                    statistics,
                    [sources(1), sources(2)],
                    [vec![advanced(1)], vec![advanced(2), advanced(3)]],
                    [detailed(11), detailed(12)],
                    [detailed(13), detailed(14)],
                    [Some(vec![physical(67, 74)]), None],
                    [vec!["/Azula#3".to_owned()], Vec::new()]
                )
            })
            .expect("serializable"),
            format!(
                r#"{{"unusedStatPoints":5,"unusedSkillPoints":2,"base":{},"equipped":[{},{}],"equippedSources":[{},{}],"advanced":[[{}],[{},{}]],"passiveChances":[[],[]],"passiveSkills":[[],[]],"timedSkills":[[],[]],"mercenaryTimedSkills":[],"defense":[{},{}],"attackRating":[{},{}],"damage":[[{}],null],"unusableItems":[["/Azula#3"],[]],"withSkills":[{},null],"skillButtons":[null,null]}}"#,
                character_json(1),
                character_json(101),
                character_json(201),
                sources_json(1),
                sources_json(2),
                advanced_json(1),
                advanced_json(2),
                advanced_json(3),
                detailed_json(11),
                detailed_json(12),
                detailed_json(13),
                detailed_json(14),
                serde_json::to_string(&physical(67, 74)).expect("serializable"),
                serde_json::to_string(&StatsWithSkills::default()).expect("serializable")
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_values_of_a_held_weapon_are_written_with_the_names_of_the_api() {
        let damage = |max| {
            vec![Damage {
                kind: DamageKind::Physical,
                min: 0,
                max,
                frames: None,
                detail: Vec::new(),
            }]
        };
        let weapon = |with_skills| {
            let weapon = HeldWeapon {
                index: 3,
                attack_rating: AttackRating {
                    base: 5,
                    with_items: 11,
                    detail: Vec::new(),
                },
                damage: damage(20),
                with_skills,
            };
            serde_json::to_string(&WeaponStats::new(weapon, &NAMES)).expect("serializable")
        };
        let json = |with_skills: &str| {
            format!(
                r#"{{"name":"Item 3","itemId":"/Owner#3","attackRating":{},"damage":[{}],"withSkills":{with_skills}}}"#,
                detailed_json(11),
                serde_json::to_string(&physical(0, 20)).expect("serializable"),
            )
        };
        assert_eq!(weapon(None), json("null"));
        assert_eq!(
            weapon(Some(HeldWeaponWithSkills::default())),
            json(r#"{"attackRating":null,"damage":null}"#)
        );
        assert_eq!(
            weapon(Some(HeldWeaponWithSkills {
                attack_rating: Some(CoreValue {
                    value: 30,
                    detail: base(30),
                }),
                damage: Some(damage(40)),
            })),
            json(&format!(
                r#"{{"attackRating":{{"value":30,"sources":{}}},"damage":[{}]}}"#,
                base_json(30),
                serde_json::to_string(&physical(0, 40)).expect("serializable"),
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn damages_are_written_with_the_names_of_the_api() {
        let part = |source, min, max| DamagePart { source, min, max };
        let damage = |kind, frames, detail| Damage {
            kind,
            min: 10,
            max: 20,
            frames,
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
                    part(
                        Source::Skill {
                            skill_id: 127,
                            level: 6,
                        },
                        13,
                        14,
                    ),
                ],
            ),
            damage(DamageKind::Fire, None, Vec::new()),
            damage(DamageKind::Cold, None, Vec::new()),
            damage(DamageKind::Lightning, None, Vec::new()),
            damage(DamageKind::Poison, Some(75), Vec::new()),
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
            r#"{"kind":"skill","name":"Skill 127","itemId":null,"pieces":null,"level":6,"min":13,"max":14}"#.to_owned(),
        ]
        .join(",");
        let empty = |kind: &str, seconds: &str| {
            format!(r#"{{"kind":"{kind}","min":10,"max":20,"seconds":{seconds},"sources":[]}}"#)
        };
        assert_eq!(
            serde_json::to_string(&lines).expect("serializable"),
            format!(
                r#"[{{"kind":"physical","min":10,"max":20,"seconds":null,"sources":[{sources}]}},{},{},{},{}]"#,
                empty("fire", "null"),
                empty("cold", "null"),
                empty("lightning", "null"),
                empty("poison", "3"),
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_advanced_line_is_written_with_the_names_of_the_api_and_its_sources_named() {
        let part = |source, value| Contribution { source, value };
        let line = AdvancedLine {
            stat: "item_magicbonus",
            layer: 0,
            value: 25,
            text: "25% Better Chance of Getting Magic Items".to_owned(),
            numbered: true,
            detail: vec![
                part(Source::Item { index: 3 }, 13),
                part(Source::OwnSetBonus { index: 3 }, 12),
            ],
        };
        assert_eq!(
            serde_json::to_string(&AdvancedStatLine::new(line, &NAMES)).expect("serializable"),
            concat!(
                r#"{"stat":"item_magicbonus","layer":0,"#,
                r#""text":"25% Better Chance of Getting Magic Items","value":25,"numbered":true,"#,
                r#""sources":[{"kind":"item","name":"Item 3","itemId":"/Owner#3","pieces":null,"value":13},"#,
                r#"{"kind":"ownSetBonus","name":"Item 3","itemId":"/Owner#3","pieces":null,"value":12}]}"#
            )
        );
    }

    /// The JSON of the skills of a mercenary, before they are given.
    const NO_SKILLS: &str = r#"{"usable":[],"attack":{"skillId":0,"defaultSkillId":0,"level":0,"values":[{"kind":"none","hits":[],"converted":null,"ownDamage":null,"damage":[],"perSecond":null},{"kind":"none","hits":[],"converted":null,"ownDamage":null,"damage":[],"perSecond":null}]},"aura":null}"#;

    #[tag(unit)]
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
        let stats = MercenaryStats::new(
            statistics,
            sources(3),
            vec![advanced(4)],
            DetailedValue::of_defense(defense, &NAMES),
            detailed(2986),
            Some(vec![physical(67, 74)]),
            vec!["/Azula#40".to_owned()],
        );
        assert_eq!(
            serde_json::to_string(&stats).expect("serializable"),
            format!(
                r#"{{"level":94,"base":{},"equipped":{},"equippedSources":{},"advanced":[{}],"defense":{{"base":1559,"withItems":1659,"sources":[{{"kind":"base","name":null,"itemId":null,"pieces":null,"value":1559}},{{"kind":"item","name":"Item 2","itemId":"/Owner#2","pieces":null,"value":100}}]}},"attackRating":{},"damage":[{{"kind":"physical","min":67,"max":74,"seconds":null,"sources":[]}}],"unusableItems":["/Azula#40"],"withSkills":[null,null],"skills":{NO_SKILLS}}}"#,
                json(206),
                json(211),
                sources_json(3),
                advanced_json(4),
                detailed_json(2986)
            )
        );
        // the values with the auras of the weapon set I, then II, of the character
        let sword = |index, with_auras: [Option<i64>; 2]| {
            let weapons = with_auras.map(|rating| HeldWeapon {
                index,
                attack_rating: AttackRating {
                    base: 5,
                    with_items: 11,
                    detail: Vec::new(),
                },
                damage: Vec::new(),
                with_skills: rating.map(|value| HeldWeaponWithSkills {
                    attack_rating: Some(CoreValue {
                        value,
                        detail: Vec::new(),
                    }),
                    damage: None,
                }),
            });
            MercenaryWeaponStats::new(weapons, &NAMES)
        };
        let with_two_swords = MercenaryStats {
            damage: None,
            with_skills: [None, Some(StatsWithSkills::default())],
            two_weapons: Some([sword(2, [Some(20), Some(30)]), sword(1, [None, None])]),
            ..stats
        };
        let json = serde_json::to_string(&with_two_swords).expect("serializable");
        let rating =
            |value| format!(r#"{{"attackRating":{{"value":{value},"sources":[]}},"damage":null}}"#);
        let sword_json = |index, with_skills: &str| {
            format!(
                r#"{{"name":"Item {index}","itemId":"/Owner#{index}","attackRating":{},"damage":[],"withSkills":{with_skills}}}"#,
                detailed_json(11)
            )
        };
        let end = format!(
            r#""damage":null,"unusableItems":["/Azula#40"],"withSkills":[null,{}],"twoWeapons":[{},{}],"skills":{NO_SKILLS}}}"#,
            serde_json::to_string(&StatsWithSkills::default()).expect("serializable"),
            sword_json(2, &format!("[{},{}]", rating(20), rating(30))),
            sword_json(1, "[null,null]")
        );
        assert!(json.ends_with(&end), "{json}");
    }

    #[tag(unit)]
    #[test]
    fn a_skill_is_written_with_its_name_and_its_level() {
        let penetrate = Contribution {
            source: Source::Skill {
                skill_id: 23,
                level: 2,
            },
            value: 471,
        };
        assert_eq!(
            serde_json::to_string(&NAMES.lines(vec![penetrate])).expect("serializable"),
            r#"[{"kind":"skill","name":"Skill 23","itemId":null,"pieces":null,"level":2,"value":471}]"#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_magic_damage_of_a_skill_is_written_with_the_points_of_its_synergies() {
        let hammer = Damage {
            kind: DamageKind::Magic,
            min: 548,
            max: 560,
            frames: None,
            detail: vec![DamagePart {
                source: Source::Synergy {
                    skill_id: 115,
                    points: 20,
                },
                min: 548,
                max: 560,
            }],
        };
        assert_eq!(
            serde_json::to_string(&DamageLine::new(hammer, &NAMES)).expect("serializable"),
            concat!(
                r#"{"kind":"magic","min":548,"max":560,"seconds":null,"#,
                r#""sources":[{"kind":"synergy","name":"Skill 115","itemId":null,"pieces":null,"#,
                r#""points":20,"min":548,"max":560}]}"#
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_passive_bonus_of_an_aura_is_written_like_a_skill_with_the_points_invested() {
        let resist_fire = Contribution {
            source: Source::PassiveAura {
                skill_id: 100,
                level: 23,
                points: 20,
            },
            value: 10,
        };
        assert_eq!(
            serde_json::to_string(&NAMES.lines(vec![resist_fire])).expect("serializable"),
            r#"[{"kind":"skill","name":"Skill 100","itemId":null,"pieces":null,"level":23,"passiveAuraPoints":20,"value":10}]"#
        );
    }

    #[tag(unit)]
    #[test]
    fn an_aura_is_written_like_a_skill_with_its_origin() {
        let aura = |origin| Source::Aura {
            skill_id: 98,
            level: 18,
            origin,
        };
        let line = NAMES.lines(vec![Contribution {
            source: aura(AuraOrigin::Mercenary),
            value: 210,
        }]);
        assert_eq!(
            serde_json::to_string(&line).expect("serializable"),
            r#"[{"kind":"skill","name":"Skill 98","itemId":null,"pieces":null,"level":18,"origin":"mercenary","value":210}]"#
        );
        let damage = Damage {
            kind: DamageKind::Physical,
            min: 5,
            max: 9,
            frames: None,
            detail: [AuraOrigin::Own, AuraOrigin::Item, AuraOrigin::MercenaryItem]
                .map(|origin| DamagePart {
                    source: aura(origin),
                    min: 1,
                    max: 3,
                })
                .into(),
        };
        let part = |origin: &str| {
            format!(
                r#"{{"kind":"skill","name":"Skill 98","itemId":null,"pieces":null,"level":18,"origin":"{origin}","min":1,"max":3}}"#
            )
        };
        assert_eq!(
            serde_json::to_string(&DamageLine::new(damage, &NAMES).sources).expect("serializable"),
            format!(
                "[{},{},{}]",
                part("own"),
                part("item"),
                part("mercenaryItem")
            )
        );
    }

    /// The poison of Venom lasts 10 frames, 0.4 second.
    #[tag(unit)]
    #[test]
    fn a_poison_of_less_than_a_second_is_written_in_tenths_too() {
        let written = |frames| {
            let poison = Damage {
                kind: DamageKind::Poison,
                min: 1,
                max: 2,
                frames: Some(frames),
                detail: Vec::new(),
            };
            serde_json::to_string(&DamageLine::new(poison, &NAMES)).expect("serializable")
        };
        assert_eq!(
            written(10),
            r#"{"kind":"poison","min":1,"max":2,"seconds":0,"tenths":4,"sources":[]}"#
        );
        assert_eq!(
            written(150),
            r#"{"kind":"poison","min":1,"max":2,"seconds":6,"sources":[]}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_values_with_the_skills_are_written_with_the_names_of_the_api_and_null_when_unchanged() {
        let value = |value| CoreValue {
            value,
            detail: base(value),
        };
        let line = AdvancedLine {
            stat: "passive_ltng_mastery",
            layer: 0,
            value: 386,
            text: "+386% to Lightning Skill Damage".to_owned(),
            numbered: true,
            detail: Vec::new(),
        };
        let values = WithSkills {
            max_resistances: Elements {
                cold: Some(value(83)),
                ..Elements::default()
            },
            life: Some(value(3374)),
            mana: Some(value(415)),
            stamina: Some(value(1059)),
            resistances: Elements {
                fire: Some([value(85), value(84), value(52)]),
                ..Elements::default()
            },
            defense: Some(value(354)),
            attack_rating: None,
            damage: Some(vec![Damage {
                kind: DamageKind::Physical,
                min: 9,
                max: 19,
                frames: None,
                detail: Vec::new(),
            }]),
            advanced: vec![line.clone()],
        };
        let json = |value| format!(r#"{{"value":{value},"sources":{}}}"#, base_json(value));
        assert_eq!(
            serde_json::to_string(&StatsWithSkills::new(values, &NAMES)).expect("serializable"),
            format!(
                r#"{{"life":{},"mana":{},"stamina":{},"resistances":{{"fire":[{},{},{}],"cold":null,"lightning":null,"poison":null}},"maxResistances":{{"fire":null,"cold":{},"lightning":null,"poison":null}},"defense":{},"attackRating":null,"damage":[{}],"advanced":[{}]}}"#,
                json(3374),
                json(415),
                json(1059),
                json(85),
                json(84),
                json(52),
                json(83),
                json(354),
                serde_json::to_string(&physical(9, 19)).expect("serializable"),
                serde_json::to_string(&AdvancedStatLine::new(line, &NAMES)).expect("serializable"),
            )
        );
    }
}
