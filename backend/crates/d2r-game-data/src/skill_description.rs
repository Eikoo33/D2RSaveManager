//! The lines of the description of a skill (`skilldesc.txt`): what the game writes on it for a
//! level of the skill.

use d2r_save::txt_table::TxtTable;

use crate::skill_effects::texts_with_formulas;

/// Number of the lines of a description (`descline1`, `descline2`…).
const LINE_COUNT: usize = 6;

/// A line of the description of a skill.
#[derive(Debug, PartialEq, Eq)]
pub struct DescriptionLine {
    /// Key of its text (`desctexta1` to `desctexta6`).
    pub text_key: String,
    /// The formula of the number of the text (`desccalca1` to `desccalca6`), empty without one.
    pub formula: String,
}

/// The lines of row `row` of `skilldesc.txt`, in the order of the columns.
pub(crate) fn description_lines(table: &TxtTable, row: usize) -> Vec<DescriptionLine> {
    texts_with_formulas(table, row, "desctexta", "desccalca", LINE_COUNT)
        .map(|(text_key, formula)| DescriptionLine { text_key, formula })
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use super::DescriptionLine;
    use crate::skills_and_classes::SkillsAndClasses;

    #[tag(unit)]
    #[test]
    fn a_description_has_the_text_and_the_formula_of_each_line() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let skills = SkillsAndClasses::game(kind);
            let id = skills.skill_named("Throwing Mastery").expect("a skill").id;
            let lines: Vec<(&str, &str)> = skills
                .skill_description(id)
                .iter()
                .map(|DescriptionLine { text_key, formula }| (text_key.as_str(), formula.as_str()))
                .collect();
            assert_eq!(
                lines,
                [
                    ("StrSkillReplenishOnCrit", ""),
                    ("StrSkillNoConsumeChance", "manc"),
                    ("StrSkillPiercingChance", "mapi"),
                    ("eskillincasemasteryX", "macr"),
                    ("StrSkillDamagePercent", "madm"),
                    ("StrSkill22", "math"),
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_empty_line_a_missing_description_and_an_unknown_skill_have_no_text() {
        let skills = SkillsAndClasses::parse(
            "skill\t*Id\tskilldesc\nA\t1\ta\nB\t2\t\n",
            concat!(
                "skilldesc\tdesctexta1\tdesccalca1\tdesctexta3\tdesccalca3\n",
                "a\t\tlvl\ttext\t\"min(lvl,2)\"\n"
            ),
            "",
        );
        let line = DescriptionLine {
            text_key: "text".to_owned(),
            formula: "min(lvl,2)".to_owned(),
        };
        assert_eq!(skills.skill_description(1), [line]);
        assert_eq!(skills.skill_description(2), []);
        assert_eq!(skills.skill_description(3), []);
    }
}
