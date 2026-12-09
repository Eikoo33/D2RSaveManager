//! Data of the API (port of the Java `Models`), without logic.

use d2r_core::describe::described_item::DescribedItem;
use serde::Serialize;

use crate::character_scan::CharacterError;

/// A character, as listed.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterInfo {
    /// `<folder>/<name>`, the folder empty for the active characters.
    pub id: String,
    /// Name of the save file, without its extension.
    pub name: String,
    /// Archive folder, empty for the active characters.
    pub folder: String,
    /// The character lies in an archive folder.
    pub archived: bool,
    /// Class identifier, -1 if the file could not be read.
    pub class_id: i32,
    /// Name of the class in the interface language, `?` if unknown.
    pub class_name: String,
    /// Character level.
    pub level: u8,
    /// Hardcore character.
    pub hardcore: bool,
    /// The character has died.
    pub dead: bool,
    /// Ladder character.
    pub ladder: bool,
    /// Lord of Destruction (or later) character.
    pub expansion: bool,
    /// 1 classic, 2 Lord of Destruction, 3 Reign of the Warlock.
    pub game_version: u8,
    /// Name of the game version, empty when unknown.
    pub game_version_label: String,
    /// Save format version.
    pub save_version: u32,
    /// Date of the last modification of the save, in milliseconds since 1970.
    pub last_modified: i64,
    /// Gold carried.
    pub gold: u32,
    /// Gold in the personal stash.
    pub stash_gold: u32,
    /// Number of listed items.
    pub item_count: usize,
    /// Names of the files of the character, filters excluded.
    pub files: Vec<String>,
    /// Why the save, or its items, could not be read.
    pub error: Option<CharacterError>,
    /// The character has a mercenary (hired, alive or dead).
    pub has_mercenary: bool,
}

/// An item and where it lies.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRecord {
    /// `<owner id>#<number of the item in its file>`.
    pub id: String,
    /// Description of the item, in the language of the items.
    pub item: DescribedItem,
    /// `character` or `stash`.
    pub owner_type: String,
    /// Identifier of the owner.
    pub owner_id: String,
    /// Name of the owner.
    pub owner_name: String,
    /// Class of the owner, none for a stash.
    pub owner_class: Option<String>,
    /// Archive folder of the owner, empty for the active ones.
    pub folder: String,
    /// The owner lies in an archive folder.
    pub archived: bool,
    /// Key of the location (`equipped`, `inventory`…).
    pub location: String,
    /// Label of the location, in the interface language.
    pub location_label: String,
    /// Column in the grid (inventory, stash, cube); slot number of an equipped item.
    pub x: i32,
    /// Row in the grid; 0 for an equipped item.
    pub y: i32,
}

/// Detail of a character. `hidden_cells`: cells of the grids taken by items that are never
/// listed (potions), so that the free space stays right.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterDetail {
    /// The character.
    pub character: CharacterInfo,
    /// Its listed items.
    pub items: Vec<ItemRecord>,
    /// Cells taken by its hidden items.
    pub hidden_cells: Vec<OccupiedCells>,
}

/// Rectangle of cells taken in a grid (`location`: inventory, stash, cube).
#[derive(Debug, PartialEq, Serialize)]
pub struct OccupiedCells {
    /// Key of the grid.
    pub location: String,
    /// Column of the top left cell.
    pub x: i32,
    /// Row of the top left cell.
    pub y: i32,
    /// Width, in cells.
    pub width: i32,
    /// Height, in cells.
    pub height: i32,
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language;
    use d2r_save::error::ReadError;
    use d2r_save::item::Item;

    use super::{CharacterDetail, CharacterInfo, ItemRecord, OccupiedCells};
    use crate::character_scan::CharacterError;
    use crate::save_store::SaveStoreError;

