//! The skills with a duration that act on the character that uses them, and for some of them on
//! its mercenary (Shout, Battle Orders, Fade…). The save does not tell which ones are active: a
//! user chooses them ([`AuraChoice::timed`]).
//!
//! A skill gives its `aurastat…` of `skills.txt` to the one it helps. With a target of another
//! state (`auratargetstate`), they go to the enemies, and the character gets its `passivestat…`:
//! the three hexes of the Warlock. Two skills whose states have the same group (`states.txt`)
//! exclude each other, but for a skill and the shape that it asks for.
//!
//! Not counted: what the sheet has no value for (the damage absorbed, the chance to block), and the magic damage of Hex Bane, left out like that of the items.

use std::collections::BTreeSet;
use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::missiles::Missiles;
use d2r_game_data::skill_effects::{SkillEffects, StatFormula};
use d2r_game_data::skill_formulas::{FormulaLevel, Named, evaluate_with_params};
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_game_data::states::States;
use d2r_save::character::Character;

use super::auras::{AuraChoice, character_level};
use super::damage::{hands, held_weapons};
use super::mercenary_skills::mercenary_skills;
use super::passive_lines::has_both_weapons;
use super::selected_skill::learned_level;
use super::skills::{
    CharacterSkill, CharacterSkills, ItemCast, character_skills, mercenary_item_casts,
};
use super::spell_damage::{mastery, param_of};
use super::{Contribution, SkillLevel, Source};
use crate::placement::attributes::{StatTotals, WeaponSet, character_counted_items};

/// The skills with a duration that change a value of the sheet (`skill` of `skills.txt`).
const TIMED_SKILLS: [&str; 27] = [
    "Blaze",
    "Frozen Armor",
    "Shiver Armor",
    "Enchant",
    "Chilling Armor",
    HOLY_SHIELD,
    "Shout",
    "Concentrate",
    "Battle Orders",
    "Berserk",
    "Frenzy",
    BATTLE_COMMAND,
    "Wearwolf",
    "Wearbear",
    "Feral Rage",
    "Maul",
    "Cloak of Shadows",
    "Quickness",
    "Fade",
    "Venom",
    "Consume",
    "Hex Bane",
    "Hex Siphon",
    "Hex Purge",
    // no class has these three: Delirium casts the first one, Metamorphosis the two others
    "Delerium Change",
    "Mark of the Bear",
    "Mark of the Wolf",
];

/// Raises the level of the other skills.
const BATTLE_COMMAND: &str = "Battle Command";
/// Its defense is not among its statistics, and its damage only counts for Smite (`skill` of
/// `skills.txt`).
pub const HOLY_SHIELD: &str = "Holy Shield";
/// The formula of the defense of Holy Shield, "Defense" in its description (`skilldesc.txt`).
const HOLY_SHIELD_DEFENSE: &str = "clc1";

/// The skills whose statistics grow with their charges: their formulas read the number of charges
/// as the level. `calc2` is the highest number.
const CHARGED: [&str; 2] = ["Feral Rage", "Maul"];
const HIGHEST_CHARGE: &str = "clc2";

/// The percent of the whole defense (`itemstatcost.txt`).
const DEFENSE_PERCENT: &str = "skill_armor_percent";

/// The statistics that the sheet has a value for.
const SHEET_STATS: [&str; 22] = [
    "damagepercent",
    "item_tohit_percent",
    DEFENSE_PERCENT,
    "armor_override_percent",
    "fireresist",
    "coldresist",
    "lightresist",
    "poisonresist",
    "damageresist",
    "item_maxhp_percent",
    "item_maxmana_percent",
    "skill_staminapercent",
    "firemindam",
    "firemaxdam",
    "poisonmindam",
    "poisonmaxdam",
    "skill_poison_override_length",
    "lifedrainmindam",
    "item_healafterkill",
    "item_manaafterkill",
    "velocitypercent",
    "attackrate",
];

/// What names a line of the list of the skills with a duration: a skill at the level of the
/// character, or at the level of the item that casts it or holds it in charges. Written `60` for the
/// first one and `60i` for the second one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimedSkillId {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Whether an item gives it.
    pub of_an_item: bool,
}

impl From<i32> for TimedSkillId {
    /// The skill `skill_id` at the level of the character.
    fn from(skill_id: i32) -> Self {
        TimedSkillId {
            skill_id,
            of_an_item: false,
        }
    }
}

/// What ends the identifier of a skill that an item gives.
const OF_AN_ITEM: char = 'i';

impl Display for TimedSkillId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.skill_id)?;
        if self.of_an_item {
            write!(f, "{OF_AN_ITEM}")?;
        }
        Ok(())
    }
}

impl FromStr for TimedSkillId {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let of_the_item = text.strip_suffix(OF_AN_ITEM);
        Ok(TimedSkillId {
            skill_id: of_the_item.unwrap_or(text).parse()?,
            of_an_item: of_the_item.is_some(),
        })
    }
}

/// A skill with a duration that a character can have active.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimedSkill {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Its level with the items, raised by Battle Command when it is active.
    pub level: SkillLevel,
    /// The weapon set whose items give this level: the one shown when both give the same.
    pub weapon_set: WeaponSet,
    /// The item that casts it or holds it in charges, `None` for the skill of the character.
    pub item: Option<ItemCast>,
    /// Whether it acts on the mercenary too.
    pub reaches_the_mercenary: bool,
    /// The other skills of the list that cannot be active with it.
    pub excludes: Vec<TimedSkillId>,
    /// The group of its state (`group` of `states.txt`), `None` for a state without a group.
    pub group: Option<u32>,
    /// The skill that gives the shape it asks for: it only counts when that one is active too. When
    /// the character and an item give this shape, the one that the user chose, or else the first one.
    pub asks_for: Option<TimedSkillId>,
    /// Whether it counts, in the list of [`available_timed_skills`]: it is chosen, with the skill
    /// it asks for, and no chosen skill before it in the list excludes it.
    pub active: bool,
}

impl TimedSkill {
    /// What names it in the list and in a choice.
    pub fn id(&self) -> TimedSkillId {
        TimedSkillId {
            of_an_item: self.item.is_some(),
            ..self.skill_id.into()
        }
    }
}

/// The skills of a character with the items of each weapon set, those of the set shown first.
type LevelsOfTheSets = [(WeaponSet, CharacterSkills); 2];

/// The skills that `levels` gives for each weapon set, `shown` being the one shown.
fn of_both_sets(
    shown: WeaponSet,
    levels: &dyn Fn(WeaponSet) -> CharacterSkills,
) -> LevelsOfTheSets {
    let other = match shown {
        WeaponSet::First => WeaponSet::Second,
        WeaponSet::Second => WeaponSet::First,
    };
    [shown, other].map(|set| (set, levels(set)))
}

/// The skills of `character` with each weapon set, `shown` being the one shown, without any skill
/// with a duration active.
fn without_timed_skills(
    kind: GameKind,
    character: &Character,
    shown: WeaponSet,
) -> LevelsOfTheSets {
    let skills = SkillsAndClasses::game(kind);
    of_both_sets(shown, &|set| character_skills(kind, skills, character, set))
}

/// A skill that a character has, or that one of its items gives.
struct Given {
    skill_id: i32,
    level: SkillLevel,
    /// The weapon set that gives this level.
    weapon_set: WeaponSet,
    /// The item, `None` for the skill of the character.
    item: Option<ItemCast>,
}

impl Given {
    fn id(&self) -> TimedSkillId {
        TimedSkillId {
            skill_id: self.skill_id,
            of_an_item: self.item.is_some(),
        }
    }
}

/// The skill `skill_id` of the character at the highest level of the two weapon sets of `sets`, the
/// one shown when both give the same. `None` without a level.
fn of_the_character(sets: &LevelsOfTheSets, skill_id: i32) -> Option<Given> {
    // the last one of the same level counts: the set shown
    let learned = sets.iter().rev().flat_map(|(set, levels)| {
        let learned = levels.class.iter().chain(&levels.items);
        learned.map(|skill| (*set, skill))
    });
    learned
        .filter(|(_, skill)| skill.skill_id == skill_id && skill.level.with_items > 0)
        .max_by_key(|(_, skill)| skill.level.with_items)
        .map(|(weapon_set, skill)| Given {
            skill_id,
            level: skill.level.clone(),
            weapon_set,
            item: None,
        })
}

/// The skill `skill_id` of the items of `sets`: at the highest level, then with the highest chance,
/// then of the first item, those of the set shown first. `None` when no item gives it.
fn of_the_items(sets: &LevelsOfTheSets, skill_id: i32) -> Option<Given> {
    let casts = sets
        .iter()
        .flat_map(|(set, levels)| levels.casts.iter().map(|cast| (*set, cast)));
    let casts: Vec<(WeaponSet, &ItemCast)> = casts
        .filter(|(_, cast)| cast.skill_id == skill_id)
        .collect();
    // the last one counts among those that are the same
    let best = casts.into_iter().rev();
    best.max_by_key(|(_, cast)| (cast.level, cast.chance))
        .map(|(weapon_set, cast)| Given {
            skill_id,
            level: SkillLevel {
                base: 0,
                with_items: cast.level,
                detail: vec![Contribution {
                    source: cast.source.clone(),
                    value: cast.level,
                }],
            },
            weapon_set,
            item: Some(cast.clone()),
        })
}

/// The skills with a duration of `sets`: those of the class in the order of the save, then the other
/// ones by identifier. The one of an item comes after the same one of the character.
fn given_skills(skills: &SkillsAndClasses, sets: &LevelsOfTheSets) -> Vec<Given> {
    let [(_, shown), (_, other)] = sets;
    let of_the_class: Vec<i32> = shown.class.iter().map(|skill| skill.skill_id).collect();
    let raised = shown.items.iter().chain(&other.items);
    let casts = shown.casts.iter().chain(&other.casts);
    let more: BTreeSet<i32> = raised
        .map(|skill| skill.skill_id)
        .chain(casts.map(|cast| cast.skill_id))
        .filter(|id| !of_the_class.contains(id))
        .collect();
    let lasts = |id: &i32| {
        let named = skills.skill(*id);
        named.is_some_and(|named| TIMED_SKILLS.contains(&named.skill.as_str()))
    };
    let ids = of_the_class.into_iter().chain(more).filter(lasts);
    ids.flat_map(|id| [of_the_character(sets, id), of_the_items(sets, id)])
        .flatten()
        .collect()
}

/// The skills with a duration that `character` can have active while it shows its weapon set I,
/// then II: those of its class in the order of the save, then those that its items give. A skill that
/// the character has and that an item casts by itself or holds in charges is there twice. A skill
/// stays active after a change of weapons, so one weapon set that gives it is enough, and its level is
/// that of the set that gives the highest one. One that asks for a shield or for a weapon is there
/// only when the character holds it with the set shown, and one that asks for a shape only with the
/// skill of this shape. Those that `choice` makes active are marked.
pub fn available_timed_skills(
    kind: GameKind,
    character: &Character,
    choice: &AuraChoice,
) -> [Vec<TimedSkill>; 2] {
    let of_the_set_shown =
        |sets: &LevelsOfTheSets| listed(kind, Some(character), sets, &choice.timed);
    let mut sets = of_both_sets(WeaponSet::First, &|set| {
        levels_with(kind, character, set, choice)
    });
    let first = of_the_set_shown(&sets);
    sets.reverse();
    [first, of_the_set_shown(&sets)]
}

/// The skills with a duration that the items worn by the mercenary of `character` cast by themselves,
/// by identifier. They act on the mercenary alone. Those that `choice` makes active are marked. None
/// without a known mercenary.
pub fn available_mercenary_timed_skills(
    kind: GameKind,
    character: &Character,
    choice: &AuraChoice,
) -> Vec<TimedSkill> {
    let sets = casts_of_the_mercenary(kind, character);
    let mut skills = listed(kind, None, &sets, &choice.mercenary_timed);
    for skill in &mut skills {
        skill.reaches_the_mercenary = true;
    }
    skills
}

/// What the items worn by the mercenary of `character` cast, as the skills of a character without any
/// point. A mercenary has one weapon set.
fn casts_of_the_mercenary(kind: GameKind, character: &Character) -> LevelsOfTheSets {
    let casts = CharacterSkills {
        casts: mercenary_item_casts(kind, character),
        ..CharacterSkills::default()
    };
    [
        (WeaponSet::First, casts),
        (WeaponSet::Second, CharacterSkills::default()),
    ]
}

/// The skills with a duration of `caster` among its skills `sets`. Those that the choice `chosen`
/// makes active are marked. `caster` is a character, `None` for the mercenary.
fn listed(
    kind: GameKind,
    caster: Option<&Character>,
    sets: &LevelsOfTheSets,
    chosen: &BTreeSet<TimedSkillId>,
) -> Vec<TimedSkill> {
    let counted = active(kind, caster, sets, chosen);
    let counted: BTreeSet<TimedSkillId> = counted.iter().map(TimedSkill::id).collect();
    let mut listed = timed_skills(kind, caster, sets, chosen, &|_| true);
    for skill in &mut listed {
        skill.active = counted.contains(&skill.id());
    }
    listed
}

