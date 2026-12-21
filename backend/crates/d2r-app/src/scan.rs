//! What the scans of the characters and of the shared stashes share: their languages and
//! miscellaneous items, the error of a save, and the records of the items of an owner.

pub(crate) mod cached_read;
pub mod character_scan;
mod homonyms;
pub mod item_id;
pub mod item_identities;
pub mod item_identity;
pub mod item_key;
pub mod item_keys;
pub mod item_search;
pub mod library;
pub mod mode_entries;
pub(crate) mod numbered_items;
pub mod parse_cache;
pub mod read_queries;
pub mod recorded_scans;
pub mod scan_scheduler;
pub mod search_index;
pub mod snapshot;
pub mod stash_scan;

use d2r_core::codec_tables::CodecTables;
use d2r_core::describe::described_item::DescribedItem;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameKind;
use d2r_core::language::Language;
use d2r_core::move_buffer::content_hash;
use d2r_core::scan_labels::Location;
use d2r_save::error::ReadError;
use d2r_save::item::{Item, Mode};
use serde::{Serialize, Serializer};

use crate::models::items::{ContentHash, ItemRecord, OwnerKind};
use crate::models::saves::OccupiedCells;
use crate::save_store::SaveStoreError;
use crate::scan::item_id::{ItemId, OwnerId};
use crate::scan::item_key::ItemKey;
use crate::scan::item_keys::ItemKeys;
use crate::settings::Settings;

/// Languages of a scan: of the interface (locations, classes) and of the items.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Languages {
    /// Language of the interface.
    pub ui: Language,
    /// Language of the item descriptions.
    pub items: Language,
}

/// Whether the miscellaneous items (potions, tomes, scrolls, keys, arrows…) of a scan are
/// hidden from the item lists, or listed like any item: the `show_misc_items` setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiscItems {
    /// Not listed, searched nor counted; served only for the layouts.
    Hidden,
    /// Listed like any item.
    Listed,
}

impl MiscItems {
    /// The miscellaneous items of `settings`: listed only if they show them.
    pub fn of(settings: &Settings) -> Self {
        if settings.show_misc_items {
            MiscItems::Listed
        } else {
            MiscItems::Hidden
        }
    }

    /// Whether the item of code `code`, of a save of the kind of game `kind`, is hidden from
    /// the item lists: a miscellaneous item (`ItemBase.misc_item`) while they are hidden. A
    /// hidden item goes neither to a shared stash nor into the move buffer.
    pub(crate) fn hides(self, kind: GameKind, code: &str) -> bool {
        self == MiscItems::Hidden
            && CodecTables::game(kind)
                .item(code)
                .is_some_and(|base| base.misc_item)
    }
}

/// How a scan shows the items: in which languages, whether the miscellaneous items are
/// hidden, and the keys that name them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScanView<'a> {
    /// Languages of the interface and of the items.
    pub languages: Languages,
    /// Whether the miscellaneous items are hidden or listed.
    pub misc_items: MiscItems,
    /// The keys of the items of the scan.
    pub keys: &'a ItemKeys,
}

/// Why a save (character or shared stash), or its items, could not be read.
#[derive(Clone, Debug, PartialEq)]
pub enum SaveError {
    /// The file could not be read.
    Store(SaveStoreError),
    /// The content is not a readable save, or one of its items is not readable.
    Format(ReadError),
}

/// An error is written as its variant (`store`, `format`), without text: the message is
/// written by the inbound adapters, in their language.
impl Serialize for SaveError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (index, variant) = match self {
            SaveError::Store(_) => (0, "store"),
            SaveError::Format(_) => (1, "format"),
        };
        serializer.serialize_unit_variant("SaveError", index, variant)
    }
}

