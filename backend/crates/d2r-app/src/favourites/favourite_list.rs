//! A favourite list and the entries it holds. An entry keeps the game identifier of its item and
//! a snapshot of the item, taken when it was added, so that an item no longer in the saves is
//! still shown by its name and its image. Lists are written as camelCase JSON by the store.

use serde::{Deserialize, Serialize};

/// A named list of favourite items.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FavouriteList {
    /// Name of the list, as typed (trimmed).
    pub name: String,
    /// Its entries, in the order they were added.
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

/// An item of a list: its game identifier and a snapshot of the item when it was added, in the
/// item language of that moment.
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
}

/// Whether two list names are the same regardless of case.
pub fn same_name(name: &str, other: &str) -> bool {
    name.to_lowercase() == other.to_lowercase()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{FavouriteList, StoredFavourite, same_name};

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
            }],
        });
        assert_eq!(serde_json::to_value(&list).expect("written"), written);
        assert_eq!(
            serde_json::from_value::<FavouriteList>(written).expect("read"),
            list
        );
    }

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

    #[test]
    fn names_are_compared_regardless_of_case() {
        assert!(same_name("Tal Rasha", "tal RASHA"));
        assert!(same_name("Été", "été"));
        assert!(!same_name("Tal Rasha", "Tal Rasha 2"));
    }
}