    fn info(error: Option<CharacterError>) -> CharacterInfo {
        CharacterInfo {
            id: "Mules/Azula".to_owned(),
            name: "Azula".to_owned(),
            folder: "Mules".to_owned(),
            archived: true,
            class_id: 7,
            class_name: "Warlock".to_owned(),
            level: 95,
            hardcore: true,
            dead: false,
            ladder: true,
            expansion: true,
            game_version: 3,
            game_version_label: "Reign of the Warlock".to_owned(),
            save_version: 105,
            last_modified: 1_767_225_600_000,
            gold: 12,
            stash_gold: 34,
            item_count: 1,
            files: vec!["Azula.d2s".to_owned()],
            error,
            has_mercenary: true,
        }
    }

    fn rune() -> ItemRecord {
        ItemRecord {
            id: "Mules/Azula#0".to_owned(),
            item: ItemDescriber::game().describe_item(
                &Item {
                    code: "r08".to_owned(),
                    ..Item::new(0)
                },
                95,
                Language::En,
            ),
            owner_type: "character".to_owned(),
            owner_id: "Mules/Azula".to_owned(),
            owner_name: "Azula".to_owned(),
            owner_class: Some("Warlock".to_owned()),
            folder: "Mules".to_owned(),
            archived: true,
            location: "inventory".to_owned(),
            location_label: "Inventory".to_owned(),
            x: 2,
            y: 3,
        }
    }

    const INFO: &str = r#"{"id":"Mules/Azula","name":"Azula","folder":"Mules","archived":true,"classId":7,"className":"Warlock","level":95,"hardcore":true,"dead":false,"ladder":true,"expansion":true,"gameVersion":3,"gameVersionLabel":"Reign of the Warlock","saveVersion":105,"lastModified":1767225600000,"gold":12,"stashGold":34,"itemCount":1,"files":["Azula.d2s"],"error":null,"hasMercenary":true}"#;

    #[test]
    fn character_information_is_written_with_the_names_of_the_api() {
        assert_eq!(
            serde_json::to_string(&info(None)).expect("serializable"),
            INFO
        );
    }

    #[test]
    fn the_error_of_a_character_is_written_as_its_variant_without_text() {
        let json =
            |error| serde_json::to_value(info(Some(error))).expect("serializable")["error"].clone();
        assert_eq!(
            json(CharacterError::Store(SaveStoreError::Unreadable {
                file: PathBuf::from("Azula.d2s"),
                reason: "denied".to_owned(),
            })),
            "store"
        );
        assert_eq!(
            json(CharacterError::Format(ReadError::InvalidHuffmanCode)),
            "format"
        );
    }

    #[test]
    fn an_item_record_is_written_with_the_names_of_the_api() {
        let record = rune();
        let item = serde_json::to_string(&record.item).expect("serializable");
        assert_eq!(
            serde_json::to_string(&record).expect("serializable"),
            format!(
                r#"{{"id":"Mules/Azula#0","item":{item},"ownerType":"character","ownerId":"Mules/Azula","ownerName":"Azula","ownerClass":"Warlock","folder":"Mules","archived":true,"location":"inventory","locationLabel":"Inventory","x":2,"y":3}}"#
            )
        );
    }

    #[test]
    fn a_character_detail_is_written_with_the_names_of_the_api() {
        let record = rune();
        let item = serde_json::to_string(&record).expect("serializable");
        let detail = CharacterDetail {
            character: info(None),
            items: vec![record],
            hidden_cells: Vec::new(),
        };
        assert_eq!(
            serde_json::to_string(&detail).expect("serializable"),
            format!(r#"{{"character":{INFO},"items":[{item}],"hiddenCells":[]}}"#)
        );
    }

    #[test]
    fn occupied_cells_are_written_with_the_names_of_the_api() {
        let cells = OccupiedCells {
            location: "stash".to_owned(),
            x: 9,
            y: 8,
            width: 1,
            height: 2,
        };
        assert_eq!(
            serde_json::to_string(&cells).expect("serializable"),
            r#"{"location":"stash","x":9,"y":8,"width":1,"height":2}"#
        );
    }
}
