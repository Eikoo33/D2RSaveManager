//! The skills that a character can put on its two skill buttons with a weapon set.

use d2r_save::character::Character;

use super::SkillLevel;
use super::auras::AuraChoice;
use super::selected_skill::{SelectedSkill, SkillOptions, character_selected_skill};
use super::skills::{CharacterSkill, character_skills};
use crate::game_mode::GameKind;
use crate::placement::attributes::WeaponSet;
use crate::skill_buttons::AcceptedButtons;
use crate::skill_formulas::FormulaLevel;
use crate::skills_and_classes::{SkillTreeCell, SkillsAndClasses};

/// The skill Attack, that every character has on both buttons.
pub const ATTACK: i32 = 0;
/// The skills that throw the weapon of the right hand, or the only one, and that of the left hand.
const THROW: i32 = 2;
const LEFT_HAND_THROW: i32 = 4;

/// A skill that a character can put on a button.
#[derive(Clone, Debug, PartialEq)]
pub struct UsableSkill {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// The points invested and the level with the items, `None` for Attack, Throw and Left Hand
    /// Throw, which have none.
    pub level: Option<FormulaLevel>,
    /// The place of a skill of its class in the skill trees, `None` for another skill.
    pub place: Option<SkillTreeCell>,
    /// Whether it is an aura: the one that is active while a button holds it.
    pub aura: bool,
    /// The buttons that accept it, at least one.
    pub buttons: AcceptedButtons,
}

