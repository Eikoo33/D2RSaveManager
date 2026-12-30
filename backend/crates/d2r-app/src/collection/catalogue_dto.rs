//! The entries of the catalogue a search by name finds, whether the saves hold them or not.

use d2r_core::collection_catalogue::EntryKind;
use serde::Serialize;

use crate::collection::collection_dto::{EntryPicture, EntryState};

/// An entry of the catalogue whose name matches a search.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueMatch {
    /// Key of the entry: `unique:<id>`, `set:<id>`, `rune:<code>`, `runeword:<name>`.
    pub key: String,
    /// Unique, set item, rune or runeword.
    pub kind: CatalogueKind,
    /// Name, in the language of the items.
    pub name: String,
    /// Name of the base, in the language of the items; none for a runeword.
    pub base_name: Option<String>,
    /// What shows its picture, as on the wall.
    #[serde(flatten)]
    pub picture: EntryPicture,
    /// Its state in the global collection of the mode shown, as on the wall; none unless that
    /// collection is started.
    pub state: Option<EntryState>,
    /// Number of copies the last scan lists, those in a socket included.
    pub copy_count: u64,
    /// Number of these copies in a socket of another item.
    pub socketed_count: u64,
}

/// Kind of an entry of the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CatalogueKind {
    /// A unique item.
    Unique,
    /// A set item.
    SetItem,
    /// A rune.
    Rune,
    /// A runeword.
    Runeword,
}

impl CatalogueKind {
    /// The kind of an entry of category `kind`.
    pub(crate) fn of(kind: &EntryKind) -> CatalogueKind {
        match kind {
            EntryKind::Unique { .. } => CatalogueKind::Unique,
            EntryKind::SetItem { .. } => CatalogueKind::SetItem,
            EntryKind::Rune => CatalogueKind::Rune,
            EntryKind::Runeword { .. } => CatalogueKind::Runeword,
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::Category;
    use d2r_test_tag::tag;

    use super::{CatalogueKind, CatalogueMatch};
    use crate::collection::collection_dto::{EntryPicture, EntryState};

    #[tag(unit)]
    #[test]
    fn a_match_is_written_with_the_names_of_the_api() {
        let found = CatalogueMatch {
            key: "set:0".to_owned(),
            kind: CatalogueKind::SetItem,
            name: "Civerb's Ward".to_owned(),
            base_name: Some("Large Shield".to_owned()),
            picture: EntryPicture {
                code: Some("lrg".to_owned()),
                category: Some(Category::Shield),
                unique_id: None,
                set_item_id: Some(0),
                runes: Vec::new(),
            },
            state: Some(EntryState::Owned),
            copy_count: 2,
            socketed_count: 1,
        };
        assert_eq!(
            serde_json::to_string(&found).expect("serializable"),
            r#"{"key":"set:0","kind":"setItem","name":"Civerb's Ward","baseName":"Large Shield","code":"lrg","category":"shld","uniqueId":null,"setItemId":0,"runes":[],"state":"owned","copyCount":2,"socketedCount":1}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_kind_is_written_with_the_names_of_the_api() {
        assert_eq!(
            serde_json::to_string(&[
                CatalogueKind::Unique,
                CatalogueKind::SetItem,
                CatalogueKind::Rune,
                CatalogueKind::Runeword
            ])
            .expect("serializable"),
            r#"["unique","setItem","rune","runeword"]"#
        );
    }
}