/// The skills with a duration of `caster` among its skills `sets`, as if it only had those that
/// `counts`. A shape that two of them give is asked of the one that `chosen` holds, or else of the
/// first one.
fn timed_skills(
    kind: GameKind,
    caster: Option<&Character>,
    sets: &LevelsOfTheSets,
    chosen: &BTreeSet<TimedSkillId>,
    counts: &dyn Fn(TimedSkillId) -> bool,
) -> Vec<TimedSkill> {
    let skills = SkillsAndClasses::game(kind);
    let group = |effects: &SkillEffects| States::game(kind).group(&effects.aura_state);
    let [(shown, _), _] = *sets;
    let given: Vec<(Given, &SkillEffects, &[String])> = given_skills(skills, sets)
        .into_iter()
        .filter(|given| counts(given.id()))
        .filter(|given| {
            // an item of the mercenary casts its skill by itself, whatever its hands hold
            caster.is_none_or(|character| {
                holds_what_it_asks_for(kind, character, shown, given.skill_id)
            })
        })
        .filter_map(|given| {
            let effects = skills.skill_effects(given.skill_id)?;
            let asked = &skills.skill_use(given.skill_id)?.states[..];
            Some((given, effects, asked))
        })
        .collect();
    let asks = |asked: &[String], effects: &SkillEffects| asked.contains(&effects.aura_state);
    let mut timed: Vec<TimedSkill> = given
        .iter()
        .map(|(skill, effects, asked)| {
            let others = given.iter();
            let excluded = others.filter(|(other, others_effects, others_asked)| {
                let is_the_same_skill = other.skill_id == skill.skill_id;
                let has_the_same_group = group(effects).is_some()
                    && group(effects) == group(others_effects)
                    && !asks(asked, others_effects)
                    && !asks(others_asked, effects);
                other.id() != skill.id() && (is_the_same_skill || has_the_same_group)
            });
            let shapes = given.iter().filter(|(_, others, _)| asks(asked, others));
            let shapes: Vec<TimedSkillId> = shapes.map(|(shape, ..)| shape.id()).collect();
            let asked_for = shapes.iter().find(|shape| chosen.contains(shape));
            let timed = TimedSkill {
                skill_id: skill.skill_id,
                level: skill.level.clone(),
                weapon_set: skill.weapon_set,
                item: skill.item.clone(),
                reaches_the_mercenary: effects.aura_target_state == effects.aura_state,
                excludes: excluded.map(|(other, ..)| other.id()).collect(),
                group: group(effects),
                asks_for: asked_for.or(shapes.first()).copied(),
                active: false,
            };
            (timed, asked.is_empty())
        })
        .filter(|(timed, asks_for_none)| *asks_for_none || timed.asks_for.is_some())
        .map(|(timed, _)| timed)
        .collect();
    // a skill whose shape is not there is not in the list, so no other one excludes it
    let there: BTreeSet<TimedSkillId> = timed.iter().map(TimedSkill::id).collect();
    for skill in &mut timed {
        skill.excludes.retain(|other| there.contains(other));
    }
    timed
}

/// Whether `character` holds with `weapon_set` the shield or the weapon that the skill `skill_id`
/// asks for. A skill that hits asks for nothing, its bonus stays after the hit, but for one that uses
/// both hands: Frenzy asks for a weapon in each hand.
fn holds_what_it_asks_for(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    skill_id: i32,
) -> bool {
    let tables = CodecTables::game(kind);
    SkillsAndClasses::game(kind)
        .skill_use(skill_id)
        .is_some_and(|skill_use| {
            let [asked, other_hand] = &skill_use.weapon_types;
            // most skills ask for nothing: the items are not read for them
            let holds_one = || {
                let counted = character_counted_items(kind, character, weapon_set);
                let mut held = counted
                    .iter()
                    .filter(|(_, item)| hands(weapon_set).contains(&item.body_location))
                    .filter_map(|(_, item)| tables.item(&item.code));
                held.any(|base| {
                    let is = |root: &String| tables.is_type(&base.type_code, root);
                    asked.allowed.iter().any(is) && !asked.refused.iter().any(is)
                })
            };
            let asks_for_one = !asked.allowed.is_empty() && skill_use.weapon_share.is_none();
            let holds_both = || {
                let weapons = held_weapons(kind, character, weapon_set);
                has_both_weapons(tables, &weapons, skill_use)
            };
            (!asks_for_one || holds_one()) && (other_hand.allowed.is_empty() || holds_both())
        })
}

/// The skills with a duration of `caster` among its skills `sets` that the choice `chosen` makes
/// active, in their order. Among those that exclude each other, the first one counts. One that asks
/// for a shape does not count without it.
fn active(
    kind: GameKind,
    caster: Option<&Character>,
    sets: &LevelsOfTheSets,
    chosen: &BTreeSet<TimedSkillId>,
) -> Vec<TimedSkill> {
    // the scan of every save calls it without a choice
    if chosen.is_empty() {
        return Vec::new();
    }
    let is_chosen = |id: TimedSkillId| chosen.contains(&id);
    let mut active: Vec<TimedSkill> = Vec::new();
    for skill in timed_skills(kind, caster, sets, chosen, &is_chosen) {
        let is_excluded = active
            .iter()
            .any(|kept| kept.excludes.contains(&skill.id()));
        // the shape is before the skills that ask for it: another one can have excluded it
        let is_active = |shape: TimedSkillId| active.iter().any(|kept| kept.id() == shape);
        if !is_excluded && skill.asks_for.is_none_or(is_active) {
            active.push(skill);
        }
    }
    active
}

/// What Battle Command adds to the level of each other skill of `character`, whatever the weapon
/// set, and of its mercenary; `None` when `choice` does not make it active or when neither weapon
/// set gives it.
fn battle_command(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> Option<Contribution> {
    let skills = SkillsAndClasses::game(kind);
    let command = skills.skill_named(BATTLE_COMMAND)?.id;
    // most characters have no active skill: the levels of the other set are not calculated then
    let mut chosen = choice.timed.iter();
    let id = chosen.find(|chosen| chosen.skill_id == command)?.skill_id;
    let sets = without_timed_skills(kind, character, weapon_set);
    let skill = active(kind, Some(character), &sets, &choice.timed)
        .into_iter()
        .find(|skill| skill.skill_id == id)?;
    let effects = skills.skill_effects(id)?;
    let level = formula_level(&skill.level);
    let levels = effects.aura_stats.first()?;
    Some(Contribution {
        source: Source::Skill {
            skill_id: id,
            level: level.with_items,
        },
        value: levels.value(&effects.numbers, level, &|_| None)?,
    })
}

/// Adds the levels that `command`, Battle Command, gives to each skill of `skills` that has a
/// level, but to itself.
fn raise(skills: &mut [CharacterSkill], command: &Contribution) {
    let is_itself =
        |id: i32| matches!(command.source, Source::Skill { skill_id, .. } if skill_id == id);
    for CharacterSkill { skill_id, level } in skills {
        if level.with_items > 0 && !is_itself(*skill_id) {
            level.with_items += command.value;
            level.detail.push(command.clone());
        }
    }
}

/// The skill levels of `character` with the items of `weapon_set`, raised by Battle Command when
/// `choice` makes it active.
pub(super) fn levels_with(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> CharacterSkills {
    let skills = SkillsAndClasses::game(kind);
    let mut levels = character_skills(kind, skills, character, weapon_set);
    if let Some(command) = battle_command(kind, character, weapon_set, choice) {
        raise(&mut levels.class, &command);
        raise(&mut levels.items, &command);
    }
    levels
}

/// The skills of the mercenary of `character` at their levels with the items it wears, raised by
/// Battle Command of the character when `choice` makes it active, `weapon_set` being the set shown.
pub(super) fn mercenary_skills_with(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
) -> Vec<CharacterSkill> {
    let mut skills = mercenary_skills(kind, character);
    if let Some(command) = battle_command(kind, character, weapon_set, choice) {
        raise(&mut skills, &command);
    }
    skills
}

/// The level at which the skill `skill_id` of `character` counts with the items of `weapon_set`: an
/// active Battle Command of `choice` raises it. `None` without a level, as for Attack.
pub fn counted_level(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    skill_id: i32,
) -> Option<i64> {
    let levels = levels_with(kind, character, weapon_set, choice);
    learned_level(&levels, skill_id).map(|level| level.with_items)
}

/// The same for a skill of the mercenary of `character`, `weapon_set` being the set shown of the
/// character. `None` for a skill that it does not have.
pub fn counted_level_of_the_mercenary(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    choice: &AuraChoice,
    skill_id: i32,
) -> Option<i64> {
    let hired = mercenary_skills_with(kind, character, weapon_set, choice);
    let skill = hired.into_iter().find(|skill| skill.skill_id == skill_id);
    skill.map(|skill| skill.level.with_items)
}

/// The levels of `level`, as the formulas read them.
fn formula_level(level: &SkillLevel) -> FormulaLevel {
    FormulaLevel {
        base: level.base,
        with_items: level.with_items,
    }
}

/// A character with skills with a duration.
pub(super) struct TimedCaster<'a> {
    pub(super) kind: GameKind,
    pub(super) character: &'a Character,
    pub(super) weapon_set: WeaponSet,
    /// The percent that a statistic of `itemstatcost.txt` gives to the damage of an element, with
    /// the items of the weapon set shown.
    pub(super) percent: &'a dyn Fn(&str) -> i64,
}

impl TimedCaster<'_> {
    /// What each skill with a duration that `choice` makes active gives to the character, a source
    /// per skill.
    pub(super) fn bonuses(&self, choice: &AuraChoice) -> Vec<(Source, StatTotals)> {
        by_source(self.of_the_character(choice))
    }

    /// What those that reach the mercenary give to it, and those that its own items cast. A skill that
    /// comes from both counts once, at its highest level.
    pub(super) fn bonuses_of_the_mercenary(
        &self,
        choice: &AuraChoice,
    ) -> Vec<(Source, StatTotals)> {
        let mut active = self.of_the_character(choice);
        active.retain(|(skill, _)| skill.reaches_the_mercenary);
        for of_an_item in self.of_the_items_of_the_mercenary(choice) {
            let mut kept = active.iter_mut();
            match kept.find(|(skill, _)| skill.skill_id == of_an_item.0.skill_id) {
                Some(kept) => {
                    let both = [of_an_item, kept.clone()].into_iter();
                    let highest = both.max_by_key(|(skill, _)| skill.level.with_items);
                    *kept = highest.expect("two lines");
                }
                None => active.push(of_an_item),
            }
        }
        by_source(active)
    }

    /// The active skills of the character, with what they give.
    fn of_the_character(&self, choice: &AuraChoice) -> Vec<(TimedSkill, StatTotals)> {
        let TimedCaster {
            kind,
            character,
            weapon_set,
            ..
        } = *self;
        if choice.timed.is_empty() {
            return Vec::new();
        }
        let sets = of_both_sets(weapon_set, &|set| levels_with(kind, character, set, choice));
        self.with_totals(active(kind, Some(character), &sets, &choice.timed), &sets)
    }

    /// The active skills that the items of the mercenary cast, with what they give.
    fn of_the_items_of_the_mercenary(&self, choice: &AuraChoice) -> Vec<(TimedSkill, StatTotals)> {
        if choice.mercenary_timed.is_empty() {
            return Vec::new();
        }
        let sets = casts_of_the_mercenary(self.kind, self.character);
        self.with_totals(
            active(self.kind, None, &sets, &choice.mercenary_timed),
            &sets,
        )
    }

    /// The skills `active` of `sets` with what they give, those without a value of the sheet left
    /// out.
    fn with_totals(
        &self,
        active: Vec<TimedSkill>,
        sets: &LevelsOfTheSets,
    ) -> Vec<(TimedSkill, StatTotals)> {
        active
            .into_iter()
            .filter_map(|skill| {
                let totals = self.totals(&skill, sets)?;
                Some((skill, totals))
            })
            .filter(|(_, totals)| *totals != StatTotals::default())
            .collect()
    }

    /// What `skill` gives to those it helps, calculated with the levels of `sets` of the weapon set
    /// that gives it.
    fn totals(&self, skill: &TimedSkill, sets: &LevelsOfTheSets) -> Option<StatTotals> {
        let tables = CodecTables::game(self.kind);
        let skills = SkillsAndClasses::game(self.kind);
        let name = skills.skill(skill.skill_id)?.skill.as_str();
        let effects = skills.skill_effects(skill.skill_id)?;
        let level = formula_level(&skill.level);
        let mut given = sets.iter();
        let (_, levels) = given.find(|(set, _)| *set == skill.weapon_set)?;
        let of_another = |name: &str| character_level(skills, levels, name);
        let missiles = Missiles::game(self.kind);
        let param = |named: Named, number| param_of(skills, missiles, named, number);
        let evaluated = |formula: &str, level| {
            evaluate_with_params(formula, &effects.numbers, level, &of_another, &param)
        };
        let level = if CHARGED.contains(&name) {
            FormulaLevel {
                with_items: evaluated(HIGHEST_CHARGE, level)?,
                ..level
            }
        } else {
            level
        };
        let element = skills.skill_element(skill.skill_id);
        let percent = element.map_or(0, |element| (self.percent)(mastery(element)));
        // the damage of its element, in 256ths, raised by the percents of this element
        let raised = |formula: &str| Some(evaluated(formula, level)? * (100 + percent) / 100);
        let value = |line: &StatFormula| match line.formula.as_str() {
            "enma" => Some(raised("enms")? / 256),
            "exma" => Some(raised("exms")? / 256),
            formula @ ("enms" | "exms") => raised(formula),
            "edma" => effects.element_length.at(level.with_items),
            formula => evaluated(formula, level),
        };
        let defense = StatFormula {
            stat: DEFENSE_PERCENT.to_owned(),
            formula: HOLY_SHIELD_DEFENSE.to_owned(),
        };
        let more = (name == HOLY_SHIELD).then_some(&defense);
        let totals = own_statistics(effects)
            .iter()
            .chain(more)
            .filter_map(|line| {
                // Cloak of Shadows raises the whole defense by the statistic of an armour
                let stat = match line.stat.as_str() {
                    "item_armor_percent" => DEFENSE_PERCENT,
                    stat => stat,
                };
                let stat = SHEET_STATS
                    .contains(&stat)
                    .then(|| tables.stat_id(stat))??;
                Some((stat, value(line)?))
            })
            .filter(|&(_, value)| value != 0)
            .collect();
        Some(totals)
    }
}

