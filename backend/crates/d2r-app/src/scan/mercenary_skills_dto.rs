//! The skills of the mercenary of a character, as the API answers them: those that it has, the one
//! whose values are shown, and its aura.

use d2r_core::placement::attributes::WeaponSet;
use d2r_core::statistics::auras::AuraChoice;
use d2r_core::statistics::mercenary_skills::{ShownMercenarySkills, mercenary_skills};
use d2r_core::statistics::selected_skill::mercenary_selected_skill;
use d2r_core::statistics::skills::CharacterSkill;
use d2r_core::statistics::timed_skills::counted_level_of_the_mercenary;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::skills_and_classes::SkillElement;
use d2r_save::character::Character;
use serde::Serialize;

use crate::scan::skill_buttons_dto::SkillValues;
use crate::scan::skills_dto::SkillNames;

/// The skills of a mercenary.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct MercenarySkills {
    /// Its skills, in the order of `hireling.txt`.
    pub usable: Vec<MercenarySkill>,
    /// Its attack skill whose values are shown.
    pub attack: MercenaryAttack,
    /// Its aura, null without one.
    pub aura: Option<MercenaryAuraSkill>,
}

/// A skill of a mercenary.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MercenarySkill {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub id: i32,
    /// Its name, in the item language.
    pub name: String,
    /// Key of its icon (`frontend/src/assets/skills/`).
    pub icon: String,
    /// Its damage element (`EType` of `skills.txt`), null without one.
    pub element: Option<SkillElement>,
    /// Its level at the level of the mercenary, without the items.
    pub base: i64,
    /// Its level with the items that the mercenary wears.
    pub level: i64,
    /// Whether it is the aura of the mercenary, always active: not an attack skill.
    pub aura: bool,
}

/// The attack skill of a mercenary, and its values.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MercenaryAttack {
    /// Identifier of the skill, one of [`MercenarySkills::usable`].
    pub skill_id: i32,
    /// Identifier of the skill shown without a choice of the user.
    pub default_skill_id: i32,
    /// Its level in the values: the one of [`MercenarySkills::usable`], raised by Battle Command of the
    /// character when it is active.
    pub level: i64,
    /// The values of the skill with the weapon set I of the character, then II: the auras that act
    /// on the mercenary differ.
    pub values: [SkillValues; 2],
}

/// The aura of a mercenary, and the damage that it deals around the mercenary.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MercenaryAuraSkill {
    /// Identifier of the aura, one of [`MercenarySkills::usable`].
    pub skill_id: i32,
    /// Its level in the values, as [`MercenaryAttack::level`].
    pub level: i64,
    /// The values of the aura.
    pub values: SkillValues,
}

impl MercenarySkills {
    /// The skills of the mercenary of `character` and the values of those that are `shown`, the
    /// auras of `auras` counted. `names` names the skills and the sources.
    pub(crate) fn new(
        kind: GameKind,
        character: &Character,
        shown: ShownMercenarySkills,
        auras: &AuraChoice,
        names: &SkillNames<'_>,
    ) -> Self {
        let values = |weapon_set, skill_id| {
            let values = mercenary_selected_skill(kind, character, weapon_set, auras, skill_id);
            SkillValues::new(values, names.sources)
        };
        // Battle Command raises the levels whatever the weapon set
        let level = |skill_id| {
            let set = WeaponSet::First;
            let level = counted_level_of_the_mercenary(kind, character, set, auras, skill_id);
            level.unwrap_or_default()
        };
        let usable = mercenary_skills(kind, character);
        MercenarySkills {
            usable: usable
                .iter()
                .map(|skill| MercenarySkill::new(skill, shown.aura, names))
                .collect(),
            attack: MercenaryAttack {
                skill_id: shown.attack,
                default_skill_id: shown.default_attack,
                level: level(shown.attack),
                values: [WeaponSet::First, WeaponSet::Second]
                    .map(|weapon_set| values(weapon_set, shown.attack)),
            },
            // no aura changes the damage of another one
            aura: shown.aura.map(|skill_id| MercenaryAuraSkill {
                skill_id,
                level: level(skill_id),
                values: values(WeaponSet::First, skill_id),
            }),
        }
    }
}

