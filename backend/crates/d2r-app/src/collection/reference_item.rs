//! The description of a unique or set item from the game tables alone, whether the saves hold it
//! or not: the item is named by the key of its entry in the catalogue.

use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::describe::reference::ReferenceItem;
use d2r_core::describe::reference_base::ReferenceBaseError;

use crate::scan::snapshot::Snapshot;

/// The unique or set item of key `key` (`unique:<id>`, `set:<id>`) as the tables of the kind of
/// game of `snapshot` describe it, in its language of the items.
///
/// # Errors
///
/// [`ReferenceBaseError`] if these tables know no such item, or not its base.
pub fn reference_item(snapshot: &Snapshot, key: &str) -> Result<ReferenceItem, ReferenceBaseError> {
    ItemDescriber::game(snapshot.game_mode.game_kind)
        .describe_reference(key, snapshot.languages.items)
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::describe::reference_base::ReferenceBaseError;
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use super::reference_item;
    use crate::collection::collection_service::tests::snapshot;
    use crate::scan::Languages;

    #[tag(unit)]
    #[test]
    fn an_item_that_no_save_holds_is_described_in_the_language_of_the_items() {
        let mut snapshot = snapshot(GameMode::default(), Vec::new(), Vec::new());
        snapshot.languages = Languages { ui: En, items: Fr };
        // Gheed's Fortune
        let item = reference_item(&snapshot, "unique:359").expect("an item of the tables");
        assert_eq!(item.base.name, "Fortune de Gheed");
        let expected = ItemDescriber::game(GameKind::Warlock).describe_reference("unique:359", Fr);
        assert_eq!(Ok(item), expected);
    }

    #[tag(unit)]
    #[test]
    fn the_item_is_read_in_the_tables_of_the_mode_shown() {
        // Dreadfang only exists in Reign of the Warlock: its row of the Expansion has no base
        let read = |kind| {
            let snapshot = snapshot(GameMode::new(kind, false), Vec::new(), Vec::new());
            reference_item(&snapshot, "unique:412").map(|item| item.base.name)
        };
        assert_eq!(read(GameKind::Warlock), Ok("Dreadfang".to_owned()));
        assert_eq!(
            read(GameKind::Expansion),
            Err(ReferenceBaseError::UnknownBase {
                key: "unique:412".to_owned(),
                code: String::new(),
            })
        );
    }
}
