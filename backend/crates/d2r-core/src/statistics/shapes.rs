//! The shapes of a Druid: a skill can ask for one of them (`State1` and `State2` of
//! `skills.txt`), and each shape changes the values of its skills.

use d2r_save::character::Character;
use serde::Serialize;

use super::Source;
use super::auras::sheet_totals;
use super::skills::{CharacterSkill, CharacterSkills, character_skills};
use crate::codec_tables::CodecTables;
use crate::game_mode::GameKind;
use crate::placement::attributes::{StatTotals, WeaponSet};
use crate::skill_effects::SkillEffects;
use crate::skills_and_classes::SkillsAndClasses;

/// A shape of a Druid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Shape {
    /// That of the skill Werewolf.
    Werewolf,
    /// That of the skill Werebear.
    Werebear,
}

impl Shape {
    /// Every shape, the default one first.
    const ALL: [Shape; 2] = [Shape::Werewolf, Shape::Werebear];

    /// The shape of state `state`.
    fn of_state(state: &str) -> Option<Shape> {
        Shape::ALL.into_iter().find(|shape| shape.state() == state)
    }

    /// Its state: a skill asks for it, and `aurastate` names it for the skill that gives the shape.
    fn state(self) -> &'static str {
        match self {
            Shape::Werewolf => "wolf",
            Shape::Werebear => "bear",
        }
    }
}

/// The shapes in which `character` can use the skill `skill_id` with its items of `weapon_set`,
/// the default one first: those that the skill asks for and whose own skill has a level. None for
/// a skill that asks for no shape.
pub fn possible_shapes(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    skill_id: i32,
) -> Vec<Shape> {
    let skills = SkillsAndClasses::game(kind);
    let Some(skill_use) = skills.skill_use(skill_id) else {
        return Vec::new();
    };
    let levels = character_skills(kind, skills, character, weapon_set);
    let possible = learned_shapes(skills, &levels, &skill_use.states);
    possible.map(|(shape, ..)| shape).collect()
}

/// The shape that one of the active skills `active` gives, among those that the skill `skill_id`
/// asks for; `None` without one.
pub fn active_shape_of(kind: GameKind, skill_id: i32, active: &[i32]) -> Option<Shape> {
    let skills = SkillsAndClasses::game(kind);
    let asked = &skills.skill_use(skill_id)?.states;
    active.iter().find_map(|&id| {
        let given = &skills.skill_effects(id)?.aura_state;
        Shape::of_state(given).filter(|_| asked.contains(given))
    })
}

/// The shapes that a skill of states `states` asks for and that a character of skills `levels`
/// has, the default one first, each one with the skill that gives it.
fn learned_shapes<'a>(
    skills: &'a SkillsAndClasses,
    levels: &'a CharacterSkills,
    states: &'a [String],
) -> impl Iterator<Item = (Shape, &'a CharacterSkill, &'a SkillEffects)> {
    let asked = Shape::ALL
        .into_iter()
        .filter(|shape| states.iter().any(|state| state == shape.state()));
    asked.filter_map(|shape| {
        let mut learned = levels.class.iter().chain(&levels.items);
        learned.find_map(|skill| {
            let effects = skills
                .skill_effects(skill.skill_id)
                .filter(|effects| effects.aura_state == shape.state())
                .filter(|_| skill.level.with_items > 0)?;
            Some((shape, skill, effects))
        })
    })
}

/// The shape that the active skills `active` give, with what it gives, `None` without one.
fn active_shape<'a>(
    skills: &SkillsAndClasses,
    active: &'a [(Source, StatTotals)],
) -> Option<(Shape, &'a (Source, StatTotals))> {
    active.iter().find_map(|bonus| {
        let effects = skills.skill_effects(skill_of(&bonus.0)?)?;
        Some((Shape::of_state(&effects.aura_state)?, bonus))
    })
}

/// Whether the bonus of `source`, an active skill, stays with a skill that asks for a shape and
/// has it from the source `shape`: neither the skill of a shape, whose bonus counts apart, nor one
/// that asks for another shape do.
pub(super) fn stays_with_the_shape(
    skills: &SkillsAndClasses,
    source: &Source,
    shape: &Source,
) -> bool {
    let state = |source| Some(&skills.skill_effects(skill_of(source)?)?.aura_state);
    let gives_one = state(source).is_some_and(|state| Shape::of_state(state).is_some());
    let asked = skill_of(source).and_then(|id| skills.skill_use(id));
    let asked = asked.map_or(&[][..], |skill_use| &skill_use.states);
    !gives_one && (asked.is_empty() || state(shape).is_some_and(|state| asked.contains(state)))
}