/// Whether an item of a save of the kind of game `kind` is hidden by a scan whose
/// miscellaneous items are `misc_items`: it is then neither in the detail, nor in the stashes,
/// nor in the search, nor in the counters.
pub(crate) fn is_hidden(kind: GameKind, record: &ItemRecord, misc_items: MiscItems) -> bool {
    misc_items.hides(kind, &record.item.code)
}

/// Whether the scan of a save of the kind of game `kind` ignores `item`: the tables of its kind
/// do not know its base, or that of an item socketed in it (a base of Reign of the Warlock only
/// in a save of the Expansion). An ignored item is neither listed, nor searched, nor counted,
/// nor moved; only its cells stay taken.
pub(crate) fn is_ignored(kind: GameKind, item: &Item) -> bool {
    !CodecTables::game(kind).knows(item)
}

/// The describer of `item`, of a save of the kind of game `kind`: the tables of its kind, or
/// those of Reign of the Warlock for an ignored item ([`is_ignored`]). They hold every base the
/// reading knows, and give the size of the cells it takes.
pub(crate) fn describer_of(kind: GameKind, item: &Item) -> ItemDescriber<'static> {
    if is_ignored(kind, item) {
        ItemDescriber::game(GameKind::Warlock)
    } else {
        ItemDescriber::game(kind)
    }
}

/// The cells of its grid taken by the item `record`.
pub(crate) fn occupied_cells(record: &ItemRecord) -> OccupiedCells {
    OccupiedCells {
        code: record.item.code.clone(),
        location: record.location,
        x: record.x,
        y: record.y,
        width: record.item.inv_width,
        height: record.item.inv_height,
    }
}

/// Owner of items, as written in their records.
pub(crate) struct Owner<'a> {
    /// `character` or `stash`.
    pub(crate) kind: OwnerKind,
    /// Identifier of the owner.
    pub(crate) id: &'a str,
    /// Name of the owner.
    pub(crate) name: &'a str,
    /// Class of a character, none for a stash.
    pub(crate) class_name: Option<&'a str>,
    /// Archive folder, empty for the active owners.
    pub(crate) folder: &'a str,
    /// Name of the owner in its identifier: the name of a character, the file name of a
    /// shared stash.
    pub(crate) key_name: &'a str,
    /// The keys of the items of the scan.
    pub(crate) keys: &'a ItemKeys,
    /// Language of the interface, of the locations.
    pub(crate) ui: Language,
}

impl Owner<'_> {
    /// Key of the item numbered `number` in the file of the owner, whose game identifier is
    /// `identifier`.
    pub(crate) fn item_key(&self, number: usize, identifier: Option<u32>) -> ItemKey {
        let item = ItemId {
            owner: OwnerId {
                folder: self.folder.to_owned(),
                name: self.key_name.to_owned(),
            },
            number,
        };
        self.keys.key(&item, identifier)
    }

    /// Record of the item numbered `number` in the file of the owner, of game identifier
    /// `identifier`, described as `item`, lying at `location` in the cell `(x, y)`, its bytes
    /// hashing to `content_hash`.
    pub(crate) fn record(
        &self,
        (number, identifier): (usize, Option<u32>),
        item: DescribedItem,
        location: Location,
        (x, y): (u16, u16),
        content_hash: ContentHash,
    ) -> ItemRecord {
        let key = self.item_key(number, identifier);
        ItemRecord {
            id: key.to_string(),
            item,
            owner_type: self.kind,
            owner_id: self.id.to_owned(),
            owner_name: self.name.to_owned(),
            owner_class: self.class_name.map(str::to_owned),
            folder: self.folder.to_owned(),
            archived: !self.folder.is_empty(),
            location,
            location_label: location.label(self.ui),
            x,
            y,
            content_hash,
            compact: identifier.is_none(),
            duplicate_id: self.keys.is_duplicate(identifier),
        }
    }
}

/// Content hash of `item`, read from the save file `bytes`.
pub(crate) fn item_hash(bytes: &[u8], item: &Item) -> ContentHash {
    ContentHash(content_hash(&bytes[item.byte_range.clone()]))
}

