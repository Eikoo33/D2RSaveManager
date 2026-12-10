//! Data of the API (port of the Java `Models`), without logic.

use d2r_core::codec_tables::Category;
use d2r_core::describe::described_item::DescribedItem;
use serde::Serialize;

use crate::scan::SaveError;
use crate::time::timestamp::Timestamp;

/// A character, as listed.
#[derive(Clone, Debug, PartialEq, Serialize)]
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
    /// Date of the last modification of the save.
    pub last_modified: Timestamp,
    /// Gold carried.
    pub gold: u32,
    /// Gold in the personal stash.
    pub stash_gold: u32,
    /// Number of listed items.
    pub item_count: usize,
    /// Names of the files of the character, filters excluded.
    pub files: Vec<String>,
    /// Why the save, or its items, could not be read.
    pub error: Option<SaveError>,
    /// The character has a mercenary (hired, alive or dead).
    pub has_mercenary: bool,
}

/// A shared stash, as listed.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StashInfo {
    /// `<folder>/<file name>`, the folder empty for the active stashes.
    pub id: String,
    /// Name of the stash in the interface language (mode and format).
    pub name: String,
    /// Archive folder, empty for the active stashes.
    pub folder: String,
    /// The stash lies in an archive folder.
    pub archived: bool,
    /// Name of the file.
    pub file: String,
    /// Date of the last modification of the file.
    pub last_modified: Timestamp,
    /// Tabs shown: the normal ones, plus Runes / Gems / Materials with a materials tab.
    pub tab_count: u32,
    /// Number of listed items.
    pub item_count: usize,
    /// Why the file, or the items of one of its tabs, could not be read.
    pub error: Option<SaveError>,
    /// Normal tabs, empty ones included.
    pub normal_tabs: u32,
    /// Modern stash with a materials tab (Runes / Gems / Materials shown even empty).
    pub materials_tab: bool,
    /// Gold of all the tabs.
    pub gold: u64,
    /// Runes: a stack of the materials tab counts its quantity, an item of a normal tab one.
    pub runes: i64,
    /// Gems, counted like the runes.
    pub gems: i64,
    /// Materials of the materials tab, by quantity.
    pub materials: i64,
    /// Unique items, all tabs.
    pub uniques: i64,
    /// Set items, all tabs.
    pub sets: i64,
    /// Runewords, all tabs.
    pub runewords: i64,
}

/// An item and where it lies.
#[derive(Clone, Debug, PartialEq, Serialize)]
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
#[derive(Clone, Debug, PartialEq, Serialize)]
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

/// A page of an item search, with the facets of the items found.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemPage {
    /// Number of items found.
    pub total: usize,
    /// Number of entries (groups of copies) found.
    pub entry_total: usize,
    /// Number of the page, from 0.
    pub page: i32,
    /// Entries per page.
    pub size: i32,
    /// Entries of the page.
    pub entries: Vec<ItemGroup>,
    /// Categories of the items found, whatever the category asked.
    pub categories: Vec<Facet>,
    /// Qualities of the items found, whatever the quality asked.
    pub qualities: Vec<Facet>,
    /// Owners of the items found.
    pub owners: Vec<Facet>,
    /// Base types of the category asked, whatever the codes asked; empty without a category.
    pub codes: Vec<Facet>,
}

/// A row of results: an item, or all the copies of a same unique, set item or runeword.
#[derive(Debug, PartialEq, Serialize)]
pub struct ItemGroup {
    /// `unique:<id>`, `set:<id>`, `runeword:<normalized name>` or `item:<item id>`.
    pub key: String,
    /// The copies.
    pub items: Vec<ItemRecord>,
}

/// A value of a facet, with its number of items.
#[derive(Debug, PartialEq, Serialize)]
pub struct Facet {
    /// Value to filter with.
    pub key: String,
    /// Label of the value.
    pub label: String,
    /// Number of items.
    pub count: usize,
}

