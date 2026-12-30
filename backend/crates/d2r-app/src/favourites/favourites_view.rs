//! The favourite lists as the API answers them (`FavouritesView`): each list with its entries,
//! each entry being the item kept by the list and the copies of the last scan that hold its
//! game identifier; and what "put in the buffer" did with the entries chosen
//! (`FavouritesBufferResult`).

use serde::Serialize;

use crate::favourites::favourite_list::StoredFavourite;
use crate::item_move::buffer_view::BufferView;
use crate::scan::items_dto::ItemRecord;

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
    /// Its entries, in the order of the list.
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

/// What "put in the buffer" did with the entries chosen of a list: every list and the buffer
/// once the items were added, and the names of these entries by outcome.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FavouritesBufferResult {
    /// Every list, unchanged by the command.
    pub favourites: FavouritesView,
    /// The buffer once the items were added.
    pub buffer: BufferView,
    /// The names of the entries by outcome (their fields written at the level of the result).
    #[serde(flatten)]
    pub names: BufferedFavourites,
}

/// The names of the entries of a list chosen to go to the buffer, by outcome, each in the order
/// of the list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BufferedFavourites {
    /// The entries whose item was added to the buffer.
    pub added: Vec<String>,
    /// The entries whose item the buffer already held.
    pub already_in_buffer: Vec<String>,
    /// The entries whose item is in none of the saves scanned, or that the buffer refused.
    pub not_found: Vec<String>,
    /// The entries whose game identifier is held by several items: only the first one was
    /// taken.
    pub first_copy_only: Vec<String>,
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;
    use serde_json::json;

    use super::{
        BufferedFavourites, FavouriteItem, FavouriteListView, FavouritesBufferResult,
        FavouritesView,
    };
    use crate::favourites::favourite_list::{LastSeen, StoredFavourite};
    use crate::item_move::buffer_view::BufferView;
    use crate::scan::items_dto::OwnerKind;

    #[tag(unit)]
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
                        last_seen: Some(LastSeen {
                            owner_type: OwnerKind::Stash,
                            owner_id: "/SharedStashSoftCoreV2.d2i".to_owned(),
                            owner_name: "Shared stash SC".to_owned(),
                            folder: String::new(),
                            archived: false,
                            location: "stash-tab-2".to_owned(),
                            x: 4,
                            y: 7,
                        }),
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
                        "lastSeen": {
                            "ownerType": "stash",
                            "ownerId": "/SharedStashSoftCoreV2.d2i",
                            "ownerName": "Shared stash SC",
                            "folder": "",
                            "archived": false,
                            "location": "stash-tab-2",
                            "x": 4,
                            "y": 7,
                        },
                        "copies": [],
                    }],
                }],
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_entries_put_in_the_buffer_are_written_with_their_names_by_outcome() {
        let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        let result = FavouritesBufferResult {
            favourites: FavouritesView { lists: Vec::new() },
            buffer: BufferView {
                entries: Vec::new(),
                removed: Vec::new(),
                unverified: Vec::new(),
            },
            names: BufferedFavourites {
                added: names(&["Shako"]),
                already_in_buffer: names(&["Ber Rune"]),
                not_found: names(&["Sold axe"]),
                first_copy_only: names(&["Shako"]),
            },
        };
        assert_eq!(
            serde_json::to_value(&result).expect("written"),
            json!({
                "favourites": { "lists": [] },
                "buffer": { "entries": [], "removed": [], "unverified": [] },
                "added": ["Shako"],
                "alreadyInBuffer": ["Ber Rune"],
                "notFound": ["Sold axe"],
                "firstCopyOnly": ["Shako"],
            })
        );
    }
}
