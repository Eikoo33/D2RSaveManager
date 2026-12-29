//! The skills with a duration that a user can make active on the sheet of a character, as the API
//! answers them (`d2r_core::statistics::timed_skills`).

use std::collections::BTreeSet;

use d2r_core::placement::attributes::WeaponSet;
use d2r_core::statistics::timed_skills::TimedSkill;
use serde::{Serialize, Serializer};

use crate::scan::skills_dto::SkillNames;

/// A skill with a duration that a character can have active while it shows a weapon set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimedSkillOption {
    /// Identifier of the skill (`*Id` of `skills.txt`): it names the skill in a choice.
    pub skill_id: i32,
    /// Its name, in the item language.
    pub name: String,
    /// Key of its icon (`frontend/src/assets/skills/`).
    pub icon: String,
    /// Its level with the items, the one of the values that it changes.
    pub level: i64,
    /// The weapon set whose items give this level, 1 or 2: the one shown when both give the same.
    #[serde(serialize_with = "serialize_weapon_set")]
    pub weapon_set: WeaponSet,
    /// Whether it acts on the mercenary too.
    pub reaches_mercenary: bool,
    /// The other skills of the list that cannot be active with it.
    pub excludes: Vec<i32>,
    /// The group of its state (`group` of `states.txt`), null for a state without a group: it names
    /// a group of skills that exclude each other.
    pub group: Option<u32>,
    /// The skill of the list that gives the shape it asks for, null without one.
    pub asks_for: Option<i32>,
    /// Whether the user chose it.
    pub chosen: bool,
    /// Whether it counts in the values. A chosen skill does not count when the one it asks for is
    /// not active, nor when a chosen skill before it in the list excludes it.
    pub active: bool,
}

/// Writes `weapon_set` as its number.
fn serialize_weapon_set<S: Serializer>(
    weapon_set: &WeaponSet,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_u8(match weapon_set {
        WeaponSet::First => 1,
        WeaponSet::Second => 2,
    })
}

impl TimedSkillOption {
    /// The skill of the API, named by `names`, for a user who chose the skills `chosen`.
    pub(crate) fn new(skill: TimedSkill, chosen: &BTreeSet<i32>, names: &SkillNames<'_>) -> Self {
        TimedSkillOption {
            skill_id: skill.skill_id,
            name: names.skill(skill.skill_id),
            icon: names.skills.skill_icon(skill.skill_id),
            level: skill.level.with_items,
            weapon_set: skill.weapon_set,
            reaches_mercenary: skill.reaches_the_mercenary,
            excludes: skill.excludes,
            group: skill.group,
            asks_for: skill.asks_for,
            chosen: chosen.contains(&skill.skill_id),
            active: skill.active,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::game_mode::GameKind;
    use d2r_core::language::Language;
    use d2r_core::placement::attributes::WeaponSet;
    use d2r_core::statistics::SkillLevel;
    use d2r_core::statistics::timed_skills::TimedSkill;
    use d2r_test_tag::tag;
    use serde_json::json;

    use super::TimedSkillOption;
    use crate::scan::skills_dto::SkillNames;
    use crate::scan::statistics_dto::tests::NAMES;

    #[tag(unit)]
    #[test]
    fn a_skill_with_a_duration_is_written_with_what_the_choice_of_a_user_needs() {
        let describer = ItemDescriber::game(GameKind::Warlock);
        let names = SkillNames {
            skills: describer.skills_and_classes,
            strings: describer.strings,
            language: Language::Fr,
            sources: &NAMES,
        };
        let shout = TimedSkill {
            skill_id: 138,
            level: SkillLevel {
                base: 1,
                with_items: 13,
                detail: Vec::new(),
            },
            weapon_set: WeaponSet::Second,
            reaches_the_mercenary: true,
            excludes: Vec::new(),
            group: None,
            asks_for: None,
            active: true,
        };
        let written = |skill: TimedSkill, chosen: &[i32]| {
            let chosen: BTreeSet<i32> = chosen.iter().copied().collect();
            serde_json::to_value(TimedSkillOption::new(skill, &chosen, &names))
                .expect("serializable")
        };
        assert_eq!(
            written(shout.clone(), &[138, 239]),
            json!({
                "skillId": 138, "name": "Cri", "icon": "shout", "level": 13, "weaponSet": 2,
                "reachesMercenary": true, "excludes": [], "group": null,
                "asksFor": null, "chosen": true, "active": true,
            })
        );
        let rage = TimedSkill {
            skill_id: 232,
            weapon_set: WeaponSet::First,
            reaches_the_mercenary: false,
            excludes: vec![228, 233],
            group: Some(3),
            asks_for: Some(223),
            active: false,
            ..shout
        };
        assert_eq!(
            written(rage, &[138]),
            json!({
                "skillId": 232, "name": "Rage animale", "icon": "feralrage", "level": 13,
                "weaponSet": 1, "reachesMercenary": false, "excludes": [228, 233],
                "group": 3, "asksFor": 223, "chosen": false, "active": false,
            })
        );
    }
}