/// A set, its items and, for each one, the copies owned.
#[derive(Debug, PartialEq, Serialize)]
pub struct SetInfo {
    /// Key of the set (`set` of the set items table).
    pub key: String,
    /// Name of the set, in the language of the items.
    pub name: String,
    /// Its items, in the order of the table.
    pub members: Vec<SetMember>,
}

/// An item of a set and its copies owned.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetMember {
    /// Identifier of the set item.
    pub id: i32,
    /// Its name, in the language of the items.
    pub name: String,
    /// Name of its base.
    pub base_name: String,
    /// Code of its base.
    pub code: String,
    /// Category of its base.
    pub category: Category,
    /// Label of the category.
    pub category_label: &'static str,
    /// Copies owned: active owners first, then by owner name.
    pub owners: Vec<SetOwner>,
}

/// A unique item and all its copies owned.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UniqueInfo {
    /// Identifier of the unique item.
    pub id: i32,
    /// Its name, that of its first copy.
    pub name: String,
    /// Name of the base of its first copy.
    pub base_name: String,
    /// Copies owned: active owners first, then by normalized owner name.
    pub owners: Vec<SetOwner>,
}

/// A copy of a set item or of a unique: its owner (character or stash) and where it lies.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetOwner {
    /// Identifier of the item.
    pub item_id: String,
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
    /// Key of the location.
    pub location: String,
    /// Label of the location, in the interface language.
    pub location_label: String,
}

/// A save folder: the root (active characters) or an archive folder.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderInfo {
    /// Name of the archive folder, empty for the root.
    pub name: String,
    /// Label: the name of the folder, or « active characters » in the interface language.
    pub label: String,
    /// The folder is the root.
    pub active: bool,
    /// Number of characters (`.d2s` files) of the folder.
    pub character_count: usize,
}

/// A character moved by the archiving.
#[derive(Debug, PartialEq, Serialize)]
pub struct MoveResult {
    /// Name of the character.
    pub name: String,
    /// Folder it left, empty for the active characters.
    pub from: String,
    /// Folder it went to, as asked (empty for the active characters).
    pub to: String,
    /// Names of its files that moved.
    pub files: Vec<String>,
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language;
    use d2r_save::error::ReadError;
    use d2r_save::item::Item;

    use d2r_core::codec_tables::Category;

    use super::{
        CharacterDetail, CharacterInfo, Facet, FolderInfo, ItemGroup, ItemPage, ItemRecord,
        MoveResult, OccupiedCells, SetInfo, SetMember, SetOwner, StashInfo, UniqueInfo,
    };
    use crate::save_store::SaveStoreError;
    use crate::scan::SaveError;
    use crate::time::timestamp::Timestamp;