/// What the skills `active` give, each one as a source.
fn by_source(active: Vec<(TimedSkill, StatTotals)>) -> Vec<(Source, StatTotals)> {
    let active = active.into_iter();
    active
        .map(|(skill, totals)| {
            let source = Source::Skill {
                skill_id: skill.skill_id,
                level: skill.level.with_items,
            };
            (source, totals)
        })
        .collect()
}

/// The statistics that a skill of effects `effects` gives to the one that uses it: those of its
/// state, or its passive ones when its state is for the enemies or gives none (Blaze).
fn own_statistics(effects: &SkillEffects) -> &[StatFormula] {
    let target = &effects.aura_target_state;
    let is_for_the_enemies = !target.is_empty() && *target != effects.aura_state;
    if is_for_the_enemies || effects.aura_stats.is_empty() {
        &effects.passive_stats
    } else {
        &effects.aura_stats
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::mercenaries::Mercenaries;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;

    use super::{
        SHEET_STATS, TIMED_SKILLS, TimedCaster, TimedSkill, TimedSkillId,
        available_mercenary_timed_skills, available_timed_skills, counted_level,
        counted_level_of_the_mercenary, levels_with,
    };
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::advanced::AdvancedLine;
    use crate::statistics::auras::{AuraChoice, AuraOrigin};
    use crate::statistics::damage::{Damage, DamageKind};
    use crate::statistics::passive_chances::character_passive_chances;
    use crate::statistics::passive_lines::character_passive_lines;
    use crate::statistics::selected_skill::{SelectedSkill, character_selected_skill};
    use crate::statistics::skills::CastTrigger;
    use crate::statistics::with_skills::{
        ValueWithSkills, WithSkills, character_with_skills, mercenary_with_skills,
    };
    use crate::statistics::{Contribution, Source};

    const BOTH: [GameKind; 2] = [GameKind::Expansion, GameKind::Warlock];

    /// Classes (`Character.class_id`).
    const AMAZON: u8 = 0;
    const SORCERESS: u8 = 1;
    const PALADIN: u8 = 3;
    const BARBARIAN: u8 = 4;
    const DRUID: u8 = 5;
    const ASSASSIN: u8 = 6;
    const WARLOCK: u8 = 7;

    /// Slots of the equipment.
    const RIGHT: u8 = 4;
    const LEFT: u8 = 5;
    const RING: u8 = 6;
    const HEAD: u8 = 1;
    const NECK: u8 = 2;
    const TORSO: u8 = 3;
    const BELT: u8 = 8;

    /// The right hand of the weapon set II.
    const SECOND_RIGHT: u8 = 11;

    /// Statistics of `itemstatcost.txt`: `poisonmindam`, `poisonmaxdam`, `poisonlength`,
    /// `item_nonclassskill`, `passive_fire_mastery` and `passive_pois_mastery`.
    const POISON_MIN: i32 = 57;
    const POISON_MAX: i32 = 58;
    const POISON_LENGTH: i32 = 59;
    const OTHER_SKILL: i32 = 97;
    /// `item_skillonkill`, `item_skillonhit`, `item_skillongethit` and `item_charged_skill`.
    const ON_KILL: i32 = 196;
    const ON_STRIKING: i32 = 198;
    const WHEN_STRUCK: i32 = 201;
    const CHARGES: i32 = 204;
    const FIRE_SKILL_DAMAGE: i32 = 329;
    const POISON_SKILL_DAMAGE: i32 = 332;

    /// The identifier of the skill `name`.
    fn id(name: &str) -> i32 {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        skills.skill_named(name).expect(name).id
    }

    /// The names of the skills `ids`.
    fn names(ids: impl IntoIterator<Item = i32>) -> Vec<&'static str> {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        let ids = ids.into_iter();
        ids.map(|id| skills.skill(id).expect("a skill").skill.as_str())
            .collect()
    }

    /// An item `code` worn on the slot `body_location`, of statistics `(id, layer, value)`.
    fn worn(code: &str, body_location: u8, stats: &[(i32, i32, i32)]) -> Item {
        let stats = stats.iter();
        Item {
            code: code.to_owned(),
            stats: stats
                .map(|&(id, layer, value)| ItemStat { id, layer, value })
                .collect(),
            mode: Mode::Equipped,
            body_location,
            ..Item::new(0)
        }
    }

    /// A character of class `class_id` and of level 90, of 200 strength and 100 dexterity, with the
    /// points `points` in its skills, wearing `items`.
    fn character(class_id: u8, points: &[(&str, u8)], items: Vec<Item>) -> Character {
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(class_id);
        let points: Vec<(i32, u8)> = points.iter().map(|&(name, n)| (id(name), n)).collect();
        let points_of = |skill: i32| points.iter().find(|&&(id, _)| id == skill);
        Character {
            class_id,
            level: 90,
            strength: 200,
            dexterity: 100,
            skills: std::array::from_fn(|index| {
                let skill = ids.get(index).and_then(|&id| points_of(id));
                skill.map_or(0, |&(_, n)| n)
            }),
            items,
            ..Character::default()
        }
    }

    /// The skills `names` active, without any aura.
    fn choice(names: &[&str]) -> AuraChoice {
        AuraChoice {
            timed: names.iter().map(|name| id(name).into()).collect(),
            ..AuraChoice::default()
        }
    }

    /// The skills with a duration of `character` in the kind of game `kind`.
    fn available(kind: GameKind, character: &Character) -> Vec<TimedSkill> {
        let [first, _] = available_timed_skills(kind, character, &AuraChoice::default());
        first
    }

    /// The values of `character` in the kind of game `kind`, the skills `names` active.
    fn values(kind: GameKind, character: &Character, names: &[&str]) -> WithSkills {
        let set = WeaponSet::First;
        character_with_skills(kind, character, set, &choice(names), Language::En)
            .unwrap_or_default()
    }

    /// The skills that give a part of a value of `values`, those of the advanced statistics
    /// included, in the order of their identifiers.
    fn sources(values: &WithSkills) -> Vec<&'static str> {
        let given = [
            &values.life,
            &values.stamina,
            &values.defense,
            &values.attack_rating,
        ];
        let details = given.into_iter().flatten().map(|value| &value.detail);
        let details = details.chain(values.advanced.iter().map(|line| &line.detail));
        let sources = details.flatten().map(|part| &part.source);
        let damages = values
            .damage
            .iter()
            .flatten()
            .flat_map(|damage| &damage.detail);
        let ids =
            sources
                .chain(damages.map(|part| &part.source))
                .filter_map(|source| match source {
                    Source::Skill { skill_id, .. } => Some(*skill_id),
                    _ => None,
                });
        names(ids.collect::<std::collections::BTreeSet<i32>>())
    }

    /// The minimum, the maximum and the length of the damage of `kind` among `damages`.
    fn bounds(damages: Option<&Vec<Damage>>, kind: DamageKind) -> Option<(i64, i64, Option<i64>)> {
        let mut damages = damages?.iter();
        let damage = damages.find(|damage| damage.kind == kind)?;
        Some((damage.min, damage.max, damage.seconds()))
    }

    /// Every skill of a class that puts a state on its user and gives statistics, but for the auras
    /// and the skills of the list. A new skill of the game shows here: it goes in the list, or here
    /// with the reason.
    #[tag(unit)]
    #[test]
    fn the_skills_of_a_state_that_do_not_count_are_these() {
        let of_the_expansion = [
            // a summon has these statistics
            "Dopplezon",
            // the damage absorbed: no value of the sheet
            "Bone Armor",
            // a summon
            "IronGolem",
            // the damage absorbed: no value of the sheet
            "Cyclone Armor",
            // the charges of the Assassin: they go to the finishing move
            "Tiger Strike",
            "Fists of Fire",
            "Cobra Strike",
            // a summon
            "Shadow Warrior",
            "Claws of Thunder",
            "Blades of Ice",
            "Shadow Master",
            "Royal Strike",
        ];
        let of_the_warlock = [
            // the demon has these statistics
            "Summon Goatman",
            "Summon Tainted",
            "Summon Defiler",
            "Engorge",
            "Bind Demon",
            // the damage absorbed: no value of the sheet
            "Psychic Ward",
            // the enemies have these statistics
            "Sigil Lethargy",
            "Sigil Rancor",
        ];
        for (kind, more) in [
            (GameKind::Expansion, &[][..]),
            (GameKind::Warlock, &of_the_warlock[..]),
        ] {
            let skills = SkillsAndClasses::game(kind);
            let ids = (0..8).flat_map(|class_id| skills.class_skill_ids(class_id));
            let left_out = ids.filter(|&id| {
                let effects = skills.skill_effects(id).expect("a skill of a class");
                let gives = !effects.aura_stats.is_empty() || !effects.passive_stats.is_empty();
                let has_state = !effects.aura_state.is_empty() && !effects.aura;
                gives && has_state && !TIMED_SKILLS.contains(&names([id])[0])
            });
            // Plague Poppy, a summon, only pierces an immunity in one kind of game
            let left_out: Vec<&str> = names(left_out)
                .into_iter()
                .filter(|name| *name != "Plague Poppy")
                .collect();
            assert_eq!(left_out, [&of_the_expansion[..], more].concat(), "{kind:?}");
        }
    }

    /// Every skill of the list changes a value of the sheet, in the kinds of game that have it.
    #[tag(unit)]
    #[test]
    fn every_skill_of_the_list_changes_a_value() {
        for kind in BOTH {
            let skills = SkillsAndClasses::game(kind);
            let mut without = Vec::new();
            for name in TIMED_SKILLS {
                // a skill that an item gives, whatever the class
                let ring = |name| worn("rin", RING, &[(OTHER_SKILL, id(name), 5)]);
                let shape = match name {
                    "Feral Rage" | "Mark of the Wolf" => "Wearwolf",
                    "Maul" | "Mark of the Bear" => "Wearbear",
                    name => name,
                };
                let defense = worn("rin", RING + 1, &[(31, 0, 100)]);
                let sword = worn("ssd", RIGHT, &[]);
                let items = vec![ring(name), ring(shape), defense, sword, other_hand(name)];
                let mut wearer = character(SORCERESS, &[], items);
                (wearer.max_life, wearer.max_mana) = (100 * 256, 100 * 256);
                let with = values(kind, &wearer, &[name, shape]);
                let is_given = sources(&with).contains(&name);
                if !is_given && skills.skill_named(name).is_some() {
                    without.push(name);
                }
            }
            // it raises the levels of the others: its wearer has no other one
            assert_eq!(without, ["Battle Command"], "{kind:?}");
        }
    }

    /// The item of the left hand that the skill `name` asks for beside a sword.
    fn other_hand(name: &str) -> Item {
        let code = if name == "Frenzy" { "ssd" } else { "buc" };
        worn(code, LEFT, &[])
    }

    /// The statistics that the skill `name` gives to a character of class `class_id`, with the
    /// points `points` in its skills, the skills `names` active, a sword in the right hand and what `name` asks for in
    /// the other one.
    fn given(
        kind: GameKind,
        class_id: u8,
        points: &[(&str, u8)],
        names: &[&str],
        name: &str,
    ) -> Vec<(&'static str, i64)> {
        let in_hand = vec![worn("ssd", RIGHT, &[]), other_hand(name)];
        let character = character(class_id, points, in_hand);
        let (set, choice) = (WeaponSet::First, choice(names));
        let caster = TimedCaster {
            kind,
            character: &character,
            weapon_set: set,
            percent: &|_| 0,
        };
        let is_it = |source: &Source| matches!(source, Source::Skill { skill_id, .. } if *skill_id == id(name));
        let bonuses = caster.bonuses(&choice).into_iter();
        let mut bonuses = bonuses.filter(|(source, _)| is_it(source));
        let totals = bonuses.next().map(|(_, totals)| totals).unwrap_or_default();
        let value = |stat: &'static str| {
            let stat_id = CodecTables::game(kind).stat_id(stat).expect("a stat");
            (stat, totals.get(stat_id))
        };
        let values = SHEET_STATS.into_iter().map(value);
        values.filter(|&(_, value)| value != 0).collect()
    }

    /// The statistics of each skill of the list at level 1 then at level 20, without any other
    /// point, computed by hand from its row of `skills.txt`.
    #[tag(unit)]
    #[test]
    fn each_skill_gives_its_statistics_at_level_1_and_at_level_20() {
        type Lines = &'static [(&'static str, i64, i64)];
        const ARMOR: &str = "skill_armor_percent";
        const RATING: &str = "item_tohit_percent";
        const LIFE: &str = "item_maxhp_percent";
        const MOVE: &str = "velocitypercent";
        const ATTACK: &str = "attackrate";
        let of_both: [(u8, &str, Lines); 20] = [
            (SORCERESS, "Blaze", &[(MOVE, 2, 40)]),
            (BARBARIAN, "Frenzy", &[(MOVE, 47, 171), (ATTACK, 7, 42)]),
            (ASSASSIN, "Quickness", &[(MOVE, 23, 61), (ATTACK, 21, 52)]),
            (SORCERESS, "Frozen Armor", &[(ARMOR, 30, 125)]),
            (SORCERESS, "Shiver Armor", &[(ARMOR, 45, 159)]),
            (
                SORCERESS,
                "Enchant",
                &[
                    (RATING, 20, 191),
                    ("firemindam", 8, 68),
                    ("firemaxdam", 10, 89),
                ],
            ),
            (SORCERESS, "Chilling Armor", &[(ARMOR, 60, 231)]),
            (PALADIN, "Holy Shield", &[(ARMOR, 25, 310)]),
            (BARBARIAN, "Shout", &[(ARMOR, 100, 290)]),
            (BARBARIAN, "Concentrate", &[(ARMOR, 100, 290)]),
            (
                BARBARIAN,
                "Battle Orders",
                &[
                    (LIFE, 35, 92),
                    ("item_maxmana_percent", 35, 92),
                    ("skill_staminapercent", 35, 92),
                ],
            ),
            (
                BARBARIAN,
                "Berserk",
                &[("armor_override_percent", -100, -100)],
            ),
            // the levels of the other skills are not among the statistics
            (BARBARIAN, "Battle Command", &[]),
            (
                DRUID,
                "Wearwolf",
                &[
                    (RATING, 50, 335),
                    (LIFE, 25, 25),
                    ("skill_staminapercent", 25, 25),
                    (ATTACK, 20, 68),
                ],
            ),
            (
                DRUID,
                "Wearbear",
                &[("damagepercent", 55, 340), (ARMOR, 40, 230), (LIFE, 75, 75)],
            ),
            // 3 then 13 charges
            (
                DRUID,
                "Feral Rage",
                &[("lifedrainmindam", 12, 52), (MOVE, 31, 55)],
            ),
            (
                DRUID,
                "Maul",
                &[("damagepercent", 90, 390), (ATTACK, 9, 39)],
            ),
            (ASSASSIN, "Cloak of Shadows", &[(ARMOR, 10, 67)]),
            (
                ASSASSIN,
                "Fade",
                &[
                    ("fireresist", 19, 64),
                    ("coldresist", 19, 64),
                    ("lightresist", 19, 64),
                    ("poisonresist", 19, 64),
                    ("damageresist", 1, 20),
                ],
            ),
            // in 256ths of a point per frame
            (
                ASSASSIN,
                "Venom",
                &[
                    ("poisonmindam", 24 * 64, 170 * 64),
                    ("poisonmaxdam", 32 * 64, 178 * 64),
                    ("skill_poison_override_length", 10, 10),
                ],
            ),
        ];
        let of_the_warlock: [(u8, &str, Lines); 4] = [
            (WARLOCK, "Consume", &[(LIFE, 5, 24), (MOVE, 15, 40)]),
            (WARLOCK, "Hex Bane", &[(RATING, 20, 191)]),
            (
                WARLOCK,
                "Hex Siphon",
                &[
                    (RATING, 20, 191),
                    ("item_healafterkill", 1, 20),
                    ("item_manaafterkill", 1, 20),
                ],
            ),
            (WARLOCK, "Hex Purge", &[(RATING, 20, 191), (ATTACK, 10, 29)]),
        ];
        for (kind, more) in [
            (GameKind::Expansion, &[][..]),
            (GameKind::Warlock, &of_the_warlock[..]),
        ] {
            for &(class_id, name, lines) in of_both.iter().chain(more) {
                let shape = match name {
                    "Feral Rage" => "Wearwolf",
                    _ => "Wearbear",
                };
                let at = |level| {
                    given(
                        kind,
                        class_id,
                        &[(name, level), (shape, 1)],
                        &[shape, name],
                        name,
                    )
                };
                let first: Vec<_> = lines
                    .iter()
                    .map(|&(stat, first, _)| (stat, first))
                    .collect();
                let last: Vec<_> = lines.iter().map(|&(stat, _, last)| (stat, last)).collect();
                assert_eq!(at(1), first, "{name} 1 {kind:?}");
                assert_eq!(at(20), last, "{name} 20 {kind:?}");
            }
        }
    }

    /// The lines of the speeds of `values`.
    fn speeds(values: WithSkills) -> Vec<AdvancedLine> {
        let mut lines = values.advanced;
        lines.retain(|line| ["attackrate", "velocitypercent"].contains(&line.stat));
        lines
    }

    /// The line of the statistic `stat`, of text `text`, whose `parts` are those of skills of level 1.
    fn line(stat: &'static str, text: &str, parts: &[(&str, i64)]) -> AdvancedLine {
        let part = |&(name, value): &(&str, i64)| Contribution {
            source: Source::Skill {
                skill_id: id(name),
                level: 1,
            },
            value,
        };
        AdvancedLine {
            stat,
            layer: 0,
            value: parts.iter().map(|(_, value)| value).sum(),
            text: text.to_owned(),
            numbered: true,
            detail: parts.iter().map(part).collect(),
        }
    }

    /// The speeds of the active skills have their two lines after the others, with the texts of the
    /// game. They add up with Increased Speed, a passive skill, without the speeds of the items. At level 1:
    /// Increased Speed gives 13 %, Frenzy 7 and 47 %, Quickness 21 and 23 %.
    #[tag(unit)]
    #[test]
    fn the_speeds_of_the_active_skills_have_their_lines() {
        // the increased attack speed and the faster run/walk of the items
        let ring = [(93, 0, 20), (96, 0, 30), (OTHER_SKILL, id("Quickness"), 1)];
        let swords = [RIGHT, LEFT].map(|hand| worn("ssd", hand, &[]));
        let items = [vec![worn("rin", RING, &ring)], swords.to_vec()].concat();
        let points = [("Frenzy", 1), ("Increased Speed", 1)];
        let barbarian = character(BARBARIAN, &points, items);
        for kind in BOTH {
            let of = |names: &[&str]| speeds(values(kind, &barbarian, names));
            let passive = ("Increased Speed", 13);
            let alone = line("velocitypercent", "Run/Walk Speed: +13%", &[passive]);
            assert_eq!(of(&["Shout"]), [alone]);
            assert_eq!(
                of(&["Frenzy"]),
                [
                    line("attackrate", "Attack Speed: +7%", &[("Frenzy", 7)]),
                    line(
                        "velocitypercent",
                        "Run/Walk Speed: +60%",
                        &[passive, ("Frenzy", 47)]
                    ),
                ]
            );
            let attack = [("Frenzy", 7), ("Quickness", 21)];
            let movement = [passive, ("Frenzy", 47), ("Quickness", 23)];
            assert_eq!(
                of(&["Frenzy", "Quickness"]),
                [
                    line("attackrate", "Attack Speed: +28%", &attack),
                    line("velocitypercent", "Run/Walk Speed: +83%", &movement),
                ]
            );
        }
    }

    /// Frenzy asks for a melee weapon in each hand of the weapon set shown.
    #[tag(unit)]
    #[test]
    fn frenzy_asks_for_a_weapon_in_each_hand() {
        let of = |items: Vec<Item>| {
            let barbarian = character(BARBARIAN, &[("Frenzy", 1)], items);
            BOTH.map(|kind| {
                available_timed_skills(kind, &barbarian, &AuraChoice::default())
                    .map(|skills| !skills.is_empty())
            })
        };
        let both = vec![worn("ssd", RIGHT, &[]), worn("hax", LEFT, &[])];
        assert_eq!(of(both), [[true, false]; 2]);
        assert_eq!(of(vec![worn("ssd", RIGHT, &[])]), [[false; 2]; 2]);
        let with_a_shield = vec![worn("ssd", RIGHT, &[]), worn("buc", LEFT, &[])];
        assert_eq!(of(with_a_shield), [[false; 2]; 2]);
    }

    /// The levels and the names of the active skills of `character` with its weapon set I, the skills
    /// `chosen` active, then the names of the others.
    type Listed = (Vec<(&'static str, i64)>, Vec<&'static str>);
    fn listed(kind: GameKind, character: &Character, chosen: &[&str]) -> Listed {
        let [first, _] = available_timed_skills(kind, character, &choice(chosen));
        let (active, others): (Vec<_>, Vec<_>) = first.into_iter().partition(|skill| skill.active);
        let active = active.into_iter();
        let active = active.map(|skill| (names([skill.skill_id])[0], skill.level.with_items));
        (
            active.collect(),
            names(others.into_iter().map(|skill| skill.skill_id)),
        )
    }

    /// The levels of the list are those of the details: Battle Command raises them.
    #[tag(unit)]
    #[test]
    fn the_list_tells_which_skills_count_at_their_levels() {
        let points = [("Shout", 2), ("Battle Orders", 5), ("Battle Command", 1)];
        let barbarian = character(BARBARIAN, &points, Vec::new());
        for kind in BOTH {
            let of = |chosen: &[&str]| listed(kind, &barbarian, chosen);
            let all = vec!["Shout", "Battle Orders", "Battle Command"];
            assert_eq!(of(&[]), (vec![], all));
            assert_eq!(
                of(&["Battle Orders", "Fade"]),
                (vec![("Battle Orders", 5)], vec!["Shout", "Battle Command"])
            );
            assert_eq!(
                of(&["Battle Command", "Battle Orders"]),
                (
                    vec![("Battle Orders", 6), ("Battle Command", 1)],
                    vec!["Shout"]
                )
            );
        }
    }

    /// Feral Rage asks for Wearwolf, and the first hex excludes the second one.
    #[tag(unit)]
    #[test]
    fn a_chosen_skill_without_its_shape_or_excluded_does_not_count() {
        let points = [("Wearwolf", 1), ("Feral Rage", 1)];
        let druid = character(DRUID, &points, Vec::new());
        for kind in BOTH {
            let of = |chosen: &[&str]| listed(kind, &druid, chosen);
            assert_eq!(of(&["Feral Rage"]).0, []);
            let both = vec![("Wearwolf", 1), ("Feral Rage", 1)];
            assert_eq!(of(&["Feral Rage", "Wearwolf"]).0, both);
        }
        let points = [("Hex Bane", 1), ("Hex Siphon", 1)];
        let weapon = vec![worn("ssd", RIGHT, &[])];
        let warlock = character(WARLOCK, &points, weapon);
        let of = listed(GameKind::Warlock, &warlock, &["Hex Siphon", "Hex Bane"]);
        assert_eq!(of, (vec![("Hex Bane", 1)], vec!["Hex Siphon"]));
    }

    /// Quickness and Fade have the same group.
    #[tag(unit)]
    #[test]
    fn quickness_and_fade_exclude_each_other() {
        let points = [("Quickness", 1), ("Fade", 1), ("Venom", 1)];
        let assassin = character(ASSASSIN, &points, Vec::new());
        for kind in BOTH {
            let expected = [
                ("Quickness", vec!["Fade"]),
                ("Fade", vec!["Quickness"]),
                ("Venom", vec![]),
            ];
            assert_eq!(exclusions(kind, &assassin), expected);
        }
    }

    /// Lycanthropy (`Shape Shifting`), level 5: 20 + 4 × 5 = 40 % of life more in both shapes.
    #[tag(unit)]
    #[test]
    fn lycanthropy_raises_the_life_of_the_shapes() {
        for kind in BOTH {
            for (shape, percent) in [("Wearwolf", 65), ("Wearbear", 115)] {
                let points = [(shape, 1), ("Shape Shifting", 5)];
                let given = given(kind, DRUID, &points, &[shape], shape);
                assert!(
                    given.contains(&("item_maxhp_percent", percent)),
                    "{given:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_skill_that_an_item_gives_is_there_after_those_of_the_class() {
        let ring = worn("rin", RING, &[(OTHER_SKILL, id("Battle Orders"), 3)]);
        let assassin = character(ASSASSIN, &[("Fade", 1)], vec![ring]);
        for kind in BOTH {
            let skills = available(kind, &assassin);
            let shown = skills.iter().map(|skill| {
                let level = skill.level.with_items;
                (
                    names([skill.skill_id])[0],
                    level,
                    skill.reaches_the_mercenary,
                )
            });
            assert_eq!(
                shown.collect::<Vec<_>>(),
                [("Fade", 1, false), ("Battle Orders", 3, true)]
            );
            assert_eq!(available(kind, &character(ASSASSIN, &[], Vec::new())), []);
        }
    }

    /// The skills with a duration of `character` with each weapon set shown: their names, their
    /// levels and the weapon set that gives them.
    fn with_each_set(
        kind: GameKind,
        character: &Character,
    ) -> [Vec<(&'static str, i64, WeaponSet)>; 2] {
        available_timed_skills(kind, character, &AuraChoice::default()).map(|skills| {
            let shown = skills.into_iter().map(|skill| {
                let name = names([skill.skill_id])[0];
                (name, skill.level.with_items, skill.weapon_set)
            });
            shown.collect()
        })
    }

    /// A weapon of the set II that gives warcries, like Call to Arms, to a Sorceress: they are there
    /// with both sets, at the levels of the set II.
    #[tag(unit)]
    #[test]
    fn a_skill_that_the_other_weapon_set_gives_is_there_at_its_level() {
        let warcries = [
            (OTHER_SKILL, id("Battle Orders"), 6),
            (OTHER_SKILL, id("Battle Command"), 4),
        ];
        let items = vec![
            worn("ssd", RIGHT, &[]),
            worn("ssd", SECOND_RIGHT, &warcries),
        ];
        let mut sorceress = character(SORCERESS, &[("Enchant", 2)], items);
        sorceress.max_life = 100 * 256;
        let second = WeaponSet::Second;
        for kind in BOTH {
            let [with_the_first, with_the_second] = with_each_set(kind, &sorceress);
            let of = |set| {
                [
                    ("Enchant", 2, set),
                    ("Battle Orders", 6, second),
                    ("Battle Command", 4, second),
                ]
            };
            assert_eq!(with_the_first, of(WeaponSet::First));
            assert_eq!(with_the_second, of(second));
            // Battle Orders at level 7 with Battle Command: 35 + 6 x 3 = 53 %
            let with = values(kind, &sorceress, &["Battle Orders", "Battle Command"]);
            let life = with.life.expect("a life");
            let of_battle_orders = life.detail.last().expect("a part");
            let source = Source::Skill {
                skill_id: id("Battle Orders"),
                level: 7,
            };
            assert_eq!(of_battle_orders.source, source);
            assert_eq!(of_battle_orders.value, 53);
        }
    }

    /// The parameter of the skill `name` that an item casts at `level`.
    fn cast(name: &str, level: i32) -> i32 {
        id(name) * 64 + level
    }

    /// The line of the skill `name` that an item gives.
    fn of_an_item(name: &str) -> TimedSkillId {
        TimedSkillId {
            skill_id: id(name),
            of_an_item: true,
        }
    }

    /// The skills `chosen` active, without any aura.
    fn chosen(chosen: &[TimedSkillId]) -> AuraChoice {
        AuraChoice {
            timed: chosen.iter().copied().collect(),
            ..AuraChoice::default()
        }
    }

    /// The names and the levels of the lines of `skills`, and whether an item gives them.
    fn lines(skills: &[TimedSkill]) -> Vec<(&'static str, i64, bool)> {
        let skills = skills.iter();
        let shown = skills.map(|skill| {
            let name = names([skill.skill_id])[0];
            (name, skill.level.with_items, skill.item.is_some())
        });
        shown.collect()
    }

    #[tag(unit)]
    #[test]
    fn a_line_is_named_by_its_skill_and_by_an_i_for_an_item() {
        let (own, of_the_item) = (TimedSkillId::from(52), of_an_item("Enchant"));
        assert_eq!([own.to_string(), of_the_item.to_string()], ["52", "52i"]);
        assert_eq!("52".parse(), Ok(own));
        assert_eq!("52i".parse(), Ok(of_the_item));
        for wrong in ["", "i", "52ii", "52I", "i52", "52 i", "shout"] {
            assert!(wrong.parse::<TimedSkillId>().is_err(), "{wrong}");
        }
    }

    /// An armour like Fortitude: 60 + 14 × 9 = 186 % of defense. A skill without a value of the
    /// sheet is not in the list.
    #[tag(unit)]
    #[test]
    fn a_skill_that_an_item_casts_counts_at_the_level_of_the_item() {
        let stats = [
            (31, 0, 1000),
            (WHEN_STRUCK, cast("Chilling Armor", 15), 20),
            (WHEN_STRUCK, cast("Nova", 15), 20),
        ];
        let amazon = character(AMAZON, &[], vec![worn("uui", TORSO, &stats)]);
        for kind in BOTH {
            let skills = available(kind, &amazon);
            assert_eq!(lines(&skills), [("Chilling Armor", 15, true)]);
            let item = skills[0].item.as_ref().expect("an item");
            assert_eq!((item.trigger, item.chance), (CastTrigger::Struck, Some(20)));
            assert_eq!(item.source, Source::Item { index: 0 });
            assert_eq!(skills[0].level.base, 0);
            let part = Contribution {
                source: Source::Item { index: 0 },
                value: 15,
            };
            assert_eq!(skills[0].level.detail, [part]);

            let defense = |choice: &AuraChoice| {
                let set = WeaponSet::First;
                let values = character_with_skills(kind, &amazon, set, choice, Language::En);
                values.and_then(|values| values.defense)
            };
            // the line of the character is not in the list
            assert_eq!(defense(&choice(&["Chilling Armor"])), None);
            let defense = defense(&chosen(&[of_an_item("Chilling Armor")]));
            let detail = defense.expect("a defense").detail;
            let without: i64 = detail.iter().rev().skip(1).map(|part| part.value).sum();
            let of_the_skill = detail.last().expect("a part");
            let source = Source::Skill {
                skill_id: id("Chilling Armor"),
                level: 15,
            };
            assert_eq!(of_the_skill.source, source);
            assert_eq!(of_the_skill.value, without * 186 / 100);
        }
    }

    /// The line of the item comes after the one of the character, whatever their levels. Neither the
    /// bonuses to the skills nor Battle Command raise the level of an item.
    #[tag(unit)]
    #[test]
    fn a_skill_of_the_character_and_of_an_item_has_two_lines() {
        let items = vec![
            worn("uui", TORSO, &[(ON_STRIKING, cast("Venom", 3), 25)]),
            worn("cap", HEAD, &[(WHEN_STRUCK, cast("Fade", 15), 5)]),
            worn(
                "rin",
                RING,
                &[
                    (OTHER_SKILL, id("Venom"), 1),
                    (OTHER_SKILL, id("Battle Orders"), 1),
                    (CHARGES, cast("Battle Orders", 2), 257),
                    (CHARGES, cast("Enchant", 4), 257),
                ],
            ),
        ];
        let points = [("Quickness", 1), ("Fade", 1), ("Venom", 4)];
        let assassin = character(ASSASSIN, &points, items);
        for kind in BOTH {
            let expected = [
                ("Quickness", 1, false),
                ("Fade", 1, false),
                ("Fade", 15, true),
                ("Venom", 5, false),
                ("Venom", 3, true),
                ("Enchant", 4, true),
                ("Battle Orders", 1, false),
                ("Battle Orders", 2, true),
            ];
            assert_eq!(lines(&available(kind, &assassin)), expected);
        }
        let mut with_a_command = assassin.clone();
        let command = [(CHARGES, cast("Battle Command", 3), 257)];
        with_a_command.items.push(worn("amu", NECK, &command));
        let choice = chosen(&[of_an_item("Battle Command")]);
        for kind in BOTH {
            let [skills, _] = available_timed_skills(kind, &with_a_command, &choice);
            let lines = lines(&skills);
            assert_eq!(lines[..2], [("Quickness", 2, false), ("Fade", 2, false)]);
            assert_eq!(lines[2], ("Fade", 15, true));
            assert_eq!(lines[5], ("Enchant", 4, true));
            let command = &skills[8];
            assert_eq!(
                (command.active, command.reaches_the_mercenary),
                (true, true)
            );
        }
    }

    /// Venom has no group: its two lines exclude each other alone. Those of Fade exclude Quickness
    /// too.
    #[tag(unit)]
    #[test]
    fn the_two_lines_of_a_skill_exclude_each_other() {
        let items = vec![
            worn("uui", TORSO, &[(ON_STRIKING, cast("Venom", 3), 25)]),
            worn("cap", HEAD, &[(WHEN_STRUCK, cast("Fade", 15), 5)]),
        ];
        let points = [("Quickness", 1), ("Fade", 1), ("Venom", 4)];
        let assassin = character(ASSASSIN, &points, items);
        for kind in BOTH {
            let skills = available(kind, &assassin).into_iter();
            let excluded: Vec<Vec<String>> = skills
                .map(|skill| skill.excludes.iter().map(ToString::to_string).collect())
                .collect();
            let expected = [
                vec!["267", "267i"],
                vec!["258", "267i"],
                vec!["258", "267"],
                vec!["278i"],
                vec!["278"],
            ];
            assert_eq!(excluded, expected);
            let both = chosen(&[of_an_item("Venom"), id("Venom").into()]);
            let [skills, _] = available_timed_skills(kind, &assassin, &both);
            let active = skills.iter().filter(|skill| skill.active);
            let active: Vec<_> = active.map(|skill| skill.id().to_string()).collect();
            assert_eq!(active, ["278"]);
        }
    }

    /// The highest level, then the highest chance, then the first item. Charges have no chance.
    #[tag(unit)]
    #[test]
    fn one_item_gives_the_line_of_a_skill() {
        let item =
            |slot, stat, level, value| worn("cap", slot, &[(stat, cast("Fade", level), value)]);
        let of = |items| {
            let amazon = character(AMAZON, &[], items);
            let mut skills = available(GameKind::Warlock, &amazon);
            assert_eq!(skills.len(), 1);
            let given = skills.remove(0).item.expect("an item");
            let mut worn = amazon.items.iter().enumerate();
            let caster = worn.find(|(index, _)| given.source == Source::Item { index: *index });
            (caster.expect("worn").1.body_location, given.level)
        };
        let charges = || item(HEAD, CHARGES, 8, 257);
        let struck = || item(TORSO, WHEN_STRUCK, 8, 5);
        let killing = || item(BELT, ON_KILL, 8, 5);
        assert_eq!(of(vec![charges()]), (HEAD, 8));
        assert_eq!(of(vec![killing(), charges(), struck()]), (TORSO, 8));
        assert_eq!(of(vec![struck(), item(BELT, ON_KILL, 8, 6)]), (BELT, 8));
        assert_eq!(of(vec![struck(), item(BELT, ON_KILL, 7, 100)]), (TORSO, 8));
    }

    /// A weapon of the set II casts its skill for both sets, as a skill that it would give. What both
    /// sets have is of the set shown.
    #[tag(unit)]
    #[test]
    fn an_item_of_the_other_weapon_set_casts_its_skill_too() {
        let venom = |code, slot| worn(code, slot, &[(ON_STRIKING, cast("Venom", 15), 35)]);
        let (first, second) = (WeaponSet::First, WeaponSet::Second);
        let of = |set| vec![("Venom", 15, set)];
        for kind in BOTH {
            let with = |items| with_each_set(kind, &character(AMAZON, &[], items));
            let grief = venom("ssd", SECOND_RIGHT);
            assert_eq!(with(vec![grief.clone()]), [of(second), of(second)]);
            let both = vec![venom("ssd", RIGHT), grief];
            assert_eq!(with(both), [of(first), of(second)]);
            assert_eq!(with(vec![venom("rin", RING)]), [of(first), of(second)]);
        }
    }

    /// Battle Command of an item raises the skills of the character.
    #[tag(unit)]
    #[test]
    fn battle_command_of_an_item_raises_the_skills() {
        let amulet = worn("amu", NECK, &[(CHARGES, cast("Battle Command", 3), 257)]);
        let sorceress = character(SORCERESS, &[("Enchant", 2)], vec![amulet]);
        for kind in BOTH {
            let level = |choice: &AuraChoice| {
                counted_level(kind, &sorceress, WeaponSet::First, choice, id("Enchant"))
            };
            assert_eq!(level(&choice(&["Battle Command"])), Some(2));
            assert_eq!(level(&chosen(&[of_an_item("Battle Command")])), Some(3));
        }
    }

    /// The two marks of Metamorphosis ask for their shape. Each one has a group of its own: the other
    /// shape takes it away, not the other mark. Werewolf gives 25 % of life, and its mark 40 %.
    #[tag(unit)]
    #[test]
    fn a_mark_of_an_item_counts_in_its_shape_alone() {
        let marks = [
            (ON_STRIKING, cast("Mark of the Wolf", 1), 100),
            (ON_STRIKING, cast("Mark of the Bear", 1), 100),
        ];
        let helm = || worn("cap", HEAD, &marks);
        let points = [("Wearwolf", 1), ("Wearbear", 1)];
        let mut druid = character(DRUID, &points, vec![helm()]);
        druid.max_life = 100 * 256;
        let [wolf, bear] = ["Wearwolf", "Wearbear"].map(|name| TimedSkillId::from(id(name)));
        let [of_the_wolf, of_the_bear] = ["Mark of the Wolf", "Mark of the Bear"].map(of_an_item);
        for kind in BOTH {
            let marks = available(kind, &druid).into_iter().skip(2);
            let marks: Vec<_> = marks
                .map(|skill| (skill.id(), skill.asks_for, skill.group))
                .collect();
            let expected = [
                (of_the_bear, Some(bear), Some(4)),
                (of_the_wolf, Some(wolf), Some(5)),
            ];
            assert_eq!(marks, expected);
            let with = |ids: &[TimedSkillId]| {
                let set = WeaponSet::First;
                character_with_skills(kind, &druid, set, &chosen(ids), Language::En)
                    .unwrap_or_default()
            };
            assert_eq!(with(&[of_the_wolf, of_the_bear]), WithSkills::default());
            let life = with(&[wolf, of_the_wolf]).life.map(|life| life.value);
            assert_eq!(life, Some(165));
            // the first shape counts, and the mark of the other one does not
            let all = with(&[wolf, bear, of_the_wolf, of_the_bear]);
            assert_eq!(all, with(&[wolf, of_the_wolf]));
            let speeds = with(&[bear, of_the_bear]).advanced;
            let speed = speeds.iter().find(|line| line.stat == "attackrate");
            assert_eq!(speed.map(|line| line.value), Some(25));
            let resist = speeds.iter().find(|line| line.stat == "damageresist");
            assert_eq!(resist.map(|line| line.value), Some(20));
            // without a shape, no mark
            assert_eq!(available(kind, &character(DRUID, &[], vec![helm()])), []);
        }
    }

    /// Delirium changes the shape: its state has the group of the shapes of the Druid.
    #[tag(unit)]
    #[test]
    fn delirium_gives_two_speeds_and_excludes_the_shapes() {
        let helm = [(WHEN_STRUCK, cast("Delerium Change", 1), 1)];
        let helm = worn("cap", HEAD, &helm);
        let druid = character(DRUID, &[("Wearwolf", 1), ("Feral Rage", 1)], vec![helm]);
        let delirium = of_an_item("Delerium Change");
        for kind in BOTH {
            let skills = available(kind, &druid);
            let last = skills.last().expect("Delirium");
            assert_eq!((last.id(), last.group), (delirium, Some(3)));
            let shapes = ["Wearwolf", "Feral Rage"].map(|name| TimedSkillId::from(id(name)));
            assert_eq!(last.excludes, shapes);
            let set = WeaponSet::First;
            let with = character_with_skills(kind, &druid, set, &chosen(&[delirium]), Language::En);
            let lines = with.expect("two speeds").advanced;
            let lines: Vec<_> = lines.iter().map(|line| (line.stat, line.value)).collect();
            assert_eq!(lines, [("attackrate", 33), ("velocitypercent", 33)]);
        }
    }

    /// The character and an item give Wearwolf: Feral Rage goes with any of the two.
    #[tag(unit)]
    #[test]
    fn a_skill_asks_for_the_line_of_its_shape_that_is_chosen() {
        let ring = worn("rin", RING, &[(CHARGES, cast("Wearwolf", 9), 257)]);
        let points = [("Wearwolf", 1), ("Feral Rage", 1)];
        let druid = character(DRUID, &points, vec![ring]);
        let (own, of_the_item) = (id("Wearwolf").into(), of_an_item("Wearwolf"));
        let rage = id("Feral Rage").into();
        for kind in BOTH {
            for (shapes, asked, active) in [
                (&[][..], own, false),
                (&[own], own, true),
                (&[of_the_item], of_the_item, true),
                (&[own, of_the_item], own, true),
            ] {
                let choice = chosen(&[shapes, &[rage]].concat());
                let [skills, _] = available_timed_skills(kind, &druid, &choice);
                let last = skills.last().expect("Feral Rage");
                assert_eq!((last.id(), last.asks_for), (rage, Some(asked)));
                assert_eq!((last.active, &last.excludes), (active, &Vec::new()));
            }
        }
    }

    /// The level of a skill of the class is the highest of the two weapon sets. At the same level, it
    /// is that of the set shown.
    #[tag(unit)]
    #[test]
    fn the_weapon_set_of_the_highest_level_gives_the_level_of_a_skill() {
        let more = |name, value| worn("ssd", RIGHT, &[(OTHER_SKILL, id(name), value)]);
        let in_the_second = |item: Item| Item {
            body_location: SECOND_RIGHT,
            ..item
        };
        let points = [("Fade", 3), ("Venom", 3)];
        let items = vec![more("Fade", 1), in_the_second(more("Venom", 2))];
        let assassin = character(ASSASSIN, &points, items);
        let (first, second) = (WeaponSet::First, WeaponSet::Second);
        for kind in BOTH {
            let of_both = vec![("Fade", 4, first), ("Venom", 5, second)];
            assert_eq!(with_each_set(kind, &assassin), [of_both.clone(), of_both]);
            // without any weapon, both sets give the same levels
            let without = character(ASSASSIN, &points, Vec::new());
            let of = |set| vec![("Fade", 3, set), ("Venom", 3, set)];
            assert_eq!(with_each_set(kind, &without), [of(first), of(second)]);
        }
    }

    /// What a formula reads of another skill comes from the weapon set that gives the skill: the
    /// Werewolf of the set II, level 3, has the life of the Lycanthropy of this set, 1 point, 25 + 20 %,
    /// not that of the set I, level 5.
    #[tag(unit)]
    #[test]
    fn a_skill_reads_the_others_in_the_weapon_set_that_gives_it() {
        let items = vec![
            worn("ssd", RIGHT, &[(OTHER_SKILL, id("Shape Shifting"), 4)]),
            worn("ssd", SECOND_RIGHT, &[(OTHER_SKILL, id("Wearwolf"), 2)]),
        ];
        let mut druid = character(DRUID, &[("Wearwolf", 1), ("Shape Shifting", 1)], items);
        druid.max_life = 1000 * 256;
        for kind in BOTH {
            let life = values(kind, &druid, &["Wearwolf"]).life.expect("a life");
            assert_eq!(life.detail.last().expect("a part").value, 450);
        }
    }

    /// The percents of the fire damage are those of the weapon set shown: Enchant, level 10, gives 8
    /// + 1.5 x 7 + 7 = 25.5 of fire, without the 20 % of the other set.
    #[tag(unit)]
    #[test]
    fn the_percents_of_a_damage_are_those_of_the_weapon_set_shown() {
        let staff = worn("ssd", SECOND_RIGHT, &[(FIRE_SKILL_DAMAGE, 0, 20)]);
        let sorceress = character(SORCERESS, &[("Enchant", 10)], vec![staff]);
        for kind in BOTH {
            let fire = |set| {
                let with = character_with_skills(
                    kind,
                    &sorceress,
                    set,
                    &choice(&["Enchant"]),
                    Language::En,
                );
                let damage = with.and_then(|with| with.damage);
                bounds(damage.as_ref(), DamageKind::Fire)
            };
            assert_eq!(fire(WeaponSet::First), Some((25, 36, None)));
            // 25.5 and 36.5 x 1.2, so 30 and 43, x 1.2 again
            assert_eq!(fire(WeaponSet::Second), Some((36, 51, None)));
        }
    }

    /// The skills that act on the mercenary too, those of the class `class_id` having a point.
    #[tag(unit)]
    #[test]
    fn the_three_warcries_reach_the_mercenary() {
        for kind in BOTH {
            let skills = SkillsAndClasses::game(kind);
            let reaching = TIMED_SKILLS.into_iter().filter(|name| {
                let skill = skills.skill_named(name);
                let effects = skill.and_then(|skill| skills.skill_effects(skill.id));
                effects.is_some_and(|effects| effects.aura_target_state == effects.aura_state)
            });
            let reaching: Vec<&str> = reaching.collect();
            assert_eq!(reaching, ["Shout", "Battle Orders", "Battle Command"]);
        }
    }

    /// The skills that each one of `character` excludes.
    fn exclusions(kind: GameKind, character: &Character) -> Vec<(&'static str, Vec<&'static str>)> {
        let skills = available(kind, character).into_iter();
        skills
            .map(|skill| {
                (
                    names([skill.skill_id])[0],
                    names(skill.excludes.iter().map(|other| other.skill_id)),
                )
            })
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_skills_of_a_same_group_exclude_each_other() {
        let points = [
            ("Frozen Armor", 1),
            ("Shiver Armor", 1),
            ("Chilling Armor", 1),
            ("Enchant", 1),
        ];
        let sorceress = character(SORCERESS, &points, Vec::new());
        for kind in BOTH {
            assert_eq!(
                exclusions(kind, &sorceress),
                [
                    ("Frozen Armor", vec!["Shiver Armor", "Chilling Armor"]),
                    ("Shiver Armor", vec!["Frozen Armor", "Chilling Armor"]),
                    ("Enchant", vec![]),
                    ("Chilling Armor", vec!["Frozen Armor", "Shiver Armor"]),
                ]
            );
            // the first one counts, and Enchant with it
            let all = ["Frozen Armor", "Shiver Armor", "Chilling Armor", "Enchant"];
            let given = values(kind, &sorceress, &all);
            assert_eq!(sources(&given), ["Frozen Armor", "Enchant"]);
        }
    }

    /// The group is there even when the skill excludes no other one of the list.
    #[tag(unit)]
    #[test]
    fn a_skill_has_the_group_of_its_state() {
        let groups = |kind, class_id, points: &[(&str, u8)]| {
            let wearer = character(class_id, points, vec![worn("ssd", RIGHT, &[])]);
            let skills = available(kind, &wearer).into_iter();
            skills
                .map(|skill| (names([skill.skill_id])[0], skill.group))
                .collect::<Vec<_>>()
        };
        for kind in BOTH {
            assert_eq!(
                groups(kind, SORCERESS, &[("Frozen Armor", 1), ("Enchant", 1)]),
                [("Frozen Armor", Some(1)), ("Enchant", None)]
            );
            assert_eq!(
                groups(kind, DRUID, &[("Wearwolf", 1), ("Feral Rage", 1)]),
                [("Wearwolf", Some(3)), ("Feral Rage", Some(3))]
            );
        }
        assert_eq!(
            groups(
                GameKind::Warlock,
                WARLOCK,
                &[("Consume", 1), ("Hex Bane", 1)]
            ),
            [("Consume", Some(9)), ("Hex Bane", Some(6))]
        );
    }

    /// The shapes, Feral Rage and Maul have the same group: a skill does not exclude the shape that
    /// it asks for.
    #[tag(unit)]
    #[test]
    fn a_skill_of_a_shape_goes_with_this_shape_alone() {
        let points = [
            ("Wearwolf", 1),
            ("Wearbear", 1),
            ("Feral Rage", 1),
            ("Maul", 1),
        ];
        let druid = character(DRUID, &points, Vec::new());
        for kind in BOTH {
            assert_eq!(
                exclusions(kind, &druid),
                [
                    ("Wearwolf", vec!["Wearbear", "Maul"]),
                    ("Wearbear", vec!["Wearwolf", "Feral Rage"]),
                    ("Feral Rage", vec!["Wearbear", "Maul"]),
                    ("Maul", vec!["Wearwolf", "Feral Rage"]),
                ]
            );
            let asked = available(kind, &druid).into_iter();
            let asked: Vec<Option<i32>> = asked
                .map(|skill| skill.asks_for.map(|shape| shape.skill_id))
                .collect();
            let (wolf, bear) = (id("Wearwolf"), id("Wearbear"));
            assert_eq!(asked, [None, None, Some(wolf), Some(bear)]);
            for (chosen, active) in [
                (&["Maul"][..], &[][..]),
                (&["Maul", "Wearbear"], &["Wearbear", "Maul"]),
                (&["Maul", "Wearwolf"], &["Wearwolf"]),
                (&["Feral Rage", "Wearwolf"], &["Wearwolf", "Feral Rage"]),
            ] {
                assert_eq!(sources(&values(kind, &druid, chosen)), active, "{chosen:?}");
            }
        }
        // the shape of one of the two skills has no level
        let points = [("Wearwolf", 1), ("Feral Rage", 1), ("Maul", 1)];
        let without = character(DRUID, &points, Vec::new());
        let expected = [("Wearwolf", vec![]), ("Feral Rage", vec![])];
        assert_eq!(exclusions(GameKind::Warlock, &without), expected);
    }

    /// Holy Shield asks for a shield and the hexes for a weapon that is not a claw, held by the
    /// character. Concentrate hits: its bonus is there whatever the hands hold.
    #[tag(unit)]
    #[test]
    fn a_skill_is_there_with_what_it_asks_for_in_hand() {
        let there = |class_id, name: &str, items: &[Item]| {
            let [expansion, warlock] = BOTH.map(|kind| {
                let wearer = character(class_id, &[(name, 1)], items.to_vec());
                !available(kind, &wearer).is_empty()
            });
            (expansion, warlock)
        };
        let sword = || worn("ssd", RIGHT, &[]);
        let shield = || worn("buc", LEFT, &[]);
        assert_eq!(there(PALADIN, "Holy Shield", &[]), (false, false));
        assert_eq!(there(PALADIN, "Holy Shield", &[sword()]), (false, false));
        assert_eq!(there(PALADIN, "Holy Shield", &[shield()]), (true, true));
        // on another slot than those of the hands
        let elsewhere = worn("buc", RING, &[]);
        assert_eq!(there(PALADIN, "Holy Shield", &[elsewhere]), (false, false));
        assert_eq!(there(BARBARIAN, "Concentrate", &[]), (true, true));
        for hex in ["Hex Bane", "Hex Siphon", "Hex Purge"] {
            assert_eq!(there(WARLOCK, hex, &[]), (false, false));
            assert_eq!(there(WARLOCK, hex, &[sword()]), (false, true), "{hex}");
        }
        let hex = worn("rin", RING, &[(OTHER_SKILL, id("Hex Bane"), 1)]);
        let claw = worn("ktr", RIGHT, &[]);
        assert_eq!(there(ASSASSIN, "Venom", &[hex, claw]), (true, true));
        let hex = worn("rin", RING, &[(OTHER_SKILL, id("Hex Bane"), 1)]);
        let with_a_claw = character(ASSASSIN, &[], vec![hex, worn("ktr", RIGHT, &[])]);
        assert_eq!(available(GameKind::Warlock, &with_a_claw), []);
    }

    /// Holy Shield, level 5: 25 + 4 × 15 = 85 %, and 15 % for each of the 2 points of Defiance, of a
    /// defense of 25 of dexterity and 175 of the ring.
    #[tag(unit)]
    #[test]
    fn holy_shield_gives_the_defense_of_its_description() {
        let items = vec![worn("buc", LEFT, &[]), worn("rin", RING, &[(31, 0, 175)])];
        let paladin = character(PALADIN, &[("Holy Shield", 5), ("Defiance", 2)], items);
        for kind in BOTH {
            let defense = values(kind, &paladin, &["Holy Shield"]).defense;
            assert_eq!(defense.expect("a defense").value, 430);
        }
    }

    /// A capture of the game: Holy Shield of level 9 gives 145 %, and a defense of 471 becomes 1153. Here,
    /// 25 of dexterity and 446 of the ring.
    #[tag(unit)]
    #[test]
    fn holy_shield_raises_the_whole_defense_rounded_down() {
        let items = vec![worn("buc", LEFT, &[]), worn("rin", RING, &[(31, 0, 446)])];
        let paladin = character(PALADIN, &[("Holy Shield", 9)], items);
        for kind in BOTH {
            // 471 × 245 % = 1153.95
            let defense = values(kind, &paladin, &["Holy Shield"]).defense;
            assert_eq!(defense.expect("a defense").value, 1153);
        }
    }

    /// Enchant, level 10: 16 + 7 × 3 + 2 × 7 = 51 and 20 + 7 × 5 + 2 × 9 = 73 half points of fire,
    /// raised by 9 % for each of the 5 points of Warmth, then by the 44 % of Fire Mastery at level 3
    /// and the 20 % of the ring: 25.5 × 1.45 × 1.64 and 36.5 × 1.45 × 1.64, 60 and 86. The 64 % raise the
    /// attack again: 98.4 and 141.04. 20 + 9 × 9 = 101 % of
    /// attack rating.
    #[tag(unit)]
    #[test]
    fn enchant_gives_the_fire_of_its_description_raised_again_by_the_percents() {
        let ring = worn("rin", RING, &[(FIRE_SKILL_DAMAGE, 0, 20)]);
        let points = [("Enchant", 10), ("Warmth", 5), ("Fire Mastery", 3)];
        let sorceress = character(SORCERESS, &points, vec![ring]);
        for kind in BOTH {
            let with = values(kind, &sorceress, &["Enchant"]);
            let fire = bounds(with.damage.as_ref(), DamageKind::Fire);
            assert_eq!(fire, Some((98, 141, None)));
            let without = values(kind, &sorceress, &[]).attack_rating;
            assert_eq!(without, None);
            let rating = with.attack_rating.expect("an attack rating");
            let of_enchant = rating.detail.last().expect("a part");
            assert_eq!(
                of_enchant.value,
                (rating.value - of_enchant.value) * 101 / 100
            );
        }
    }

    /// Venom, level 10: 24 + 7 × 6 + 2 × 8 = 82 and 32 + 7 × 6 + 2 × 8 = 90, in quarters of a point per
    /// frame, during 10 frames: 205 and 225. A ring of 512 / 256 per frame over 50 frames gives 100
    /// alone, and 20 over the 10 frames of Venom.
    #[tag(unit)]
    #[test]
    fn venom_adds_its_poison_and_gives_its_length_to_the_poison_of_the_items() {
        let ring = |percent| {
            let poison = [
                (POISON_MIN, 0, 512),
                (POISON_MAX, 0, 512),
                (POISON_LENGTH, 0, 50),
                (POISON_SKILL_DAMAGE, 0, percent),
            ];
            worn("rin", RING, &poison)
        };
        let poison = |kind, items| {
            let assassin = character(ASSASSIN, &[("Venom", 10)], items);
            let with = values(kind, &assassin, &["Venom"]);
            let mut damages = with.damage.iter().flatten();
            let poison = damages.find(|damage| damage.kind == DamageKind::Poison);
            // 10 frames of 25 per second
            assert_eq!(poison.and_then(Damage::tenths), Some(4));
            bounds(with.damage.as_ref(), DamageKind::Poison)
        };
        for kind in BOTH {
            assert_eq!(poison(kind, Vec::new()), Some((205, 225, Some(0))));
            assert_eq!(poison(kind, vec![ring(0)]), Some((225, 245, Some(0))));
            // 10 % more of Venom, then of both: (5772 + 512) and (6336 + 512), × 1.1 × 10 / 256
            assert_eq!(poison(kind, vec![ring(10)]), Some((270, 294, Some(0))));
        }
    }

    /// Maul and Feral Rage at level 20: 20 / 2 + 3 = 13 charges, of 30 % of damage and of 4 % of life
    /// stolen each. Werebear, level 1, gives 55 %, the strength 200 % and bare hands hit for 1–2.
    #[tag(unit)]
    #[test]
    fn a_skill_with_charges_counts_at_its_highest_charge() {
        let points = [
            ("Maul", 20),
            ("Feral Rage", 20),
            ("Wearwolf", 1),
            ("Wearbear", 1),
        ];
        let druid = character(DRUID, &points, Vec::new());
        for kind in BOTH {
            let maul = values(kind, &druid, &["Maul", "Wearbear"]);
            // 1 + 2 + 0.55 + 3.9 = 7.45
            let physical = bounds(maul.damage.as_ref(), DamageKind::Physical);
            assert_eq!(physical, Some((7, 14, None)));
            let rage = values(kind, &druid, &["Feral Rage", "Wearwolf"]);
            let stolen = rage.advanced.iter();
            let stolen = stolen.filter(|line| line.stat == "lifedrainmindam");
            assert_eq!(stolen.map(|line| line.value).collect::<Vec<_>>(), [52]);
        }
    }

    /// The hexes give attack rating to the Warlock, not the loss of the enemies. Hex Siphon gives
    /// life and mana after each kill.
    #[tag(unit)]
    #[test]
    fn a_hex_gives_what_its_weapon_does_not_what_the_enemies_lose() {
        let hexes = ["Hex Bane", "Hex Siphon", "Hex Purge"];
        let points = [
            ("Hex Bane", 5),
            ("Hex Siphon", 5),
            ("Hex Purge", 5),
            ("Engorge", 3),
        ];
        let warlock = character(WARLOCK, &points, vec![worn("ssd", RIGHT, &[])]);
        let kind = GameKind::Warlock;
        for hex in hexes {
            let with = values(kind, &warlock, &[hex]);
            assert_eq!((&with.defense, &with.damage), (&None, &None), "{hex}");
            // 20 + 4 × 9 = 56 %
            let rating = with.attack_rating.expect("an attack rating");
            let of_the_hex = rating.detail.last().expect("a part").value;
            assert_eq!(of_the_hex, (rating.value - of_the_hex) * 56 / 100, "{hex}");
        }
        let siphon = values(kind, &warlock, &["Hex Siphon"]).advanced;
        let after_a_kill = |stat| {
            let mut lines = siphon.iter();
            lines.find(|line| line.stat == stat).map(|line| line.value)
        };
        // 1 + 4 × 1 + 3 points of Engorge
        assert_eq!(after_a_kill("item_healafterkill"), Some(8));
        assert_eq!(after_a_kill("item_manaafterkill"), Some(8));
        let expected = [
            ("Hex Bane", vec!["Hex Siphon", "Hex Purge"]),
            ("Hex Siphon", vec!["Hex Bane", "Hex Purge"]),
            ("Hex Purge", vec!["Hex Bane", "Hex Siphon"]),
        ];
        assert_eq!(exclusions(kind, &warlock), expected);
    }

    /// The hits of the skill `name` of `character`, the skills `timed` active.
    fn hits(character: &Character, name: &str, timed: &[&str]) -> Option<SelectedSkill> {
        let set = WeaponSet::First;
        let [expansion, warlock] = BOTH
            .map(|kind| character_selected_skill(kind, character, set, &choice(timed), id(name)));
        assert_eq!(expansion, warlock);
        assert!(warlock.is_some(), "{name}");
        warlock
    }

    /// The shape of a selected skill counts once. An active shape is the one of a skill of two
    /// shapes.
    #[tag(unit)]
    #[test]
    fn an_active_shape_counts_once_for_a_selected_skill() {
        let points = [
            ("Fire Claws", 5),
            ("Wearwolf", 4),
            ("Wearbear", 3),
            ("Fury", 1),
            ("Maul", 4),
        ];
        let ring = worn("rin", RING, &[(OTHER_SKILL, id("Enchant"), 5)]);
        let druid = character(DRUID, &points, vec![worn("hax", RIGHT, &[]), ring]);
        let of = |name, timed: &[&str]| hits(&druid, name, timed);
        // without an active shape, the first one that the character has: the bear without the wolf
        let ring = worn("rin", RING, &[(OTHER_SKILL, id("Enchant"), 5)]);
        let points = [points[0], points[2]];
        let of_the_bear = character(DRUID, &points, vec![worn("hax", RIGHT, &[]), ring]);
        let [wolf, bear] = [&druid, &of_the_bear].map(|druid| hits(druid, "Fire Claws", &[]));
        assert_ne!(wolf, bear);
        assert_eq!(of("Fire Claws", &["Wearwolf"]), wolf);
        assert_eq!(of("Fire Claws", &["Wearbear"]), bear);
        // a skill of one shape, without the charges of the other one
        assert_eq!(of("Fury", &["Wearbear"]), of("Fury", &[]));
        assert_eq!(of("Fury", &["Wearbear", "Maul"]), of("Fury", &[]));
        // a skill without a shape stays
        let with_enchant = of("Fury", &["Enchant"]);
        assert_ne!(with_enchant, of("Fury", &[]));
        assert_eq!(of("Fury", &["Enchant", "Wearbear"]), with_enchant);
        // the charges of Maul stay with its shape
        assert_ne!(of("Maul", &["Wearbear", "Maul"]), of("Maul", &[]));
        assert_eq!(of("Maul", &["Wearbear"]), of("Maul", &[]));
        // a skill without a shape has what the active one gives
        assert_ne!(of("Attack", &["Wearbear"]), of("Attack", &[]));
    }

    /// A selected skill counts an active skill at its level, that of the other weapon set here: the
    /// shape of Fury, even when the set shown does not give it, and Holy Shield for Smite.
    #[tag(unit)]
    #[test]
    fn a_selected_skill_counts_an_active_one_at_the_level_of_its_weapon_set() {
        let staff = |name, levels| worn("ssd", SECOND_RIGHT, &[(OTHER_SKILL, id(name), levels)]);
        let axe = || worn("hax", RIGHT, &[]);
        // the staff gives the level 4 in the set II, the points give it in both sets
        for (points, levels) in [(0, 4), (1, 3)] {
            let of = |points, items| {
                let points = [("Fury", 1), ("Wearwolf", points)];
                let druid = character(DRUID, &points, items);
                hits(&druid, "Fury", &["Wearwolf"])
            };
            assert_eq!(
                of(points, vec![axe(), staff("Wearwolf", levels)]),
                of(4, vec![axe()])
            );
        }
        let of = |points, items| {
            let points = [("Smite", 5), ("Holy Shield", points)];
            let paladin = character(PALADIN, &points, items);
            hits(&paladin, "Smite", &["Holy Shield"])
        };
        let shield = || worn("buc", LEFT, &[]);
        for (points, levels) in [(0, 20), (1, 19)] {
            assert_eq!(
                of(points, vec![shield(), staff("Holy Shield", levels)]),
                of(20, vec![shield()])
            );
        }
        assert_ne!(of(1, vec![shield()]), of(20, vec![shield()]));
    }

    /// An active aura and an active skill that is not a shape count for a selected skill beside its
    /// shape. Another active skill does not make Holy Shield count for Smite.
    #[tag(unit)]
    #[test]
    fn the_other_active_bonuses_stay_beside_those_of_a_selected_skill() {
        // Might, level 5, of an item
        let might = worn("rin", RING, &[(151, id("Might"), 5)]);
        let points = [("Fury", 1), ("Wearwolf", 4)];
        let druid = character(DRUID, &points, vec![worn("hax", RIGHT, &[]), might]);
        let fury = |others: &[(AuraOrigin, i32)]| {
            let choice = AuraChoice {
                others: others.iter().copied().collect(),
                ..choice(&["Wearwolf"])
            };
            let set = WeaponSet::First;
            BOTH.map(|kind| character_selected_skill(kind, &druid, set, &choice, id("Fury")))
        };
        assert_ne!(fury(&[(AuraOrigin::Item, id("Might"))]), fury(&[]));

        let orders = worn("rin", RING, &[(OTHER_SKILL, id("Battle Orders"), 5)]);
        let points = [("Smite", 5), ("Holy Shield", 5)];
        let paladin = character(PALADIN, &points, vec![worn("buc", LEFT, &[]), orders]);
        let smite = |timed: &[&str]| hits(&paladin, "Smite", timed);
        assert_eq!(smite(&["Battle Orders"]), smite(&[]));
    }

    /// Smite and Holy Shield that a ring gives to an Assassin: they have the values of the same levels
    /// of a Paladin of the same strength.
    #[tag(unit)]
    #[test]
    fn a_holy_shield_that_an_item_gives_counts_for_smite() {
        let ring = [
            (OTHER_SKILL, id("Smite"), 5),
            (OTHER_SKILL, id("Holy Shield"), 5),
        ];
        let shield = || worn("buc", LEFT, &[]);
        let assassin = character(ASSASSIN, &[], vec![shield(), worn("rin", RING, &ring)]);
        let points = [("Smite", 5), ("Holy Shield", 5)];
        let paladin = character(PALADIN, &points, vec![shield()]);
        let [of_the_ring, without, of_the_points] = [
            (&assassin, &["Holy Shield"][..]),
            (&assassin, &[]),
            (&paladin, &["Holy Shield"]),
        ]
        .map(|(character, timed)| hits(character, "Smite", timed));
        assert_ne!(of_the_ring, without);
        assert_eq!(of_the_ring, of_the_points);
    }

    /// Neither Battle Command itself nor a skill of level 0 gets a level.
    #[tag(unit)]
    #[test]
    fn battle_command_raises_the_other_skills_that_have_a_level() {
        let points = [("Battle Command", 5), ("Shout", 3)];
        let barbarian = character(BARBARIAN, &points, Vec::new());
        for kind in BOTH {
            let choice = choice(&["Battle Command"]);
            let levels = levels_with(kind, &barbarian, WeaponSet::First, &choice);
            let level = |name: &str| {
                let mut skills = levels.class.iter();
                let skill = skills.find(|skill| skill.skill_id == id(name));
                skill.map(|skill| (skill.level.base, skill.level.with_items))
            };
            assert_eq!(level("Battle Command"), Some((5, 5)));
            assert_eq!(level("Shout"), Some((3, 4)));
            assert_eq!(level("Berserk"), Some((0, 0)));
            // no weapon set gives it: the choice changes nothing
            let without = character(BARBARIAN, &[("Shout", 3)], Vec::new());
            let [with, without] = [choice, AuraChoice::default()]
                .map(|choice| levels_with(kind, &without, WeaponSet::First, &choice));
            assert_eq!(with, without);
        }
    }

    /// The points give the level of Berserk, a ring gives Teleport. Attack has none, nor has a skill
    /// without a point. The staff of the weapon set II gives 2 more levels to Berserk.
    #[tag(unit)]
    #[test]
    fn the_level_that_counts_is_the_one_that_battle_command_raises() {
        let points = [("Battle Command", 5), ("Berserk", 3)];
        let ring = worn("rin", RING, &[(OTHER_SKILL, id("Teleport"), 1)]);
        let staff = worn("ssd", SECOND_RIGHT, &[(OTHER_SKILL, id("Berserk"), 2)]);
        let barbarian = character(BARBARIAN, &points, vec![ring, staff]);
        let command = ["Battle Command"];
        for kind in BOTH {
            let level = |name: &str, set, timed: &[&str]| {
                counted_level(kind, &barbarian, set, &choice(timed), id(name))
            };
            let [first, second] = [WeaponSet::First, WeaponSet::Second];
            assert_eq!(level("Berserk", first, &[]), Some(3));
            assert_eq!(level("Berserk", first, &command), Some(4));
            assert_eq!(level("Berserk", second, &command), Some(6));
            assert_eq!(level("Teleport", first, &command), Some(2));
            assert_eq!(level("Battle Command", first, &command), Some(5));
            assert_eq!(level("Attack", first, &command), None);
            assert_eq!(level("Whirlwind", first, &command), None);
        }
    }

    /// A desert mercenary with Jab and Holy Freeze.
    #[tag(unit)]
    #[test]
    fn battle_command_raises_the_level_that_counts_of_a_skill_of_the_mercenary() {
        const HOLY_FREEZE_OF_HELL: u16 = 34;
        for kind in BOTH {
            let experience = Mercenaries::game(kind).level_experience(HOLY_FREEZE_OF_HELL, 80);
            let barbarian = Character {
                has_mercenary: true,
                mercenary_type: Some(HOLY_FREEZE_OF_HELL),
                mercenary_experience: experience.and_then(|points| u32::try_from(points).ok()),
                ..character(BARBARIAN, &[("Battle Command", 1)], Vec::new())
            };
            let level = |name: &str, timed: &[&str]| {
                let set = WeaponSet::First;
                counted_level_of_the_mercenary(kind, &barbarian, set, &choice(timed), id(name))
            };
            assert_eq!(level("Holy Freeze", &[]), Some(16));
            assert_eq!(level("Holy Freeze", &["Battle Command"]), Some(17));
            assert_eq!(level("Jab", &["Battle Command"]), Some(24));
            assert_eq!(level("Battle Command", &["Battle Command"]), None);
        }
    }

    /// `character` with a desert mercenary that wears `items`.
    fn with_a_mercenary(kind: GameKind, character: Character, items: Vec<Item>) -> Character {
        const HOLY_FREEZE_OF_HELL: u16 = 34;
        let experience = Mercenaries::game(kind).level_experience(HOLY_FREEZE_OF_HELL, 80);
        Character {
            has_mercenary: true,
            mercenary_type: Some(HOLY_FREEZE_OF_HELL),
            mercenary_experience: experience.and_then(|points| u32::try_from(points).ok()),
            merc_items: items,
            ..character
        }
    }

    /// The values of the mercenary of `character`, the lines `timed` of the character and those of
    /// the mercenary `of_the_mercenary` being active.
    fn mercenary_values(
        kind: GameKind,
        character: &Character,
        timed: &[TimedSkillId],
        of_the_mercenary: &[TimedSkillId],
    ) -> WithSkills {
        let choice = AuraChoice {
            mercenary_timed: of_the_mercenary.iter().copied().collect(),
            ..chosen(timed)
        };
        mercenary_with_skills(kind, character, WeaponSet::First, &choice, Language::En)
            .unwrap_or_default()
    }

    /// What the skills give to `value`: their identifiers, their levels and their parts.
    fn of_the_skills(value: Option<&ValueWithSkills>) -> Vec<(i32, i64, i64)> {
        let parts = value.into_iter().flat_map(|value| &value.detail);
        parts
            .filter_map(|part| match part.source {
                Source::Skill { skill_id, level } => Some((skill_id, level, part.value)),
                _ => None,
            })
            .collect()
    }

    /// The charges are left out: a mercenary does not use them. A skill without a value of the sheet
    /// is left out too, and so is what the items of the character cast.
    #[tag(unit)]
    #[test]
    fn the_items_of_the_mercenary_give_the_skills_that_they_cast() {
        let armour = [
            (WHEN_STRUCK, cast("Fade", 15), 5),
            (ON_STRIKING, cast("Venom", 15), 25),
            (WHEN_STRUCK, cast("Nova", 15), 5),
        ];
        let helm = [
            (CHARGES, cast("Enchant", 3), 257),
            (ON_KILL, cast("Fade", 9), 50),
            (ON_KILL, cast("Quickness", 1), 50),
        ];
        let items = vec![worn("cap", HEAD, &helm), worn("uui", TORSO, &armour)];
        let of_the_character = worn("cap", HEAD, &[(ON_KILL, cast("Blaze", 5), 50)]);
        let amazon = character(AMAZON, &[], vec![of_the_character]);
        for kind in BOTH {
            let character = with_a_mercenary(kind, amazon.clone(), items.clone());
            let choice = AuraChoice {
                mercenary_timed: ["Venom", "Quickness", "Fade"].map(of_an_item).into(),
                ..AuraChoice::default()
            };
            let skills = available_mercenary_timed_skills(kind, &character, &choice);
            let expected = [
                ("Quickness", 1, true),
                ("Fade", 15, true),
                ("Venom", 15, true),
            ];
            assert_eq!(lines(&skills), expected);
            let active: Vec<bool> = skills.iter().map(|skill| skill.active).collect();
            assert_eq!(active, [true, false, true]);
            for skill in &skills {
                assert_eq!(skill.weapon_set, WeaponSet::First);
                assert!(skill.reaches_the_mercenary);
            }
            assert_eq!(skills[0].excludes, [of_an_item("Fade")]);
            assert_eq!(lines(&available(kind, &character)), [("Blaze", 5, true)]);
            let without = Character {
                has_mercenary: false,
                mercenary_type: None,
                ..character
            };
            let none = available_mercenary_timed_skills(kind, &without, &choice);
            assert_eq!(none, []);
        }
    }

    /// 60 + 14 × 9 = 186 % of the defense of the mercenary for Chilling Armor.
    #[tag(unit)]
    #[test]
    fn a_skill_of_the_items_of_the_mercenary_changes_its_values_alone() {
        let armour = || {
            worn(
                "uui",
                TORSO,
                &[(WHEN_STRUCK, cast("Chilling Armor", 15), 20)],
            )
        };
        let armour_id = [of_an_item("Chilling Armor")];
        for kind in BOTH {
            let amazon = character(AMAZON, &[], vec![armour()]);
            let character = with_a_mercenary(kind, amazon, vec![armour()]);
            let of_the_character = mercenary_values(kind, &character, &armour_id, &[]);
            assert_eq!(of_the_skills(of_the_character.defense.as_ref()), []);
            let with = mercenary_values(kind, &character, &[], &armour_id);
            let defense = with.defense.expect("a defense");
            let skills = of_the_skills(Some(&defense));
            let without = defense.value - skills[0].2;
            assert_eq!(skills, [(id("Chilling Armor"), 15, without * 186 / 100)]);
            let choice = AuraChoice {
                mercenary_timed: armour_id.into(),
                ..AuraChoice::default()
            };
            let set = WeaponSet::First;
            let of_the_character =
                character_with_skills(kind, &character, set, &choice, Language::En);
            assert_eq!(of_the_character, None);
        }
    }

    /// Enchant, level 10, gives 25.5 to 36.5 of fire, without Warmth nor Fire Mastery of the
    /// Sorceress. Battle Command does not raise its level.
    #[tag(unit)]
    #[test]
    fn the_points_and_the_masteries_of_the_character_do_not_raise_a_skill_of_the_mercenary() {
        let points = [("Warmth", 20), ("Fire Mastery", 20)];
        let command = worn("rin", RING, &[(OTHER_SKILL, id("Battle Command"), 1)]);
        for kind in BOTH {
            let sorceress = character(SORCERESS, &points, vec![command.clone()]);
            let helm = worn("cap", HEAD, &[(ON_STRIKING, cast("Enchant", 10), 2)]);
            let character = with_a_mercenary(kind, sorceress, vec![helm]);
            let command = [id("Battle Command").into()];
            let with = mercenary_values(kind, &character, &command, &[of_an_item("Enchant")]);
            let fire = bounds(with.damage.as_ref(), DamageKind::Fire);
            assert_eq!(fire, Some((25, 36, None)));
        }
    }

    /// Shout of the character and Shout of an item of the mercenary: the highest level counts once.
    /// 100 % at level 1, 140 % at level 5, 180 % at level 9.
    #[tag(unit)]
    #[test]
    fn a_skill_of_the_character_and_of_the_items_of_the_mercenary_counts_once() {
        let shout = || worn("cap", HEAD, &[(WHEN_STRUCK, cast("Shout", 5), 20)]);
        for kind in BOTH {
            let level = |points, timed: &[TimedSkillId], of_the_mercenary: &[TimedSkillId]| {
                let barbarian = character(BARBARIAN, &[("Shout", points)], Vec::new());
                let character = with_a_mercenary(kind, barbarian, vec![shout()]);
                let with = mercenary_values(kind, &character, timed, of_the_mercenary);
                let skills = of_the_skills(with.defense.as_ref()).into_iter();
                skills.map(|(_, level, _)| level).collect::<Vec<_>>()
            };
            let own = [id("Shout").into()];
            let of_the_item = [of_an_item("Shout")];
            assert_eq!(level(1, &own, &[]), [1]);
            assert_eq!(level(1, &[], &of_the_item), [5]);
            assert_eq!(level(1, &own, &of_the_item), [5]);
            assert_eq!(level(9, &own, &of_the_item), [9]);
        }
    }

    /// An item of the mercenary casts Holy Shield by itself: it asks for no shield.
    #[tag(unit)]
    #[test]
    fn a_skill_of_the_items_of_the_mercenary_asks_for_nothing_in_hand() {
        let helm = worn("cap", HEAD, &[(WHEN_STRUCK, cast("Holy Shield", 5), 5)]);
        for kind in BOTH {
            let amazon = character(AMAZON, &[], Vec::new());
            let character = with_a_mercenary(kind, amazon, vec![helm.clone()]);
            let choice = AuraChoice::default();
            let skills = available_mercenary_timed_skills(kind, &character, &choice);
            assert_eq!(lines(&skills), [("Holy Shield", 5, true)]);
        }
    }

    /// Battle Command raises the level of the passive skills too: Critical Strike, 1 point, then
    /// level 2.
    #[tag(unit)]
    #[test]
    fn battle_command_raises_the_passive_skills_of_the_advanced_statistics() {
        let ring = worn("rin", RING, &[(OTHER_SKILL, id("Battle Command"), 1)]);
        let points = [("Critical Strike", 1), ("Dodge", 1)];
        let amazon = character(AMAZON, &points, vec![ring]);
        let set = WeaponSet::First;
        for kind in BOTH {
            let levels = |timed: &[&str]| {
                let choice = choice(timed);
                let lines = character_passive_lines(kind, &amazon, set, &choice, Language::En);
                let (chances, _) = character_passive_chances(
                    kind,
                    &amazon,
                    set,
                    &choice,
                    Language::En,
                    Vec::new(),
                );
                (lines[0].level, chances[0].rolls[0].detail[0].source.clone())
            };
            let critical_strike = |level| Source::Skill {
                skill_id: id("Critical Strike"),
                level,
            };
            assert_eq!(levels(&[]), (1, critical_strike(1)));
            assert_eq!(levels(&["Battle Command"]), (2, critical_strike(2)));
        }
    }

    /// Concentrate and Berserk only add to the defense when they are active: their own hit already
    /// holds the rest.
    #[tag(unit)]
    #[test]
    fn an_active_skill_does_not_count_twice_in_its_own_hit() {
        let points = [("Concentrate", 5), ("Berserk", 5)];
        let barbarian = character(BARBARIAN, &points, vec![worn("hax", RIGHT, &[])]);
        for name in ["Concentrate", "Berserk"] {
            let without = hits(&barbarian, name, &[]);
            assert_eq!(hits(&barbarian, name, &[name]), without);
        }
    }
}
