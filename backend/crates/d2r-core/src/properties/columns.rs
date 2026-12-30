//! The properties a row of a table gives: `uniqueitems.txt`, `setitems.txt`, `sets.txt`,
//! `runes.txt`, each with its own names of columns.

use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_save::txt_table::TxtTable;

use super::Property;

/// Columns of a property, without their suffix: its code, its parameter, its minimum and its
/// maximum.
pub(crate) type PropertyColumns = [&'static str; 4];

/// The property of the row `row` in the columns `columns` followed by `suffix`, `None` if its
/// code is empty. The code is kept as the table writes it, even unknown to `properties.txt`.
pub(crate) fn property(
    table: &TxtTable,
    row: usize,
    columns: PropertyColumns,
    suffix: &str,
    skills: &SkillsAndClasses,
) -> Option<Property> {
    let [code, parameter, min, max] = columns.map(|column| format!("{column}{suffix}"));
    let code = table.get(row, &code);
    (!code.is_empty()).then(|| Property {
        code: code.to_owned(),
        param: param(table.get(row, &parameter), skills),
        value: table.get_int(row, &min),
        max: table.get_int(row, &max),
    })
}

/// The properties of the row `row` in the columns `columns` followed by a number, from 1 to
/// `last`, the empty ones left out.
pub(crate) fn numbered_properties(
    table: &TxtTable,
    row: usize,
    columns: PropertyColumns,
    last: usize,
    skills: &SkillsAndClasses,
) -> Vec<Property> {
    (1..=last)
        .filter_map(|n| property(table, row, columns, &n.to_string(), skills))
        .collect()
}

/// The parameter `text` of a property: its number, else the identifier of the skill of `skills`
/// it names (`skill` of `skills.txt`, whatever the case: `oskill` of Trang-Oul's Avatar and of
/// Widowmaker, `skill` of Cerebus), else 0.
fn param(text: &str, skills: &SkillsAndClasses) -> i32 {
    text.parse()
        .ok()
        .or_else(|| skills.skill_named(text).map(|skill| skill.id))
        .unwrap_or(0)
}