/// Column and row of an item in its grid; for an equipped item, its slot number and 0.
pub(crate) fn position(item: &Item) -> (u16, u16) {
    if item.mode == Mode::Equipped {
        (u16::from(item.body_location), 0)
    } else {
        (item.x, item.y)
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::game_mode::GameKind;
    use d2r_core::language::Language;
    use d2r_core::scan_labels::Location;
    use d2r_save::item::Item;

    use super::{MiscItems, Owner, is_hidden};
    use crate::models::items::{ContentHash, ItemRecord, OwnerKind};
    use crate::scan::item_id::OwnerId;
    use crate::scan::item_keys::ItemKeys;

    /// Record of an item of base `code`, in the inventory of a character.
    fn record(code: &str) -> ItemRecord {
        let owner = Owner {
            kind: OwnerKind::Character,
            id: "/Lydia",
            name: "Lydia",
            class_name: None,
            folder: "",
            key_name: "Lydia",
            keys: &ItemKeys::default(),
            ui: Language::En,
        };
        let item = Item {
            code: code.to_owned(),
            ..Item::new(0)
        };
        let described =
            ItemDescriber::game(GameKind::Warlock).describe_item(&item, 1, Language::En);
        owner.record(
            (0, None),
            described,
            Location::Inventory,
            (0, 0),
            ContentHash(0),
        )
    }

    #[test]
    fn the_misc_items_are_hidden_only_while_the_setting_hides_them() {
        // a potion, a tome, a scroll, a key, arrows, a quest item, a rune and a sword
        let codes = ["hp1", "tbk", "isc", "key", "aqv", "bks", "r01", "lsd"];
        let hidden = |misc_items| {
            codes
                .into_iter()
                .filter(|code| is_hidden(GameKind::Warlock, &record(code), misc_items))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            hidden(MiscItems::Hidden),
            ["hp1", "tbk", "isc", "key", "aqv", "bks"]
        );
        assert!(hidden(MiscItems::Listed).is_empty());
    }

    /// The id, compact and duplicate marks of the records of Lydia's items, whose game
    /// identifiers are 1, 2 twice, and none; Eikar also holding the identifier 1.
    fn marks() -> Vec<(String, bool, bool)> {
        let lydia = OwnerId {
            folder: String::new(),
            name: "Lydia".to_owned(),
        };
        let eikar = OwnerId {
            name: "Eikar".to_owned(),
            ..lydia.clone()
        };
        let identifiers = [Some(1), Some(2), Some(2), None];
        let keys = ItemKeys::of(&[(lydia, identifiers.to_vec()), (eikar, vec![Some(1)])]);
        let owner = Owner {
            kind: OwnerKind::Character,
            id: "/Lydia",
            name: "Lydia",
            class_name: None,
            folder: "",
            key_name: "Lydia",
            keys: &keys,
            ui: Language::En,
        };
        let sword = Item {
            code: "lsd".to_owned(),
            ..Item::new(0)
        };
        let described =
            ItemDescriber::game(GameKind::Warlock).describe_item(&sword, 1, Language::En);
        identifiers
            .into_iter()
            .enumerate()
            .map(|(number, identifier)| {
                let record = owner.record(
                    (number, identifier),
                    described.clone(),
                    Location::Inventory,
                    (0, 0),
                    ContentHash(0),
                );
                (record.id, record.compact, record.duplicate_id)
            })
            .collect()
    }

    #[test]
    fn an_identifier_held_twice_by_its_own_save_names_each_copy_by_its_number() {
        assert_eq!(
            marks(),
            [
                ("/Lydia#00000001".to_owned(), false, true),
                ("/Lydia#1".to_owned(), false, true),
                ("/Lydia#2".to_owned(), false, true),
                ("/Lydia#3".to_owned(), true, false),
            ]
        );
    }
}
