//! The move buffer as the API answers it (`BufferView`): the items found again, each one
//! where it lies now in the format of `ItemRecord` and described as the scan describes it,
//! the references removed when they were listed, with their reason in the interface
//! language, and the references kept without being checked.

use d2r_core::describe::described_item::DescribedItem;
use d2r_core::move_buffer::SaveFile;
use d2r_core::scan_labels::Location;
use d2r_core::translations::text;
use d2r_game_data::language::Language;
use serde::Serialize;

use crate::item_move::buffer::{BufferEntry, BufferListing, RemovalReason, RemovedReference};
use crate::item_move::reference_key::reference_key;
use crate::scan::items_dto::ContentHash;

/// The buffer, as the API answers it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BufferView {
    /// The items found again, in the order they were added.
    pub entries: Vec<BufferedItem>,
    /// The references removed when the buffer was listed, in the order they were added.
    pub removed: Vec<RemovedItem>,
    /// The references kept without being checked, in the order they were added.
    pub unverified: Vec<UnverifiedItem>,
}

/// An item of the buffer, found again in the saves.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BufferedItem {
    /// Key of its reference, to remove it (`reference_key`).
    pub reference: String,
    /// Name of the item, in the language of the items when it was added.
    pub name: String,
    /// Its key now (`ItemRecord.id`).
    pub item_id: String,
    /// Its game identifier is held by several items of the scan (`ItemRecord.duplicateId`).
    pub duplicate_id: bool,
    /// The item as read at this listing, described as the scan describes it
    /// (`ItemRecord.item`), in the language of the items.
    pub item: DescribedItem,
    /// Identifier of its owner now (`ItemRecord.ownerId`).
    pub owner_id: String,
    /// Archive folder of its owner, empty for the active ones.
    pub folder: String,
    /// Where it lies, written as its key.
    pub location: Location,
    /// Label of the location, in the interface language.
    pub location_label: String,
    /// Column in the grid; slot number of an equipped item.
    pub x: u16,
    /// Row in the grid; 0 for an equipped item.
    pub y: u16,
    /// Width of the item in the inventory, in cells (`item.inv_width`).
    pub inv_width: u32,
    /// Height of the item in the inventory, in cells (`item.inv_height`).
    pub inv_height: u32,
    /// Equipment slots that accept the item (`item.equip_slots`).
    pub equip_slots: Vec<u8>,
    /// Hash of the item, to give to the move.
    pub content_hash: ContentHash,
}

/// A reference removed from the buffer when it was listed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RemovedItem {
    /// Name of the item.
    pub name: String,
    /// Why it was removed.
    pub reason: RemovalKind,
    /// The reason, in the interface language (without the name of the item).
    pub message: String,
}

/// Why a reference was removed, written in lower case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RemovalKind {
    /// The item is in none of the saves searched.
    Missing,
    /// The item was found, but modified.
    Modified,
}

/// A reference kept without being checked: a file searched cannot be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UnverifiedItem {
    /// Key of the reference, to remove it.
    pub reference: String,
    /// Name of the item.
    pub name: String,
    /// The file that cannot be read, `<folder>/<file>`.
    pub file: String,
}

impl BufferView {
    /// The view of `listing`, its labels and messages in `language`.
    pub fn of(listing: &BufferListing, language: Language) -> Self {
        BufferView {
            entries: listing
                .entries
                .iter()
                .map(|entry| BufferedItem::of(entry, language))
                .collect(),
            removed: listing
                .removed
                .iter()
                .map(|removed| RemovedItem::of(removed, language))
                .collect(),
            unverified: listing
                .unverified
                .iter()
                .map(|unverified| UnverifiedItem {
                    reference: reference_key(&unverified.reference),
                    name: unverified.reference.name.clone(),
                    file: file_id(&unverified.file),
                })
                .collect(),
        }
    }
}