impl MercenarySkill {
    /// The skill of the API, `aura` being that of the mercenary, named by `names`.
    fn new(skill: &CharacterSkill, aura: Option<i32>, names: &SkillNames<'_>) -> Self {
        let id = skill.skill_id;
        MercenarySkill {
            id,
            name: names.skill(id),
            icon: names.skills.skill_icon(id),
            element: names.skills.skill_element(id),
            base: skill.level.base,
            level: skill.level.with_items,
            aura: aura == Some(id),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::statistics::auras::{AuraChoice, AuraOrigin};
    use d2r_core::statistics::mercenary_skills::ShownMercenarySkills;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_game_data::mercenaries::Mercenaries;
    use d2r_save::character::Character;
    use d2r_test_tag::tag;
    use serde_json::{Value, json};

    use super::MercenarySkills;
    use crate::scan::skills_dto::SkillNames;
    use crate::scan::statistics_dto::tests::NAMES;

    const JAB: i32 = 10;
    const HOLY_FREEZE: i32 = 114;
    const IRON_SKIN: i32 = 145;

    /// The JSON of the skills of a mercenary of type `mercenary_type`, of level 80 and without any
    /// item, the skill `asked` chosen by a user.
    fn json_of(mercenary_type: u16, asked: Option<i32>, auras: &AuraChoice) -> Value {
        let kind = GameKind::Warlock;
        let experience = Mercenaries::game(kind).level_experience(mercenary_type, 80);
        let character = Character {
            has_mercenary: true,
            mercenary_type: Some(mercenary_type),
            mercenary_experience: experience.and_then(|points| u32::try_from(points).ok()),
            ..Character::default()
        };
        let describer = ItemDescriber::game(kind);
        let names = SkillNames {
            skills: describer.skills_and_classes,
            strings: describer.strings,
            language: Language::Fr,
            sources: &NAMES,
        };
        let shown = ShownMercenarySkills::of(kind, &character, asked).expect("a mercenary");
        let skills = MercenarySkills::new(kind, &character, shown, auras, &names);
        serde_json::to_value(skills).expect("serializable")
    }

    #[tag(unit)]
    #[test]
    fn the_skills_have_their_name_their_icon_and_their_levels() {
        let skills = json_of(34, None, &AuraChoice::default());
        assert_eq!(
            skills["usable"],
            json!([
                {
                    "id": 10, "name": "Coup", "icon": "jab", "element": null, "base": 23,
                    "level": 23, "aura": false,
                },
                {
                    "id": 114, "name": "Immobilisation sacrée", "icon": "holyfreeze",
                    "element": "cold", "base": 16, "level": 16, "aura": true,
                },
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_attack_and_the_aura_have_their_values() {
        let holy_freeze = AuraChoice {
            others: [(AuraOrigin::Mercenary, HOLY_FREEZE)].into(),
            ..AuraChoice::default()
        };
        let skills = json_of(34, None, &holy_freeze);
        assert_eq!(skills["attack"]["skillId"], JAB);
        assert_eq!(skills["attack"]["defaultSkillId"], JAB);
        let without = json_of(34, None, &AuraChoice::default());
        for set in 0..2 {
            let kinds = |skills: &Value| {
                let values = &skills["attack"]["values"][set];
                assert_eq!(values["kind"], "hits");
                let damage = values["hits"][0]["damage"].as_array().expect("a damage");
                damage
                    .iter()
                    .map(|line| line["kind"].clone())
                    .collect::<Vec<_>>()
            };
            assert_eq!(kinds(&skills), ["physical", "cold"]);
            assert_eq!(kinds(&without), ["physical"]);
        }
        // the damage around the mercenary does not depend on the choice of the auras
        assert_eq!(skills["aura"], without["aura"]);
        let aura = &skills["aura"];
        assert_eq!(aura["skillId"], HOLY_FREEZE);
        assert_eq!(aura["values"]["kind"], "spell");
        let damage = &aura["values"]["damage"][0];
        assert_eq!(
            (&damage["kind"], &damage["min"], &damage["max"]),
            (&json!("cold"), &json!(25), &json!(52))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_skill_chosen_has_its_values_and_a_mercenary_may_have_no_aura() {
        let skills = json_of(38, Some(IRON_SKIN), &AuraChoice::default());
        assert_eq!(skills["attack"]["skillId"], IRON_SKIN);
        assert_eq!(skills["attack"]["defaultSkillId"], 147);
        for set in 0..2 {
            assert_eq!(skills["attack"]["values"][set]["kind"], "none");
        }
        assert_eq!(skills["aura"], Value::Null);
    }
}
