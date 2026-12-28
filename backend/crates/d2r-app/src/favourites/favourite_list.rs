//! A favourite list and the entries it holds. An entry keeps the game identifier of its item, a
//! snapshot of the item and where it was last seen, refreshed after each scan from its first
//! copy, so that an item no longer in the saves is still shown by its name, its image and its
//! last known location. Lists are written as camelCase JSON by the store.

use serde::{Deserialize, Serialize};

use crate::scan::items_dto::OwnerKind;

/// A named list of favourite items.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FavouriteList {
    /// Name of the list, as typed (trimmed).
    pub name: String,
    /// Its entries, in the order of the list.
    pub entries: Vec<StoredFavourite>,
}

impl FavouriteList {
    /// An empty list named `name`.
    pub fn new(name: String) -> Self {
        Self {
            name,
            entries: Vec::new(),
        }
    }
}

/// An item of a list: its game identifier, a snapshot of the item in the item language of the
/// last scan that found it (or of its addition), and where that scan found it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredFavourite {
    /// Game identifier of the item, as 8 lower-case hexadecimal digits.
    pub id: String,
    /// Name of the item.
    pub name: String,
    /// Name of its base.
    pub base_name: String,
    /// Key of its quality.
    pub quality: String,
    /// Code of its base.
    pub code: String,
    /// Key of the category of its base (`char`, `weap`…).
    pub category: String,
    /// Picture variant (charms, rings, amulets, jewels).
    pub graphic: Option<u8>,
    /// Identifier of a unique in `uniqueitems.txt`.
    pub unique_id: Option<i32>,
    /// Identifier of a set item in `setitems.txt`.
    pub set_item_id: Option<i32>,
    /// Width in the inventory.
    pub inv_width: u32,
    /// Height in the inventory.
    pub inv_height: u32,
    /// Where its first copy lay the last time a scan found it; none for an entry never found
    /// since it holds this field (written before it existed).
    pub last_seen: Option<LastSeen>,
}

/// Where an item lay the last time a scan found it: the fields of `ItemRecord` that do not
/// depend on the interface language, but the name of the owner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastSeen {
    /// `character` or `stash`.
    pub owner_type: OwnerKind,
    /// Identifier of the owner (`<folder>/<name>` of a character, `<folder>/<file>` of a
    /// shared stash).
    pub owner_id: String,
    /// Name of the owner: the name of a character, the label of a shared stash in the
    /// interface language of that scan.
    pub owner_name: String,
    /// Archive folder of the owner, empty for the active ones.
    pub folder: String,
    /// The owner lay in an archive folder.
    pub archived: bool,
    /// Key of the location (`equipped`, `inventory`, `stash-tab-2`…).
    pub location: String,
    /// Column in the grid; slot number of an equipped item.
    pub x: u16,
    /// Row in the grid; 0 for an equipped item.
    pub y: u16,
}

/// Whether two list names are the same regardless of case.
pub fn same_name(name: &str, other: &str) -> bool {
    name.to_lowercase() == other.to_lowercase()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;
    use serde_json::json;

    use super::{FavouriteList, LastSeen, StoredFavourite, same_name};
    use crate::scan::items_dto::OwnerKind;

    #[tag(unit)]
    #[test]
    fn a_list_is_written_as_camel_case_json_and_read_back() {
        let list = FavouriteList {
            name: "Tal Rasha".to_owned(),
            entries: vec![StoredFavourite {
                id: "0a1b2c3d".to_owned(),
                name: "Tal Rasha's Guardianship".to_owned(),
                base_name: "Lacquered Plate".to_owned(),
                quality: "set".to_owned(),
                code: "uth".to_owned(),
                category: "tors".to_owned(),
                graphic: None,
                unique_id: None,
                set_item_id: Some(81),
                inv_width: 2,
                inv_height: 3,
                last_seen: Some(LastSeen {
                    owner_type: OwnerKind::Character,
                    owner_id: "Season 1/Lydia".to_owned(),
                    owner_name: "Lydia".to_owned(),
                    folder: "Season 1".to_owned(),
                    archived: true,
                    location: "equipped".to_owned(),
                    x: 3,
                    y: 0,
                }),
            }],
        };
        let written = json!({
            "name": "Tal Rasha",
            "entries": [{
                "id": "0a1b2c3d",
                "name": "Tal Rasha's Guardianship",
                "baseName": "Lacquered Plate",
                "quality": "set",
                "code": "uth",
                "category": "tors",
                "graphic": null,
                "uniqueId": null,
                "setItemId": 81,
                "invWidth": 2,
                "invHeight": 3,
                "lastSeen": {
                    "ownerType": "character",
                    "ownerId": "Season 1/Lydia",
                    "ownerName": "Lydia",
                    "folder": "Season 1",
                    "archived": true,
                    "location": "equipped",
                    "x": 3,
                    "y": 0,
                },
            }],
        });
        assert_eq!(serde_json::to_value(&list).expect("written"), written);
        assert_eq!(
            serde_json::from_value::<FavouriteList>(written).expect("read"),
            list
        );
    }

    #[tag(unit)]
    #[test]
    fn an_entry_written_before_its_last_location_is_read_without_it() {
        let written = json!({
            "name": "Runes",
            "entries": [{
                "id": "0a1b2c3d",
                "name": "Ber Rune",
                "baseName": "Ber Rune",
                "quality": "normal",
                "code": "r30",
                "category": "rune",
                "graphic": null,
                "uniqueId": null,
                "setItemId": null,
                "invWidth": 1,
                "invHeight": 1,
            }],
        });
        let list = serde_json::from_value::<FavouriteList>(written).expect("read");
        assert_eq!(list.entries[0].last_seen, None);
        assert_eq!(
            serde_json::to_value(&list).expect("written")["entries"][0]["lastSeen"],
            json!(null)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_new_list_is_empty() {
        assert_eq!(
            FavouriteList::new("Runes".to_owned()),
            FavouriteList {
                name: "Runes".to_owned(),
                entries: Vec::new(),
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn names_are_compared_regardless_of_case() {
        assert!(same_name("Tal Rasha", "tal RASHA"));
        assert!(same_name("Été", "été"));
        assert!(!same_name("Tal Rasha", "Tal Rasha 2"));
    }
}