impl BufferedItem {
    /// The item of `entry`, its location labelled in `language`.
    fn of(entry: &BufferEntry, language: Language) -> Self {
        let item = &entry.item;
        let owner = &item.id.owner;
        let owner_id = format!("{}/{}", owner.folder, owner.name);
        BufferedItem {
            reference: reference_key(&entry.reference),
            name: entry.reference.name.clone(),
            item_id: item.key.to_string(),
            duplicate_id: item.duplicate_id,
            item: item.item.clone(),
            owner_id,
            folder: owner.folder.clone(),
            location: item.location,
            location_label: item.location.label(language),
            x: item.x,
            y: item.y,
            inv_width: item.item.inv_width,
            inv_height: item.item.inv_height,
            equip_slots: item.item.equip_slots.clone(),
            content_hash: ContentHash(entry.reference.hash),
        }
    }
}

impl RemovedItem {
    /// The reference `removed`, its reason written in `language`.
    fn of(removed: &RemovedReference, language: Language) -> Self {
        let (reason, key) = match removed.reason {
            RemovalReason::Missing => (RemovalKind::Missing, "buffer.removed.missing"),
            RemovalReason::Modified { .. } => (RemovalKind::Modified, "buffer.removed.modified"),
        };
        RemovedItem {
            name: removed.name.clone(),
            reason,
            message: text(language, key).to_owned(),
        }
    }
}

