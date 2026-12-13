//! What the scans of the characters and of the shared stashes share: their languages, the
//! error of a save, and the records of the items of an owner.

pub(crate) mod cached_read;
pub mod character_scan;
pub mod item_search;
pub mod library;
pub mod parse_cache;
pub mod read_queries;
pub mod recorded_scans;
pub mod save_files;
pub mod scan_scheduler;
pub mod search_index;
pub mod snapshot;
pub mod stash_scan;

use d2r_core::codec_tables::Category;
use d2r_core::describe::described_item::DescribedItem;
use d2r_core::language::Language;
use d2r_core::move_buffer::content_hash;
use d2r_core::scan_labels::Location;
use d2r_save::error::ReadError;
use d2r_save::item::{Item, Mode};
use serde::{Serialize, Serializer};

use crate::models::items::{ContentHash, ItemRecord, OwnerKind};
use crate::save_store::SaveStoreError;

/// Languages of a scan: of the interface (locations, classes) and of the items.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Languages {
    /// Language of the interface.
    pub ui: Language,
    /// Language of the item descriptions.
    pub items: Language,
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

/// Whether an item is never listed (a potion): it is neither in the detail, nor in the stashes,
/// nor in the search, nor in the counters.
pub(crate) fn is_hidden(record: &ItemRecord) -> bool {
    record.item.category == Category::Potion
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
}

impl Owner<'_> {
    /// Identifier of the item numbered `number` in the file of the owner.
    pub(crate) fn item_id(&self, number: usize) -> String {
        format!("{}#{number}", self.id)
    }

    /// Record of the item numbered `number` in the file of the owner, described as `item`,
    /// lying at `location` in the cell `(x, y)`, its bytes hashing to `content_hash`.
    pub(crate) fn record(
        &self,
        number: usize,
        item: DescribedItem,
        location: Location,
        (x, y): (u16, u16),
        content_hash: ContentHash,
        ui: Language,
    ) -> ItemRecord {
        ItemRecord {
            id: self.item_id(number),
            item,
            owner_type: self.kind,
            owner_id: self.id.to_owned(),
            owner_name: self.name.to_owned(),
            owner_class: self.class_name.map(str::to_owned),
            folder: self.folder.to_owned(),
            archived: !self.folder.is_empty(),
            location,
            location_label: location.label(ui),
            x,
            y,
            content_hash,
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