/// The identifier of the skill `source`, `None` for another source.
fn skill_of(source: &Source) -> Option<i32> {
    match source {
        Source::Skill { skill_id, .. } => Some(*skill_id),
        _ => None,
    }
}

/// What the shape of a Druid that a skill asks for gives, the shapes being the `states` of the
/// skill: that of the shape `chosen`, or that of the active skills `active`, or the first possible
/// one. The active one counts as it is, at the level of the weapon set that gives it. Nothing for a
/// skill without a shape. `None` when no skill gives a shape of `states`, neither an active one nor
/// one of `levels`.
pub(super) fn shape_bonuses(
    tables: &CodecTables,
    skills: &SkillsAndClasses,
    levels: &CharacterSkills,
    active: &[(Source, StatTotals)],
    states: &[String],
    chosen: Option<Shape>,
) -> Option<Vec<(Source, StatTotals)>> {
    if states.is_empty() {
        return Some(Vec::new());
    }
    let active = active_shape(skills, active);
    let active = active.filter(|(shape, _)| states.iter().any(|state| state == shape.state()));
    if let Some((shape, bonus)) = active
        && chosen.is_none_or(|chosen| chosen == shape)
    {
        return Some(vec![bonus.clone()]);
    }
    let possible = || learned_shapes(skills, levels, states);
    let (_, skill, effects) = possible()
        .find(|&(shape, ..)| Some(shape) == chosen)
        .or_else(|| possible().next())?;
    let lines = effects.aura_stats.iter();
    // only the life reads another skill, and a hit has no value for it
    let totals = sheet_totals(tables, effects, lines, &skill.level, &|_| None);
    let source = Source::Skill {
        skill_id: skill.skill_id,
        level: skill.level.with_items,
    };
    Some(vec![(source, totals)])
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat, Mode};
    use d2r_test_tag::tag;

    use super::Shape::{self, Werebear, Werewolf};
    use super::{active_shape_of, possible_shapes};
    use crate::game_mode::GameKind;
    use crate::placement::attributes::WeaponSet;
    use crate::skills_and_classes::SkillsAndClasses;
    use crate::statistics::auras::AuraChoice;
    use crate::statistics::damage::DamageKind;
    use crate::statistics::selected_skill::{
        SelectedSkill, SkillOptions, character_selected_skill,
    };

    const DRUID: u8 = 5;

    /// The identifier of the skill `name`.
    fn id(name: &str) -> i32 {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        skills.skill_named(name).expect(name).id
    }

    /// A druid of level 90, of 100 strength and 100 dexterity, with the points `points` in its
    /// skills. It holds a hand axe of 20–100, that its strength raises by 100 %, and its ring gives
    /// a level to the skills `given`.
    fn druid(points: &[(&str, u8)], given: &[&str]) -> Character {
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(DRUID);
        let worn = |code: &str, body_location, stats| Item {
            code: code.to_owned(),
            stats,
            mode: Mode::Equipped,
            body_location,
            ..Item::new(0)
        };
        let stat = |id, layer, value| ItemStat { id, layer, value };
        // `mindamage`, `maxdamage` and `item_singleskill`
        let axe = worn("hax", 4, vec![stat(21, 0, 17), stat(22, 0, 94)]);
        let given = given.iter().map(|name| stat(107, id(name), 1)).collect();
        let points: Vec<(i32, u8)> = points.iter().map(|&(name, n)| (id(name), n)).collect();
        let points_of = |skill: i32| points.iter().find(|&&(id, _)| id == skill);
        Character {
            class_id: DRUID,
            level: 90,
            strength: 100,
            dexterity: 100,
            skills: std::array::from_fn(|index| points_of(ids[index]).map_or(0, |&(_, n)| n)),
            items: vec![axe, worn("rin", 6, given)],
            ..Character::default()
        }
    }

    /// The attack rating and the damages of the skill `name` of `druid` in the shape `shape`, the
    /// same in both kinds of game; `None` without a value.
    fn shown(druid: &Character, name: &str, shape: Option<Shape>) -> Option<(i64, Vec<Bounds>)> {
        let Some(SelectedSkill::Hits(hits)) = selected(druid, name, shape) else {
            return None;
        };
        let hit = &hits.weapons[0];
        let rating = hit.attack_rating.as_ref().expect("an attack rating").value;
        let damages = hit.damage.iter().flatten();
        let bounds = damages.map(|damage| (damage.kind, damage.min, damage.max));
        Some((rating, bounds.collect()))
    }

    /// The kind of a damage, its minimum and its maximum.
    type Bounds = (DamageKind, i64, i64);

    /// The shapes in which `druid` can use the skill `name`.
    fn possible(druid: &Character, name: &str) -> Vec<Shape> {
        let [expansion, warlock] = [GameKind::Expansion, GameKind::Warlock]
            .map(|kind| possible_shapes(kind, druid, WeaponSet::First, id(name)));
        assert_eq!(expansion, warlock);
        warlock
    }

    /// A skill that asks for another state has no value: a new shape of the game shows here.
    #[tag(unit)]
    #[test]
    fn the_skills_of_the_classes_ask_for_no_other_state_than_the_two_shapes() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let skills = SkillsAndClasses::game(kind);
            let ids = (0..8).flat_map(|class_id| skills.class_skill_ids(class_id));
            let uses = ids.filter_map(|skill_id| skills.skill_use(skill_id));
            let states: BTreeSet<&str> = uses
                .flat_map(|skill_use| &skill_use.states)
                .map(String::as_str)
                .collect();
            assert_eq!(states, Shape::ALL.map(Shape::state).into(), "{kind:?}");
        }
    }

    /// What `druid` gets from the skill `name` in the shape `shape`, the same in both kinds of game.
    fn selected(druid: &Character, name: &str, shape: Option<Shape>) -> Option<SelectedSkill> {
        let choice = AuraChoice::default();
        let [expansion, warlock] = [GameKind::Expansion, GameKind::Warlock].map(|kind| {
            let set = WeaponSet::First;
            let options = SkillOptions {
                shape,
                ..SkillOptions::default()
            };
            character_selected_skill(kind, druid, set, &choice, id(name), options)
        });
        assert_eq!(expansion, warlock);
        warlock
    }

    /// Every skill of a class that asks for a shape, with what it gives without a shape, with the
    /// werewolf and with the werebear. The calculation of Hunger is not known.
    #[tag(unit)]
    #[test]
    fn a_skill_of_a_shape_has_a_value_only_with_the_skill_of_this_shape() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let skills = SkillsAndClasses::game(kind);
            let ids = (0..8).flat_map(|class_id| skills.class_skill_ids(class_id));
            let asks = |id: &i32| {
                let skill_use = skills.skill_use(*id);
                skill_use.is_some_and(|skill_use| !skill_use.states.is_empty())
            };
            let asking: BTreeSet<i32> = ids.filter(asks).collect();
            let gives = |name: &str| {
                let shapes: [&[(&str, u8)]; 3] = [&[], &[("Wearwolf", 1)], &[("Wearbear", 1)]];
                shapes.map(|shape| {
                    let druid = druid(&[&[(name, 1)], shape].concat(), &[]);
                    match selected(&druid, name, None) {
                        Some(SelectedSkill::Hits(_)) => "hits",
                        Some(SelectedSkill::Spell(_)) => "spell",
                        _ => "nothing",
                    }
                })
            };
            let expected = [
                ("Feral Rage", ["nothing", "hits", "nothing"]),
                ("Maul", ["nothing", "nothing", "hits"]),
                ("Rabies", ["nothing", "hits", "nothing"]),
                ("Fire Claws", ["nothing", "hits", "hits"]),
                ("Hunger", ["nothing", "nothing", "nothing"]),
                ("Shock Wave", ["nothing", "nothing", "spell"]),
                ("Fury", ["nothing", "hits", "nothing"]),
            ];
            assert_eq!(asking, expected.map(|(name, _)| id(name)).into());
            for (name, given) in expected {
                assert_eq!(gives(name), given, "{kind:?}, {name}");
            }
        }
    }

    /// Shock Wave, level 5: 10 + 4 × 3 and 20 + 4 × 3. The percent of damage of the werebear raises
    /// the hits, not the damage of a spell.
    #[tag(unit)]
    #[test]
    fn the_shape_that_a_spell_asks_for_does_not_change_its_damage() {
        let of = |bear, shape| {
            let points = [("Shock Wave", 5), ("Wearwolf", 1), ("Wearbear", bear)];
            let shown = selected(&druid(&points, &[]), "Shock Wave", shape);
            let Some(SelectedSkill::Spell(damages)) = shown else {
                return None;
            };
            let bounds = damages.iter().map(|damage| (damage.min, damage.max));
            Some(bounds.collect::<Vec<_>>())
        };
        for shape in [None, Some(Werewolf), Some(Werebear)] {
            assert_eq!(of(0, shape), None);
            assert_eq!(of(1, shape), Some(vec![(22, 32)]));
            assert_eq!(of(20, shape), Some(vec![(22, 32)]));
        }
    }

    /// Fire Claws, level 5: 50 + 4 × 15 = 110 %, and 32 + 4 × 16 = 96 and 48 + 4 × 17 = 116 of
    /// fire. Wearwolf, level 4, gives 95 % of attack rating and Wearbear, level 3, 85 % of damage.
    /// The attack rating of the Druid is 470.
    #[tag(unit)]
    #[test]
    fn a_skill_of_two_shapes_has_the_values_of_the_chosen_one_and_of_the_werewolf_by_default() {
        let druid_with =
            |shapes: &[(&str, u8)]| druid(&[&[("Fire Claws", 5)], shapes].concat(), &[]);
        let fire = (DamageKind::Fire, 96, 116);
        let wolf = Some((1433, vec![(DamageKind::Physical, 40, 200), fire]));
        let bear = Some((987, vec![(DamageKind::Physical, 57, 285), fire]));
        let of = |druid: &Character, shape| shown(druid, "Fire Claws", shape);
        let both = druid_with(&[("Wearwolf", 4), ("Wearbear", 3)]);
        assert_eq!(of(&both, Some(Werewolf)), wolf);
        assert_eq!(of(&both, Some(Werebear)), bear);
        assert_eq!(of(&both, None), wolf);
        // the only possible shape, whatever the choice
        for choice in [None, Some(Werewolf), Some(Werebear)] {
            assert_eq!(of(&druid_with(&[("Wearwolf", 4)]), choice), wolf);
            assert_eq!(of(&druid_with(&[("Wearbear", 3)]), choice), bear);
            assert_eq!(of(&druid_with(&[]), choice), None);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_skill_of_one_shape_ignores_the_choice() {
        let points = [("Fury", 5), ("Maul", 5), ("Wearwolf", 1), ("Wearbear", 1)];
        let druid = druid(&points, &[]);
        for name in ["Fury", "Maul", "Attack"] {
            let expected = shown(&druid, name, None);
            assert!(expected.is_some(), "{name}");
            for shape in [Werewolf, Werebear] {
                assert_eq!(shown(&druid, name, Some(shape)), expected, "{name}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_possible_shapes_are_those_of_the_skill_that_the_druid_has() {
        let points = [("Fire Claws", 1), ("Wearwolf", 1), ("Wearbear", 1)];
        let both = druid(&points, &[]);
        for (name, expected) in [
            ("Fire Claws", &[Werewolf, Werebear][..]),
            ("Hunger", &[Werewolf, Werebear]),
            ("Fury", &[Werewolf]),
            ("Rabies", &[Werewolf]),
            ("Maul", &[Werebear]),
            ("Shock Wave", &[Werebear]),
            ("Tornado", &[]),
        ] {
            assert_eq!(possible(&both, name), expected, "{name}");
        }
        assert_eq!(possible(&druid(&[], &[]), "Fire Claws"), []);
        // an item gives the shape
        let bear = druid(&[], &["Wearbear"]);
        assert_eq!(possible(&bear, "Fire Claws"), [Werebear]);
        let unknown = possible_shapes(GameKind::Warlock, &both, WeaponSet::First, -1);
        assert_eq!(unknown, []);
    }

    #[tag(unit)]
    #[test]
    fn the_active_shape_is_one_that_the_skill_asks_for() {
        let of = |skill: &str, active: &[&str]| {
            let active: Vec<i32> = active.iter().map(|name| id(name)).collect();
            active_shape_of(GameKind::Warlock, id(skill), &active)
        };
        assert_eq!(of("Fire Claws", &["Consume", "Wearbear"]), Some(Werebear));
        assert_eq!(of("Fury", &["Wearwolf"]), Some(Werewolf));
        assert_eq!(of("Fury", &["Wearbear"]), None);
        assert_eq!(of("Tornado", &["Wearwolf"]), None);
        assert_eq!(of("Fire Claws", &[]), None);
    }
}