/// The file `file` as the API names it: `<folder>/<file>`.
fn file_id(file: &SaveFile) -> String {
    format!("{}/{}", file.folder, file.name)
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::described_item::DescribedItem;
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_save::character::read_d2s;
    use d2r_test_tag::tag;
    use serde_json::json;

    use super::{BufferView, RemovalKind, RemovedItem};
    use crate::item_move::buffer::{
        BufferEntry, BufferListing, ListedItem, RemovalReason, RemovedReference,
        UnverifiedReference,
    };
    use crate::scan::item_id::{ItemId, OwnerId};
    use crate::scan::item_key::ItemKey;

    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");

    /// Venom Grip, the first item of Lydia, described in English, its size and slots changed:
    /// a width and a height that differ, so that they cannot be swapped.
    fn venom_grip() -> DescribedItem {
        let lydia = read_d2s(LYDIA).expect("character");
        DescribedItem {
            inv_width: 2,
            inv_height: 3,
            equip_slots: vec![1],
            ..ItemDescriber::game(GameKind::Warlock).describe_item(&lydia.items[0], 1, En)
        }
    }

    fn file(folder: &str, name: &str) -> SaveFile {
        SaveFile {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    /// A reference named `name` to the bytes `10..20` of the character list of `file`.
    fn reference(file: SaveFile, name: &str) -> ItemReference {
        ItemReference {
            file,
            place: ItemPlace {
                list: ItemList::Character,
                byte_range: 10..20,
            },
            identifier: Some(7),
            hash: 0xab,
            name: name.to_owned(),
        }
    }

    /// The item `number` of `name` in `folder`, listed at `location` on `(x, y)`.
    fn listed(folder: &str, name: &str, number: usize, location: Location) -> ListedItem {
        let id = ItemId {
            owner: OwnerId {
                folder: folder.to_owned(),
                name: name.to_owned(),
            },
            number,
        };
        ListedItem {
            key: ItemKey::Compact(id.clone()),
            duplicate_id: false,
            id,
            location,
            x: 2,
            y: 1,
            item: venom_grip(),
        }
    }

    /// An entry of `reference`, found in `found` and listed as `item`.
    fn entry(reference: ItemReference, found: SaveFile, item: ListedItem) -> BufferEntry {
        BufferEntry {
            reference,
            file: found,
            place: ItemPlace {
                list: ItemList::Character,
                byte_range: 30..40,
            },
            item,
        }
    }

    #[tag(integration)]
    #[test]
    fn an_item_found_again_is_answered_where_it_lies_now_with_the_key_of_its_reference() {
        // kept at the root, found in Archive since; its game identifier is held by another item
        let shako = reference(file("", "Lydia.d2s"), "Shako");
        let found = listed("Archive", "Lydia", 4, Location::Inventory);
        let duplicate = ListedItem {
            key: ItemKey::Duplicate {
                owner: found.id.owner.clone(),
                identifier: 7,
            },
            duplicate_id: true,
            ..found
        };
        let listing = BufferListing {
            entries: vec![entry(shako, file("Archive", "Lydia.d2s"), duplicate)],
            ..BufferListing::default()
        };
        // the item described as it was listed, whatever the name it was added under
        assert_eq!(
            serde_json::to_value(BufferView::of(&listing, En)).expect("serializable"),
            json!({"entries":[{"reference":"/Lydia.d2s|character|10-20|7|00000000000000ab",
                "name":"Shako","itemId":"Archive/Lydia#00000007","duplicateId":true,"item":venom_grip(),
                "ownerId":"Archive/Lydia","folder":"Archive","location":"inventory",
                "locationLabel":"Inventory","x":2,"y":1,"invWidth":2,"invHeight":3,
                "equipSlots":[1],"contentHash":"00000000000000ab"}],"removed":[],"unverified":[]})
        );
    }

    #[tag(integration)]
    #[test]
    fn the_location_is_labelled_in_the_interface_language() {
        let stash = file("", "Shared.d2i");
        let listing = BufferListing {
            entries: vec![entry(
                reference(stash.clone(), "Shako"),
                stash,
                listed("", "Shared.d2i", 0, Location::StashTab(2)),
            )],
            ..BufferListing::default()
        };
        let view = BufferView::of(&listing, Fr);
        let item = &view.entries[0];
        assert_eq!(
            (
                item.item_id.as_str(),
                item.owner_id.as_str(),
                item.folder.as_str(),
                item.location,
                item.location_label.as_str()
            ),
            (
                "/Shared.d2i#0",
                "/Shared.d2i",
                "",
                Location::StashTab(2),
                "Onglet 2"
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_removed_reference_gives_the_name_of_its_item_and_its_reason() {
        let removed = |name: &str, reason| RemovedReference {
            name: name.to_owned(),
            reason,
        };
        let listing = BufferListing {
            removed: vec![
                removed("Shako", RemovalReason::Missing),
                removed(
                    "Harlequin Crest",
                    RemovalReason::Modified {
                        file: file("Archive", "Lydia.d2s"),
                    },
                ),
            ],
            ..BufferListing::default()
        };
        let item = |name: &str, reason, message: &str| RemovedItem {
            name: name.to_owned(),
            reason,
            message: message.to_owned(),
        };
        assert_eq!(
            BufferView::of(&listing, En).removed,
            [
                item(
                    "Shako",
                    RemovalKind::Missing,
                    "The item is no longer in the saves."
                ),
                item(
                    "Harlequin Crest",
                    RemovalKind::Modified,
                    "The item was modified in its save."
                ),
            ]
        );
        assert_eq!(
            BufferView::of(&listing, Fr).removed,
            [
                item(
                    "Shako",
                    RemovalKind::Missing,
                    "L'objet n'est plus dans les sauvegardes."
                ),
                item(
                    "Harlequin Crest",
                    RemovalKind::Modified,
                    "L'objet a été modifié dans sa sauvegarde."
                ),
            ]
        );
        let written =
            serde_json::to_string(&BufferView::of(&listing, En).removed[0]).expect("serializable");
        assert_eq!(
            written,
            r#"{"name":"Shako","reason":"missing","message":"The item is no longer in the saves."}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unverified_reference_gives_its_key_and_the_file_that_cannot_be_read() {
        let listing = BufferListing {
            unverified: vec![
                UnverifiedReference {
                    reference: reference(file("", "Lydia.d2s"), "Shako"),
                    file: file("Archive", "Lydia.d2s"),
                },
                UnverifiedReference {
                    reference: reference(file("", "Eikar.d2s"), "Stone of Jordan"),
                    file: file("", "Eikar.d2s"),
                },
            ],
            ..BufferListing::default()
        };
        assert_eq!(
            serde_json::to_string(&BufferView::of(&listing, En).unverified).expect("serializable"),
            r#"[{"reference":"/Lydia.d2s|character|10-20|7|00000000000000ab","name":"Shako","file":"Archive/Lydia.d2s"},{"reference":"/Eikar.d2s|character|10-20|7|00000000000000ab","name":"Stone of Jordan","file":"/Eikar.d2s"}]"#
        );
    }
}
