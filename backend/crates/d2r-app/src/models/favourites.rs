//! The favourite lists as the API answers them (`FavouritesView`): each list with its entries,
//! each entry being the item kept by the list and the copies of the last scan that hold its
//! game identifier.

use serde::Serialize;

use crate::favourites::favourite_list::StoredFavourite;
use crate::models::items::ItemRecord;

/// The favourite lists, as the API answers them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FavouritesView {
    /// The lists, sorted by name regardless of case.
    pub lists: Vec<FavouriteListView>,
}

/// A favourite list, as the API answers it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FavouriteListView {
    /// Name of the list.
    pub name: String,
    /// Its entries, in the order they were added.
    pub entries: Vec<FavouriteItem>,
}

/// An entry of a list: the item as the list keeps it, and its copies in the saves.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FavouriteItem {
    /// The item as the list keeps it (its fields written at the level of the entry).
    #[serde(flatten)]
    pub entry: StoredFavourite,
    /// The listed items of the last scan that hold its game identifier, in the order of the
    /// scan: none when it is not found, several when its identifier is duplicated.
    pub copies: Vec<ItemRecord>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{FavouriteItem, FavouriteListView, FavouritesView};
    use crate::favourites::favourite_list::StoredFavourite;

    #[test]
    fn an_entry_is_written_with_the_fields_of_the_kept_item_and_its_copies() {
        let view = FavouritesView {
            lists: vec![FavouriteListView {
                name: "Runes".to_owned(),
                entries: vec![FavouriteItem {
                    entry: StoredFavourite {
                        id: "0a1b2c3d".to_owned(),
                        name: "Venom Grip".to_owned(),
                        base_name: "Demonhide Gloves".to_owned(),
                        quality: "unique".to_owned(),
                        code: "xlg".to_owned(),
                        category: "glov".to_owned(),
                        graphic: None,
                        unique_id: Some(258),
                        set_item_id: None,
                        inv_width: 2,
                        inv_height: 2,
                    },
                    copies: Vec::new(),
                }],
            }],
        };
        assert_eq!(
            serde_json::to_value(&view).expect("written"),
            json!({
                "lists": [{
                    "name": "Runes",
                    "entries": [{
                        "id": "0a1b2c3d",
                        "name": "Venom Grip",
                        "baseName": "Demonhide Gloves",
                        "quality": "unique",
                        "code": "xlg",
                        "category": "glov",
                        "graphic": null,
                        "uniqueId": 258,
                        "setItemId": null,
                        "invWidth": 2,
                        "invHeight": 2,
                        "copies": [],
                    }],
                }],
            })
        );
    }
}