    fn info(error: Option<SaveError>) -> CharacterInfo {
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
            last_modified: Timestamp::from_millis(1_767_225_600_000),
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
            json(SaveError::Store(SaveStoreError::Unreadable {
                file: PathBuf::from("Azula.d2s"),
                reason: "denied".to_owned(),
            })),
            "store"
        );
        assert_eq!(
            json(SaveError::Format(ReadError::InvalidHuffmanCode)),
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

    fn stash(error: Option<SaveError>) -> StashInfo {
        StashInfo {
            id: "/ModernSharedStashSoftCoreV2.d2i".to_owned(),
            name: "Shared stash SC".to_owned(),
            folder: String::new(),
            archived: false,
            file: "ModernSharedStashSoftCoreV2.d2i".to_owned(),
            last_modified: Timestamp::from_millis(1_767_225_600_000),
            tab_count: 8,
            item_count: 187,
            error,
            normal_tabs: 5,
            materials_tab: true,
            gold: 9_671_529,
            runes: 1505,
            gems: 2411,
            materials: 587,
            uniques: 40,
            sets: 3,
            runewords: 7,
        }
    }

    #[test]
    fn stash_information_is_written_with_the_names_of_the_api() {
        // golden `api/en/stashes.json`
        assert_eq!(
            serde_json::to_string(&stash(None)).expect("serializable"),
            r#"{"id":"/ModernSharedStashSoftCoreV2.d2i","name":"Shared stash SC","folder":"","archived":false,"file":"ModernSharedStashSoftCoreV2.d2i","lastModified":1767225600000,"tabCount":8,"itemCount":187,"error":null,"normalTabs":5,"materialsTab":true,"gold":9671529,"runes":1505,"gems":2411,"materials":587,"uniques":40,"sets":3,"runewords":7}"#
        );
    }

    #[test]
    fn the_error_of_a_stash_is_written_as_its_variant_without_text() {
        let error = SaveError::Format(ReadError::InvalidHuffmanCode);
        assert_eq!(
            serde_json::to_value(stash(Some(error))).expect("serializable")["error"],
            "format"
        );
    }

    #[test]
    fn a_folder_is_written_with_the_names_of_the_api() {
        // golden `api/en/folders.json`
        let folder = FolderInfo {
            name: "Archive".to_owned(),
            label: "Archive".to_owned(),
            active: false,
            character_count: 1,
        };
        assert_eq!(
            serde_json::to_string(&folder).expect("serializable"),
            r#"{"name":"Archive","label":"Archive","active":false,"characterCount":1}"#
        );
    }

    #[test]
    fn a_moved_character_is_written_with_the_names_of_the_api() {
        let moved = MoveResult {
            name: "Lydia".to_owned(),
            from: "Archive".to_owned(),
            to: String::new(),
            files: vec!["Lydia.d2s".to_owned(), "Lydia.key".to_owned()],
        };
        assert_eq!(
            serde_json::to_string(&moved).expect("serializable"),
            r#"{"name":"Lydia","from":"Archive","to":"","files":["Lydia.d2s","Lydia.key"]}"#
        );
    }

    #[test]
    fn a_facet_is_written_with_the_names_of_the_api() {
        // golden `api/en/items-q-shako.json`
        let facet = Facet {
            key: "helm".to_owned(),
            label: "Helms".to_owned(),
            count: 3,
        };
        assert_eq!(
            serde_json::to_string(&facet).expect("serializable"),
            r#"{"key":"helm","label":"Helms","count":3}"#
        );
    }

    #[test]
    fn an_item_group_is_written_with_the_names_of_the_api() {
        let record = rune();
        let item = serde_json::to_string(&record).expect("serializable");
        let group = ItemGroup {
            key: "item:Mules/Azula#0".to_owned(),
            items: vec![record],
        };
        assert_eq!(
            serde_json::to_string(&group).expect("serializable"),
            format!(r#"{{"key":"item:Mules/Azula#0","items":[{item}]}}"#)
        );
    }

    fn facet(key: &str, count: usize) -> Facet {
        Facet {
            key: key.to_owned(),
            label: key.to_uppercase(),
            count,
        }
    }

    #[test]
    fn an_item_page_is_written_with_the_names_of_the_api() {
        let page = ItemPage {
            total: 3,
            entry_total: 1,
            page: 0,
            size: 100,
            entries: vec![ItemGroup {
                key: "unique:248".to_owned(),
                items: Vec::new(),
            }],
            categories: vec![facet("helm", 3)],
            qualities: vec![facet("unique", 3)],
            owners: vec![facet("/Eikar", 1)],
            codes: vec![facet("uap", 2)],
        };
        assert_eq!(
            serde_json::to_string(&page).expect("serializable"),
            r#"{"total":3,"entryTotal":1,"page":0,"size":100,"entries":[{"key":"unique:248","items":[]}],"categories":[{"key":"helm","label":"HELM","count":3}],"qualities":[{"key":"unique","label":"UNIQUE","count":3}],"owners":[{"key":"/Eikar","label":"/EIKAR","count":1}],"codes":[{"key":"uap","label":"UAP","count":2}]}"#
        );
    }

    fn stash_owner() -> SetOwner {
        SetOwner {
            item_id: "/ModernSharedStashSoftCoreV2.d2i#1".to_owned(),
            owner_type: "stash".to_owned(),
            owner_id: "/ModernSharedStashSoftCoreV2.d2i".to_owned(),
            owner_name: "Shared stash SC".to_owned(),
            owner_class: None,
            folder: String::new(),
            archived: false,
            location: "stash-tab-1".to_owned(),
            location_label: "Tab 1".to_owned(),
        }
    }

    const STASH_OWNER: &str = r#"{"itemId":"/ModernSharedStashSoftCoreV2.d2i#1","ownerType":"stash","ownerId":"/ModernSharedStashSoftCoreV2.d2i","ownerName":"Shared stash SC","ownerClass":null,"folder":"","archived":false,"location":"stash-tab-1","locationLabel":"Tab 1"}"#;

    #[test]
    fn an_owned_copy_is_written_with_the_names_of_the_api() {
        // golden `api/en/unique-275.json`
        assert_eq!(
            serde_json::to_string(&stash_owner()).expect("serializable"),
            STASH_OWNER
        );
        let archived = SetOwner {
            item_id: "Archive/Lydia#23".to_owned(),
            owner_type: "character".to_owned(),
            owner_id: "Archive/Lydia".to_owned(),
            owner_name: "Lydia".to_owned(),
            owner_class: Some("Amazon".to_owned()),
            folder: "Archive".to_owned(),
            archived: true,
            location: "equipped".to_owned(),
            location_label: "Equipped \u{2014} Left ring".to_owned(),
        };
        assert_eq!(
            serde_json::to_string(&archived).expect("serializable"),
            "{\"itemId\":\"Archive/Lydia#23\",\"ownerType\":\"character\",\"ownerId\":\"Archive/Lydia\",\"ownerName\":\"Lydia\",\"ownerClass\":\"Amazon\",\"folder\":\"Archive\",\"archived\":true,\"location\":\"equipped\",\"locationLabel\":\"Equipped \u{2014} Left ring\"}"
        );
    }

    #[test]
    fn a_unique_is_written_with_the_names_of_the_api() {
        // golden `api/en/unique-275.json`
        let unique = UniqueInfo {
            id: 275,
            name: "Raven Frost".to_owned(),
            base_name: "Ring".to_owned(),
            owners: vec![stash_owner()],
        };
        assert_eq!(
            serde_json::to_string(&unique).expect("serializable"),
            format!(
                r#"{{"id":275,"name":"Raven Frost","baseName":"Ring","owners":[{STASH_OWNER}]}}"#
            )
        );
    }

    fn member() -> SetMember {
        SetMember {
            id: 91,
            name: "M'avina's Embrace".to_owned(),
            base_name: "Kraken Shell".to_owned(),
            code: "uld".to_owned(),
            category: Category::BodyArmor,
            category_label: "Body armor",
            owners: vec![stash_owner()],
        }
    }

    const MEMBER: &str = r#"{"id":91,"name":"M'avina's Embrace","baseName":"Kraken Shell","code":"uld","category":"tors","categoryLabel":"Body armor","owners":[STASH_OWNER]}"#;

    #[test]
    fn a_set_member_is_written_with_the_names_of_the_api() {
        // golden `api/en/set-Mavina.json`
        assert_eq!(
            serde_json::to_string(&member()).expect("serializable"),
            MEMBER.replace("STASH_OWNER", STASH_OWNER)
        );
    }

    #[test]
    fn a_set_is_written_with_the_names_of_the_api() {
        // golden `api/en/set-Mavina.json`
        let set = SetInfo {
            key: "M'avina's Battle Hymn".to_owned(),
            name: "M'avina's Battle Hymn".to_owned(),
            members: vec![member()],
        };
        assert_eq!(
            serde_json::to_string(&set).expect("serializable"),
            format!(
                r#"{{"key":"M'avina's Battle Hymn","name":"M'avina's Battle Hymn","members":[{}]}}"#,
                MEMBER.replace("STASH_OWNER", STASH_OWNER)
            )
        );
    }
}
