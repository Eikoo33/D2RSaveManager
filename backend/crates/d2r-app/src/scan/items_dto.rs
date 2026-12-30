//! Items found by the search: where each one lies, the rows of results and the facets.

use d2r_core::describe::described_item::DescribedItem;
use d2r_core::scan_labels::Location;
use serde::{Deserialize, Serialize, Serializer};

/// Kind of the owner of an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OwnerKind {
    /// A character (`.d2s` file).
    Character,
    /// A shared stash (`.d2i` file).
    Stash,
}

/// An item and where it lies.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRecord {
    /// Its key (`ItemKey`): its game identifier in 8 hexadecimal digits, `<owner id>#<game
    /// identifier>` when several items of the scan hold that identifier, `<owner id>#<number
    /// of the item in its file>` for a compact item.
    pub id: String,
    /// Description of the item, in the language of the items.
    pub item: DescribedItem,
    /// `character` or `stash`.
    pub owner_type: OwnerKind,
    /// Identifier of the owner.
    pub owner_id: String,
    /// Name of the owner.
    pub owner_name: String,
    /// Class of the owner, none for a stash.
    pub owner_class: Option<String>,
    /// Identifier of the class of the owner, as `CharacterInfo::class_id`; none for a stash.
    pub owner_class_id: Option<i32>,
    /// Archive folder of the owner, empty for the active ones.
    pub folder: String,
    /// The owner lies in an archive folder.
    pub archived: bool,
    /// Where the item lies, written as its key (`equipped`, `inventory`…).
    pub location: Location,
    /// Label of the location, in the interface language.
    pub location_label: String,
    /// Column in the grid (inventory, stash, cube); slot number of an equipped item.
    pub x: u16,
    /// Row in the grid; 0 for an equipped item.
    pub y: u16,
    /// Hash of the bytes of the item, without its position.
    pub content_hash: ContentHash,
    /// A compact item: without a game identifier (runes, gems, potions…).
    pub compact: bool,
    /// Its game identifier is held by several items of the scan.
    pub duplicate_id: bool,
}

/// Content hash of an item: `d2r_core::move_buffer::content_hash` of its bytes, socketed items
/// included, its mode and position left out. Written as 16 lower-case hexadecimal digits, a
/// JSON number losing the precision of a `u64` in JavaScript.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentHash(pub u64);

impl Serialize for ContentHash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&format!("{:016x}", self.0))
    }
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
    pub page: u32,
    /// Entries per page.
    pub size: u32,
    /// Entries of the page.
    pub entries: Vec<ItemGroup>,
    /// Categories of the items found, whatever the categories asked.
    pub categories: Vec<Facet>,
    /// Qualities of the items found, whatever the qualities asked.
    pub qualities: Vec<Facet>,
    /// Owners of the items found.
    pub owners: Vec<Facet>,
    /// Base types of the categories asked, whatever the codes asked; empty without a category.
    pub codes: Vec<Facet>,
}

/// A row of results: an item, or all the copies of a same unique, set item or runeword.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemGroup {
    /// `unique:<id>`, `set:<id>`, `runeword:<normalized name>:<category key of the base>` or
    /// `item:<item id>`.
    pub key: String,
    /// Key of its entry in the catalogue of the collection (`CatalogueEntry::key`), the same in
    /// every language of the items; none for an item the catalogue does not hold.
    pub catalogue_key: Option<&'static str>,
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

#[cfg(test)]
pub(crate) mod tests {
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_save::item::Item;
    use d2r_test_tag::tag;

    use super::{ContentHash, Facet, ItemGroup, ItemPage, ItemRecord, OwnerKind};

    #[tag(unit)]
    #[test]
    fn an_owner_kind_is_written_with_the_names_of_the_api() {
        assert_eq!(
            serde_json::to_string(&[OwnerKind::Character, OwnerKind::Stash]).expect("serializable"),
            r#"["character","stash"]"#
        );
    }

    pub(crate) fn rune() -> ItemRecord {
        ItemRecord {
            id: "Mules/Azula#0".to_owned(),
            item: ItemDescriber::game(GameKind::Warlock).describe_item(
                &Item {
                    code: "r08".to_owned(),
                    ..Item::new(0)
                },
                95,
                Language::En,
            ),
            owner_type: OwnerKind::Character,
            owner_id: "Mules/Azula".to_owned(),
            owner_name: "Azula".to_owned(),
            owner_class: Some("Warlock".to_owned()),
            owner_class_id: Some(7),
            folder: "Mules".to_owned(),
            archived: true,
            location: Location::Inventory,
            location_label: "Inventory".to_owned(),
            x: 2,
            y: 3,
            content_hash: ContentHash(0x0123_4567_89ab_cdef),
            compact: true,
            duplicate_id: false,
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_record_is_written_with_the_names_of_the_api() {
        let record = rune();
        let item = serde_json::to_string(&record.item).expect("serializable");
        assert_eq!(
            serde_json::to_string(&record).expect("serializable"),
            format!(
                r#"{{"id":"Mules/Azula#0","item":{item},"ownerType":"character","ownerId":"Mules/Azula","ownerName":"Azula","ownerClass":"Warlock","ownerClassId":7,"folder":"Mules","archived":true,"location":"inventory","locationLabel":"Inventory","x":2,"y":3,"contentHash":"0123456789abcdef","compact":true,"duplicateId":false}}"#
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_content_hash_is_written_as_sixteen_lower_case_hexadecimal_digits() {
        assert_eq!(
            serde_json::to_string(&[ContentHash(0xab), ContentHash(u64::MAX)])
                .expect("serializable"),
            r#"["00000000000000ab","ffffffffffffffff"]"#
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn an_item_group_is_written_with_the_names_of_the_api() {
        let record = rune();
        let item = serde_json::to_string(&record).expect("serializable");
        let group = ItemGroup {
            key: "item:Mules/Azula#0".to_owned(),
            catalogue_key: Some("rune:r08"),
            items: vec![record],
        };
        assert_eq!(
            serde_json::to_string(&group).expect("serializable"),
            format!(r#"{{"key":"item:Mules/Azula#0","catalogueKey":"rune:r08","items":[{item}]}}"#)
        );
    }

    fn facet(key: &str, count: usize) -> Facet {
        Facet {
            key: key.to_owned(),
            label: key.to_uppercase(),
            count,
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_page_is_written_with_the_names_of_the_api() {
        let page = ItemPage {
            total: 3,
            entry_total: 1,
            page: 0,
            size: 100,
            entries: vec![ItemGroup {
                key: "unique:401".to_owned(),
                catalogue_key: None,
                items: Vec::new(),
            }],
            categories: vec![facet("helm", 3)],
            qualities: vec![facet("unique", 3)],
            owners: vec![facet("/Eikar", 1)],
            codes: vec![facet("uap", 2)],
        };
        assert_eq!(
            serde_json::to_string(&page).expect("serializable"),
            r#"{"total":3,"entryTotal":1,"page":0,"size":100,"entries":[{"key":"unique:401","catalogueKey":null,"items":[]}],"categories":[{"key":"helm","label":"HELM","count":3}],"qualities":[{"key":"unique","label":"UNIQUE","count":3}],"owners":[{"key":"/Eikar","label":"/EIKAR","count":1}],"codes":[{"key":"uap","label":"UAP","count":2}]}"#
        );
    }
}
