//! The skills with a duration that a user can make active on the sheet of a character, as the API
//! answers them (`d2r_core::statistics::timed_skills`).

use std::collections::BTreeSet;

use d2r_core::placement::attributes::WeaponSet;
use d2r_core::statistics::skills::{CastTrigger, ItemCast};
use d2r_core::statistics::timed_skills::{TimedSkill, TimedSkillId};
use serde::{Serialize, Serializer};

use crate::scan::skills_dto::SkillNames;

/// A skill with a duration that a character can have active while it shows a weapon set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimedSkillOption {
    /// What names the line in the list and in a choice: `60` for the skill 60 of the character,
    /// `60i` for the one of an item.
    pub id: String,
    /// Identifier of the skill (`*Id` of `skills.txt`).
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
    /// The item that gives it, null for the skill of the character.
    pub item: Option<TimedSkillItem>,
    /// Whether it acts on the mercenary too.
    pub reaches_mercenary: bool,
    /// The other skills of the list that cannot be active with it.
    pub excludes: Vec<String>,
    /// The group of its state (`group` of `states.txt`), null for a state without a group: it names
    /// a group of skills that exclude each other.
    pub group: Option<u32>,
    /// The skill of the list that gives the shape it asks for, null without one.
    pub asks_for: Option<String>,
    /// Whether the user chose it.
    pub chosen: bool,
    /// Whether it counts in the values. A chosen skill does not count when the one it asks for is
    /// not active, nor when a chosen skill before it in the list excludes it.
    pub active: bool,
}

/// The item that casts a skill by itself or holds it in charges.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TimedSkillItem {
    /// Name of the item, or of the set whose bonus gives the skill, in the item language.
    pub name: String,
    /// What casts the skill: `attack`, `striking`, `kill`, `struck` or `charges`.
    pub trigger: CastTrigger,
    /// The chance to cast it, in percent, null for charges.
    pub chance: Option<i64>,
}

impl TimedSkillItem {
    /// The item of the API for `cast`, named by `names`.
    fn new(cast: ItemCast, names: &SkillNames<'_>) -> Self {
        let name = names.sources.name(cast.source).name;
        TimedSkillItem {
            name: name.expect("an item and a set have a name"),
            trigger: cast.trigger,
            chance: cast.chance,
        }
    }
}

/// Writes `weapon_set` as its number, 1 or 2.
pub fn serialize_weapon_set<S: Serializer>(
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
    pub(crate) fn new(
        skill: TimedSkill,
        chosen: &BTreeSet<TimedSkillId>,
        names: &SkillNames<'_>,
    ) -> Self {
        let id = skill.id();
        TimedSkillOption {
            id: id.to_string(),
            skill_id: skill.skill_id,
            name: names.skill(skill.skill_id),
            icon: names.skills.skill_icon(skill.skill_id),
            level: skill.level.with_items,
            weapon_set: skill.weapon_set,
            item: skill.item.map(|cast| TimedSkillItem::new(cast, names)),
            reaches_mercenary: skill.reaches_the_mercenary,
            excludes: skill.excludes.iter().map(ToString::to_string).collect(),
            group: skill.group,
            asks_for: skill.asks_for.map(|shape| shape.to_string()),
            chosen: chosen.contains(&id),
            active: skill.active,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::placement::attributes::WeaponSet;
    use d2r_core::statistics::skills::{CastTrigger, ItemCast};
    use d2r_core::statistics::timed_skills::{TimedSkill, TimedSkillId};
    use d2r_core::statistics::{SkillLevel, Source};
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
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
            item: None,
            reaches_the_mercenary: true,
            excludes: Vec::new(),
            group: None,
            asks_for: None,
            active: true,
        };
        let written = |skill: TimedSkill, chosen: &[i32]| {
            let chosen: BTreeSet<TimedSkillId> = chosen.iter().copied().map(Into::into).collect();
            serde_json::to_value(TimedSkillOption::new(skill, &chosen, &names))
                .expect("serializable")
        };
        assert_eq!(
            written(shout.clone(), &[138, 239]),
            json!({
                "id": "138", "skillId": 138, "name": "Cri", "icon": "shout", "level": 13, "weaponSet": 2, "item": null,
                "reachesMercenary": true, "excludes": [], "group": null,
                "asksFor": null, "chosen": true, "active": true,
            })
        );
        let rage = TimedSkill {
            skill_id: 232,
            weapon_set: WeaponSet::First,
            reaches_the_mercenary: false,
            excludes: vec![228.into(), 233.into()],
            group: Some(3),
            asks_for: Some(223.into()),
            active: false,
            ..shout.clone()
        };
        assert_eq!(
            written(rage, &[138]),
            json!({
                "id": "232", "skillId": 232, "name": "Rage animale", "icon": "feralrage", "level": 13,
                "weaponSet": 1, "item": null, "reachesMercenary": false, "excludes": ["228", "233"],
                "group": 3, "asksFor": "223", "chosen": false, "active": false,
            })
        );

        // the same skill in the items: its own line, which the skill of the character is not
        let of_the_item = |trigger, chance, source| TimedSkill {
            item: Some(ItemCast {
                skill_id: 138,
                level: 13,
                trigger,
                chance,
                source,
            }),
            excludes: vec![138.into()],
            ..shout.clone()
        };
        let index = Source::Item { index: 3 };
        let line = |skill: TimedSkill, chosen: &[TimedSkillId]| {
            let chosen = chosen.iter().copied().collect();
            let line = TimedSkillOption::new(skill, &chosen, &names);
            serde_json::to_value(line).expect("serializable")
        };
        let struck = of_the_item(CastTrigger::Struck, Some(20), index);
        let id = struck.id();
        let written = line(struck.clone(), &[138.into()]);
        assert_eq!(written["id"], "138i");
        assert_eq!(written["skillId"], 138);
        assert_eq!(written["excludes"], json!(["138"]));
        assert_eq!(written["chosen"], false);
        assert_eq!(line(struck, &[id])["chosen"], true);
        let item = |trigger, chance, source| {
            line(of_the_item(trigger, chance, source), &[])["item"].clone()
        };
        let set = || Source::SetBonus {
            set_key: "Orphan".to_owned(),
            pieces: 2,
        };
        assert_eq!(
            written["item"],
            json!({ "name": "Item 3", "trigger": "struck", "chance": 20 })
        );
        for (trigger, text) in [
            (CastTrigger::Attack, "attack"),
            (CastTrigger::Striking, "striking"),
            (CastTrigger::Kill, "kill"),
        ] {
            let expected = json!({ "name": "Set Orphan", "trigger": text, "chance": 5 });
            assert_eq!(item(trigger, Some(5), set()), expected);
        }
        assert_eq!(
            item(CastTrigger::Charges, None, set()),
            json!({ "name": "Set Orphan", "trigger": "charges", "chance": null })
        );
    }
}
