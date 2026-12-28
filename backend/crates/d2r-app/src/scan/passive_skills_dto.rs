//! What the passive skills of a character give that no value of its sheet shows, as the API
//! answers it (`d2r_core::statistics::passive_lines`).

use d2r_core::statistics::passive_lines::PassiveSkillLines;
use serde::Serialize;

use crate::scan::statistics_dto::SourceNames;

/// A passive skill of a character, with what it gives that no value of the sheet shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PassiveSkill {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Its name, in the item language.
    pub name: String,
    /// Its level with the items.
    pub level: i64,
    /// The texts of the game for what it gives, in the item language, at least one.
    pub lines: Vec<String>,
}

impl PassiveSkill {
    /// The skill of the API, named by `names`.
    pub fn new(skill: PassiveSkillLines, names: &SourceNames<'_>) -> Self {
        PassiveSkill {
            skill_id: skill.skill_id,
            name: (names.skill)(skill.skill_id),
            level: skill.level,
            lines: skill.lines,
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::statistics::passive_lines::PassiveSkillLines;
    use d2r_test_tag::tag;

    use super::PassiveSkill;
    use crate::scan::statistics_dto::tests::NAMES;

    #[tag(unit)]
    #[test]
    fn a_passive_skill_is_written_with_its_name_its_level_and_its_lines() {
        let skill = PassiveSkillLines {
            skill_id: 13,
            level: 7,
            lines: vec!["42% chance".to_owned()],
        };
        assert_eq!(
            serde_json::to_string(&PassiveSkill::new(skill, &NAMES)).expect("serializable"),
            format!(
                r#"{{"skillId":13,"name":"{}","level":7,"lines":["42% chance"]}}"#,
                (NAMES.skill)(13)
            )
        );
    }
}