/// The skills that `character` can put on a button with its items of `weapon_set`: Attack, Throw
/// and Left Hand Throw when it holds a weapon to throw, then the skills of its class in the order
/// of the save and those that its items give, of level 1 or more. The passive skills go on no
/// button. A skill that asks for another weapon is there: the game keeps it on its button.
pub fn usable_skills(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> Vec<UsableSkill> {
    let skills = SkillsAndClasses::game(kind);
    let levels = character_skills(kind, skills, character, weapon_set);
    let without_level = |skill_id| (skill_id, None, None);
    let throws = [THROW, LEFT_HAND_THROW]
        .into_iter()
        .filter(|&skill_id| has_the_weapon(kind, character, weapon_set, skill_id));
    let level_of = |skill: CharacterSkill| {
        let SkillLevel {
            base, with_items, ..
        } = skill.level;
        (with_items > 0).then_some(FormulaLevel { base, with_items })
    };
    let places = skills.class_skill_tree(character.class_id).into_iter();
    let of_the_class = places
        .zip(levels.class)
        .filter_map(|(place, skill)| Some((place.skill_id, Some(level_of(skill)?), Some(place))));
    let of_the_items = levels
        .items
        .into_iter()
        .map(|skill| (skill.skill_id, level_of(skill), None));
    std::iter::once(ATTACK)
        .chain(throws)
        .map(without_level)
        .chain(of_the_class)
        .chain(of_the_items)
        .map(|(skill_id, level, place)| UsableSkill {
            skill_id,
            level,
            place,
            aura: skills
                .skill_effects(skill_id)
                .is_some_and(|effects| effects.aura),
            buttons: skills.accepted_buttons(skill_id),
        })
        .filter(|skill| skill.buttons != AcceptedButtons::default())
        .collect()
}

/// Whether `character` holds with `weapon_set` the weapon that the skill `skill_id` asks for.
fn has_the_weapon(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    skill_id: i32,
) -> bool {
    let no_aura = AuraChoice::default();
    let values = character_selected_skill(
        kind,
        character,
        weapon_set,
        &no_aura,
        skill_id,
        SkillOptions::default(),
    );
    values != Some(SelectedSkill::OtherWeaponNeeded)
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat, Mode};
    use d2r_test_tag::tag;

    use super::{ATTACK, UsableSkill, usable_skills};
    use crate::game_mode::GameKind;
    use crate::placement::attributes::WeaponSet;
    use crate::skill_buttons::AcceptedButtons;
    use crate::skill_formulas::FormulaLevel;
    use crate::skills_and_classes::SkillsAndClasses;

    /// Classes (`Character.class_id`).
    const AMAZON: u8 = 0;
    const PALADIN: u8 = 3;
    const BARBARIAN: u8 = 4;

    /// Identifiers of statistics (`itemstatcost.txt`): `item_nonclassskill`, `item_singleskill`,
    /// `item_allskills` and `item_aura`.
    const ANY_CLASS_SKILL: i32 = 97;
    const SINGLE_SKILL: i32 = 107;
    const ALL_SKILLS: i32 = 127;
    const AURA: i32 = 151;

    const RIGHT_HAND: u8 = 4;
    const LEFT_HAND: u8 = 5;

    const BOTH: AcceptedButtons = AcceptedButtons {
        left: true,
        right: true,
    };
    const RIGHT: AcceptedButtons = AcceptedButtons {
        left: false,
        right: true,
    };

    /// The identifier of the skill `name`.
    fn id(name: &str) -> i32 {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        skills.skill_named(name).expect(name).id
    }

    /// Item of base `code` on the slot `slot`, with `stats`: identifier, parameter and value.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32, i32)]) -> Item {
        let stats = stats.iter();
        Item {
            code: code.to_owned(),
            stats: stats
                .map(|&(id, layer, value)| ItemStat { id, layer, value })
                .collect(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// A character of class `class_id`, with the points `points` in its skills, wearing `items`.
    fn character(class_id: u8, points: &[(&str, u8)], items: Vec<Item>) -> Character {
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(class_id);
        let points: Vec<(i32, u8)> = points.iter().map(|&(name, n)| (id(name), n)).collect();
        let points_of = |skill: i32| points.iter().find(|&&(id, _)| id == skill);
        Character {
            class_id,
            level: 90,
            strength: 100,
            dexterity: 100,
            skills: std::array::from_fn(|index| points_of(ids[index]).map_or(0, |&(_, n)| n)),
            items,
            ..Character::default()
        }
    }

    /// The skills that `character` can put on a button with the weapon set I, the same in both
    /// kinds of game.
    fn usable(character: &Character) -> Vec<UsableSkill> {
        let [expansion, warlock] = [GameKind::Expansion, GameKind::Warlock]
            .map(|kind| usable_skills(kind, character, WeaponSet::First));
        assert_eq!(expansion, warlock);
        warlock
    }

    fn ids(character: &Character) -> Vec<i32> {
        let skills = usable(character).into_iter();
        skills.map(|skill| skill.skill_id).collect()
    }

    #[tag(unit)]
    #[test]
    fn a_character_uses_attack_then_the_active_skills_of_its_class_that_have_a_level() {
        let amulet = worn("amu", 2, &[(ALL_SKILLS, 0, 2)]);
        let paladin = character(PALADIN, &[("Zeal", 3), ("Concentration", 1)], vec![amulet]);
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        let tree = skills.class_skill_tree(PALADIN);
        let place = |name| tree.iter().find(|cell| cell.skill_id == id(name)).cloned();
        let of_the_class = |name, base, aura, buttons| UsableSkill {
            skill_id: id(name),
            level: Some(FormulaLevel {
                base,
                with_items: base + 2,
            }),
            place: place(name),
            aura,
            buttons,
        };
        assert_eq!(
            usable(&paladin),
            [
                UsableSkill {
                    skill_id: ATTACK,
                    level: None,
                    place: None,
                    aura: false,
                    buttons: BOTH,
                },
                of_the_class("Zeal", 3, false, BOTH),
                of_the_class("Concentration", 1, true, RIGHT),
            ]
        );
        // Blade Mastery is an aura too in the table: a passive skill goes on no button
        let points = [("Blade Mastery", 5), ("Iron Skin", 1), ("Howl", 1)];
        assert_eq!(
            ids(&character(BARBARIAN, &points, vec![])),
            [ATTACK, id("Howl")]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_skills_that_an_item_gives_are_usable_but_not_its_aura() {
        let ring = worn(
            "rin",
            6,
            &[
                (ANY_CLASS_SKILL, id("Teleport"), 1),
                // a passive skill, and a skill that the tables do not have
                (ANY_CLASS_SKILL, id("Critical Strike"), 1),
                (ANY_CLASS_SKILL, 400_000, 1),
                (SINGLE_SKILL, id("Concentration"), 3),
                (AURA, id("Meditation"), 12),
            ],
        );
        let skills = usable(&character(PALADIN, &[], vec![ring]));
        let shown: Vec<_> = skills
            .iter()
            .map(|skill| {
                let level = skill.level.map(|level| (level.base, level.with_items));
                (skill.skill_id, level, skill.place.is_some())
            })
            .collect();
        assert_eq!(
            shown,
            [
                (ATTACK, None, false),
                (id("Concentration"), Some((0, 3)), true),
                (id("Teleport"), Some((0, 1)), false),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_throws_when_it_holds_a_weapon_to_throw() {
        let [throw, left_throw] = [id("Throw"), id("Left Hand Throw")];
        let with = |weapons| ids(&character(BARBARIAN, &[], weapons));
        let [axe, knife] = ["hax", "tkf"].map(|code| move |hand| worn(code, hand, &[]));
        assert_eq!(with(vec![]), [ATTACK]);
        assert_eq!(with(vec![axe(RIGHT_HAND)]), [ATTACK]);
        assert_eq!(with(vec![knife(RIGHT_HAND)]), [ATTACK, throw]);
        assert_eq!(
            with(vec![knife(RIGHT_HAND), knife(LEFT_HAND)]),
            [ATTACK, throw, left_throw]
        );
        let beside_an_axe = with(vec![axe(RIGHT_HAND), knife(LEFT_HAND)]);
        assert_eq!(beside_an_axe, [ATTACK, left_throw]);
        let skills = usable(&character(BARBARIAN, &[], vec![knife(RIGHT_HAND)]));
        assert_eq!((skills[1].level, skills[1].buttons), (None, BOTH));
    }

    #[tag(unit)]
    #[test]
    fn a_skill_that_asks_for_another_weapon_stays_usable() {
        let amazon = character(AMAZON, &[("Strafe", 1)], vec![]);
        assert_eq!(ids(&amazon), [ATTACK, id("Strafe")]);
    }
}
