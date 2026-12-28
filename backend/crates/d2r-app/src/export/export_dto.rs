//! The JSON export of the inventory.

use serde::Serialize;

use crate::scan::items_dto::ItemRecord;

/// A sheet of the JSON export: the items of one kind.
#[derive(Debug, PartialEq, Serialize)]
pub struct ExportSheet<'a> {
    /// Key of the sheet (`uniques`, `sets`…).
    pub sheet: &'static str,
    /// Label of the sheet, in the interface language.
    pub label: &'static str,
    /// The items of the sheet, as the item search returns them.
    pub items: Vec<&'a ItemRecord>,
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::ExportSheet;
    use crate::scan::items_dto::tests::rune;

    #[tag(unit)]
    #[test]
    fn a_sheet_of_the_export_is_written_with_the_names_of_the_api() {
        let record = rune();
        let item = serde_json::to_string(&record).expect("serializable");
        let sheet = ExportSheet {
            sheet: "materials",
            label: "Runes, gems and materials",
            items: vec![&record],
        };
        assert_eq!(
            serde_json::to_string(&sheet).expect("serializable"),
            format!(
                r#"{{"sheet":"materials","label":"Runes, gems and materials","items":[{item}]}}"#
            )
        );
    }
}
