//! The move buffer, kept through the `MoveBufferStore` port: add an item read from its save,
//! list the references (each one checked against the saves read again: a reference whose item
//! is missing or modified is removed), remove a reference, empty the buffer. Adding writes no
//! save: it is allowed while the game runs.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{iter, slice};

use d2r_core::describe::described_item::DescribedItem;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::{GameMode, is_classic};
use d2r_core::move_buffer::{
    AlreadyInBuffer, Candidate, ItemPlace, ItemReference, MoveBuffer, Resolution, SaveFile,
    SaveItems, resolve,
};
use d2r_core::save_files::base_name;
use d2r_core::scan_labels::Location;
use d2r_core::search::spell_ligatures;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::character::{Character, read_d2s};
use d2r_save::error::ReadError;
use d2r_save::stash::{StashTab, read_d2i};
use thiserror::Error;

use crate::item_move::buffer_store::MoveBufferStore;
use crate::item_move::move_log;
use crate::item_move::move_service::RefusedSource;
use crate::item_move::save_items::{OwnerFileError, is_stash, movable, owner_file};
use crate::save_files::{file_name, is_archive_folder};
use crate::save_store::{SaveStore, SaveStoreError};
use crate::scan::character_scan::description_level;
use crate::scan::item_id::{ItemId, OwnerId};
use crate::scan::item_key::ItemKey;
use crate::scan::item_keys::ItemKeys;
use crate::scan::numbered_items::{NumberedItem, character_items, stash_items};
use crate::scan::stash_scan::STASH_LEVEL;
use crate::scan::{MiscItems, is_ignored};

/// Why an action on the buffer failed. Its `Display` is an English text for the logs.
#[derive(Debug, PartialEq, Error)]
pub enum BufferError {
    /// The save file could not be read.
    #[error("the saves could not be read")]
    Store(#[source] SaveStoreError),
    /// The save file is not a readable save.
    #[error("the save cannot be read")]
    Format(#[source] ReadError),
    /// The save has no item of this number, or the scan ignores it.
    #[error("no such item in the save")]
    NoSuchItem,
    /// The item of this number does not have the game identifier the last scan saw on it:
    /// the save changed since that scan.
    #[error("the item changed since the last scan")]
    ItemChanged,
    /// The item is already in the buffer.
    #[error("the item is already in the buffer")]
    AlreadyInBuffer,
    /// The reference to remove is not in the buffer.
    #[error("the reference is not in the buffer")]
    NotInBuffer,
    /// The buffer could not be written, for the reason given.
    #[error("the buffer cannot be written: {0}")]
    Unwritable(String),
    /// No save (`.d2s`) of the character.
    #[error("no save of the character {}/{}", .0.folder, .0.name)]
    CharacterNotFound(OwnerId),
    /// No shared stash (`.d2i`) of this name.
    #[error("no shared stash {}/{}", .0.folder, .0.name)]
    StashNotFound(OwnerId),
    /// The item lies where the move would not take it from.
    #[error("the item cannot be moved from where it lies: {0:?}")]
    SourceNotAllowed(RefusedSource),
    /// The item is hidden by the settings (a miscellaneous item while they hide them): it is
    /// moved only from the layouts of its owner.
    #[error("a hidden item does not go into the buffer")]
    HiddenItemNotBufferable,
    /// The item is compact (without game identifier): it moves only inside its own file.
    #[error("a compact item does not go into the buffer")]
    CompactItemNotBufferable,
    /// The item belongs to a dead hardcore character: no item leaves its save.
    #[error("{}/{} is a dead hardcore character", .0.folder, .0.name)]
    DeadHardcoreCharacter(OwnerId),
}

/// An item to add to the buffer, as the last scan saw it: its number in its file and its game
/// identifier, none for a compact item (without game identifier), whose identity is then not
/// checked.
#[derive(Clone, Debug, PartialEq)]
pub struct ScannedItem {
    /// Its number in its file.
    pub id: ItemId,
    /// The game identifier the last scan saw on it.
    pub identifier: Option<u32>,
}

impl ScannedItem {
    /// The item named `key` in `keys`, the keys of a scan, with the game identifier that scan
    /// saw on it; none if `key` names no item of the scan.
    pub fn of(keys: &ItemKeys, key: &ItemKey) -> Option<ScannedItem> {
        Some(ScannedItem {
            id: keys.item(key)?.clone(),
            identifier: keys.identifier(key),
        })
    }
}

/// What became of one item of `BufferService::add_items`.
#[derive(Debug, PartialEq)]
pub enum BulkOutcome {
    /// The item was added, as this reference.
    Added(ItemReference),
    /// The buffer already held the item (before the call, or earlier in the same call).
    AlreadyInBuffer,
    /// The item was refused, for this reason.
    Refused(BufferError),
}

/// Where the item of a reference lies now, as the scan lists it (`ItemRecord`).
#[derive(Clone, Debug, PartialEq)]
pub struct ListedItem {
    /// Its number in its file, numbered as the scan numbers it.
    pub id: ItemId,
    /// Its key in the API (`ItemRecord.id`).
    pub key: ItemKey,
    /// Its game identifier is held by several items of the scan (`ItemRecord.duplicateId`).
    pub duplicate_id: bool,
    /// Its location.
    pub location: Location,
    /// Its column, or its slot when it is equipped.
    pub x: u16,
    /// Its row, 0 when it is equipped.
    pub y: u16,
    /// The item described as the scan describes it (`ItemRecord.item`).
    pub item: DescribedItem,
}

/// A reference of the buffer whose item was found again, and where it lies now.
#[derive(Clone, Debug, PartialEq)]
pub struct BufferEntry {
    /// The reference, as kept in the buffer.
    pub reference: ItemReference,
    /// The file that holds the item now.
    pub file: SaveFile,
    /// Where the item lies now in that file.
    pub place: ItemPlace,
    /// The item as the scan lists it.
    pub item: ListedItem,
}

/// Why a reference was removed from the buffer when it was listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemovalReason {
    /// The item is in none of the candidate files.
    Missing,
    /// The item was found by its identifier in `file`, but it was modified.
    Modified {
        /// The file that holds the modified item.
        file: SaveFile,
    },
}

/// A reference removed from the buffer when it was listed: the name of its item and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovedReference {
    /// Name of the item.
    pub name: String,
    /// Why it was removed.
    pub reason: RemovalReason,
}

/// The buffer as listed: the references kept, in their order, and those removed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BufferListing {
    /// The references whose item was found, in the order they were added.
    pub entries: Vec<BufferEntry>,
    /// The references removed, in the order they were added.
    pub removed: Vec<RemovedReference>,
    /// The references kept without being checked, in the order they were added.
    pub unverified: Vec<UnverifiedReference>,
}

impl BufferListing {
    /// The keys of the items found again (`ItemRecord.id`), those of the references removed
    /// or kept unverified left out.
    pub fn item_ids(&self) -> BTreeSet<String> {
        self.entries
            .iter()
            .map(|entry| entry.item.key.to_string())
            .collect()
    }
}

/// A reference kept without being checked: a candidate file, searched before the item was
/// found, exists but cannot be read whole (locked, not a save, item list read in part).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnverifiedReference {
    /// The reference, kept as it is.
    pub reference: ItemReference,
    /// The file that cannot be read.
    pub file: SaveFile,
}

/// The use cases of the buffer of the game mode `mode`, on the saves of `saves_dir` read
/// through `saves`, the buffers being kept through `buffer`: the buffers of the other modes
/// are neither read nor written.
pub struct BufferService<'a> {
    /// The save files.
    pub saves: &'a dyn SaveStore,
    /// The file of the buffer.
    pub buffer: &'a dyn MoveBufferStore,
    /// The saves folder.
    pub saves_dir: &'a Path,
    /// Whether the miscellaneous items are hidden or listed.
    pub misc_items: MiscItems,
    /// The game mode whose buffer is used.
    pub mode: GameMode,
}

impl BufferService<'_> {
    /// Adds the item `item`, read from its file at its number, named in `language`; refused
    /// if the item found there no longer has the game identifier the scan saw on it (the
    /// save changed since the scan; not checked for an item seen without one), if the move
    /// would not take it from where it lies, if it is compact (without game identifier), if
    /// the settings hide it, or if the buffer already holds it. An unreadable buffer is
    /// logged and starts empty.
    pub fn add_item(
        &self,
        item: &ScannedItem,
        language: Language,
    ) -> Result<ItemReference, BufferError> {
        let outcome = self
            .add_items(slice::from_ref(item), language)?
            .into_iter()
            .next()
            .expect("one outcome per item");
        match outcome {
            BulkOutcome::Added(reference) => Ok(reference),
            BulkOutcome::AlreadyInBuffer => Err(BufferError::AlreadyInBuffer),
            BulkOutcome::Refused(error) => Err(error),
        }
    }

    /// Adds the items named `items`, in their order, as `add_item` adds one, the buffer
    /// loaded and written once: each item gets its outcome, in the order of `items`, and a
    /// refused item does not stop the others. The buffer is written only when an item is
    /// added; if it cannot be written, the call fails and no item is added.
    pub fn add_items(
        &self,
        items: &[ScannedItem],
        language: Language,
    ) -> Result<Vec<BulkOutcome>, BufferError> {
        let mut buffer = self.load();
        let mut added = Vec::new();
        let outcomes: Vec<BulkOutcome> = items
            .iter()
            .map(|item| match self.reference(item, language) {
                Ok((reference, item_at)) => match buffer.add(reference.clone()) {
                    Ok(()) => {
                        added.push(item_at);
                        BulkOutcome::Added(reference)
                    }
                    Err(AlreadyInBuffer) => BulkOutcome::AlreadyInBuffer,
                },
                Err(error) => BulkOutcome::Refused(error),
            })
            .collect();
        if !added.is_empty() {
            self.save(buffer.references())?;
        }
        let mut added = added.iter();
        for (item, outcome) in items.iter().zip(&outcomes) {
            match outcome {
                BulkOutcome::Added(_) => move_log::buffered(added.next().expect("an item added")),
                BulkOutcome::AlreadyInBuffer => {
                    move_log::buffer_refused(&item.id, &BufferError::AlreadyInBuffer);
                }
                BulkOutcome::Refused(error) => move_log::buffer_refused(&item.id, error),
            }
        }
        Ok(outcomes)
    }

    /// The reference to the item named `item`, read from its file, named in `language`, and
    /// the item and where it lies as the logs name them ([`move_log::item_at`]); refused if
    /// the item of its number no longer has the game identifier the scan saw on it (checked
    /// first, as the other refusals would be about another item), if the move would not take
    /// it from where it lies, if it is compact, or if the settings hide it; a save of another
    /// game mode holds no item for this buffer, nor an item the scan ignores, and a Classic
    /// character is not found.
    fn reference(
        &self,
        scanned: &ScannedItem,
        language: Language,
    ) -> Result<(ItemReference, String), BufferError> {
        let item = &scanned.id;
        let path =
            owner_file(self.saves, self.saves_dir, &item.owner).map_err(|error| match error {
                OwnerFileError::CharacterNotFound(owner) => BufferError::CharacterNotFound(owner),
                OwnerFileError::StashNotFound(owner) => BufferError::StashNotFound(owner),
                OwnerFileError::Store(error) => BufferError::Store(error),
            })?;
        let file = SaveFile {
            folder: item.owner.folder.clone(),
            name: file_name(&path),
        };
        let bytes = self.saves.read(&path).map_err(BufferError::Store)?;
        let save = ReadSave::read(&file.name, &bytes).map_err(BufferError::Format)?;
        // the application does not support Classic
        if let ReadSave::Character(character) = &save
            && is_classic(character.game_version)
        {
            return Err(BufferError::CharacterNotFound(item.owner.clone()));
        }
        // the save of another mode is not among the saves shown
        if !save.is_of_mode(&file.name, self.mode) {
            return Err(BufferError::NoSuchItem);
        }
        if let ReadSave::Character(character) = &save
            && character.hardcore
            && character.dead
        {
            return Err(BufferError::DeadHardcoreCharacter(item.owner.clone()));
        }
        let numbered = save.numbered();
        let found = numbered.get(item.number).ok_or(BufferError::NoSuchItem)?;
        if scanned
            .identifier
            .is_some_and(|identifier| found.item.identifier != Some(identifier))
        {
            return Err(BufferError::ItemChanged);
        }
        // the scan does not list an item it ignores
        let kind = save.kind(&file.name);
        if is_ignored(kind, found.item) {
            return Err(BufferError::NoSuchItem);
        }
        movable(found).map_err(BufferError::SourceNotAllowed)?;
        if found.item.identifier.is_none() {
            return Err(BufferError::CompactItemNotBufferable);
        }
        if self.misc_items.hides(kind, &found.item.code) {
            return Err(BufferError::HiddenItemNotBufferable);
        }
        let list = found.origin.list().expect("a movable item lies in a list");
        // the name of an item does not depend on the level of its owner
        let name = ItemDescriber::game(kind)
            .describe_item(found.item, 1, language)
            .name;
        let item_at = move_log::item_at(kind, found.item, &item.owner, found.origin);
        Ok((
            ItemReference::new(file, list, found.item, &bytes, name),
            item_at,
        ))
    }

    /// The references of the buffer, each one looked for in its file, then in the file of the
    /// same name of the root and of the archive folders: a reference whose item is missing or
    /// modified is removed, and the buffer rewritten only then (a failed write is logged). A
    /// reference is kept unverified when a file searched before its item is found cannot be
    /// read whole; a save of another game mode is not searched. The items found are named by
    /// `keys`, those of the last scan.
    pub fn list(&self, language: Language, keys: &ItemKeys) -> BufferListing {
        let folders = self.folders();
        let mut listing = BufferListing::default();
        let mut kept = Vec::new();
        for reference in self.load().references() {
            match self.check(reference, &folders, (language, keys)) {
                Check::Found { file, place, item } => {
                    kept.push(reference.clone());
                    listing.entries.push(BufferEntry {
                        reference: reference.clone(),
                        file,
                        place,
                        item: *item,
                    });
                }
                Check::Unverified(file) => {
                    kept.push(reference.clone());
                    listing.unverified.push(UnverifiedReference {
                        reference: reference.clone(),
                        file,
                    });
                }
                Check::Removed(reason) => listing.removed.push(RemovedReference {
                    name: reference.name.clone(),
                    reason,
                }),
            }
        }
        if !listing.removed.is_empty()
            && let Err(error) = self.buffer.save(self.mode, &kept)
        {
            tracing::warn!("Cannot write the move buffer: {error}");
        }
        listing
    }

    /// Removes `reference` from the buffer: the reference of the same file, place,
    /// identifier and hash, whatever its name.
    pub fn remove(&self, reference: &ItemReference) -> Result<(), BufferError> {
        let mut references = self.load().references().to_vec();
        let index = references
            .iter()
            .position(|present| same_reference(present, reference))
            .ok_or(BufferError::NotInBuffer)?;
        references.remove(index);
        self.save(&references)
    }

    /// Empties the buffer.
    pub fn clear(&self) -> Result<(), BufferError> {
        self.save(&[])
    }

    /// The buffer kept; an unreadable buffer is logged and starts empty, a reference already
    /// there is left out.
    fn load(&self) -> MoveBuffer {
        let references = self.buffer.load(self.mode).unwrap_or_else(|reason| {
            tracing::warn!("The move buffer cannot be read, it starts empty: {reason}");
            None
        });
        let mut buffer = MoveBuffer::default();
        for reference in references.unwrap_or_default() {
            let _ = buffer.add(reference);
        }
        buffer
    }

    /// Writes `references` as the buffer.
    fn save(&self, references: &[ItemReference]) -> Result<(), BufferError> {
        self.buffer
            .save(self.mode, references)
            .map_err(|error| BufferError::Unwritable(error.to_string()))
    }

    /// Path of `file` in the saves folder.
    fn path(&self, file: &SaveFile) -> PathBuf {
        self.saves_dir.join(&file.folder).join(&file.name)
    }

    /// The root (empty name), then the archive folders in the order of the scan.
    fn folders(&self) -> Vec<String> {
        let mut archives: Vec<String> = self
            .saves
            .list(self.saves_dir)
            .unwrap_or_default()
            .into_iter()
            .filter(|dir| is_archive_folder(self.saves, dir))
            .map(|dir| file_name(&dir))
            .collect();
        archives.sort_by_cached_key(|name| spell_ligatures(&name.to_lowercase()));
        let mut folders = vec![String::new()];
        folders.extend(archives);
        folders
    }

    /// What became of the item of `reference`, searched in its folder, then in `folders` (a
    /// shared stash in the saves folder only); found, it is described in `language` and named
    /// by `keys`.
    fn check(
        &self,
        reference: &ItemReference,
        folders: &[String],
        (language, keys): (Language, &ItemKeys),
    ) -> Check {
        let own = &reference.file.folder;
        for folder in iter::once(own).chain(folders.iter().filter(|folder| *folder != own)) {
            let file = SaveFile {
                folder: folder.clone(),
                name: reference.file.name.clone(),
            };
            let path = self.path(&file);
            // the game only keeps shared stashes in the saves folder
            let ignored = is_stash(&file.name) && !folder.is_empty();
            if ignored || !self.saves.is_regular_file(&path) {
                continue;
            }
            let read = self.saves.read(&path).ok().and_then(|bytes| {
                let save = ReadSave::read(&file.name, &bytes).ok()?;
                save.is_whole().then_some((bytes, save))
            });
            let Some((bytes, save)) = read else {
                return Check::Unverified(file);
            };
            if !save.is_of_mode(&file.name, self.mode) {
                continue;
            }
            let candidate = Candidate {
                file: &file,
                bytes: &bytes,
                items: save.items_of_lists(),
            };
            match resolve(reference, &[candidate]) {
                Resolution::Found { file, place } => {
                    let item = Box::new(save.listed(&file, &place, language, keys));
                    return Check::Found { file, place, item };
                }
                Resolution::Modified { file } => {
                    return Check::Removed(RemovalReason::Modified { file });
                }
                Resolution::Missing => {}
            }
        }
        Check::Removed(RemovalReason::Missing)
    }
}

/// The two references are the same, their names left out.
fn same_reference(first: &ItemReference, second: &ItemReference) -> bool {
    first.file == second.file
        && first.place == second.place
        && first.identifier == second.identifier
        && first.hash == second.hash
}

/// What the listing makes of a reference.
enum Check {
    /// Its item lies in `file`, at `place`, listed as `item`.
    Found {
        file: SaveFile,
        place: ItemPlace,
        item: Box<ListedItem>,
    },
    /// The file, searched before the item was found, cannot be read whole.
    Unverified(SaveFile),
    /// The reference is removed.
    Removed(RemovalReason),
}

/// A save read from its bytes: a character (`.d2s`) or a shared stash (`.d2i`, by its
/// extension, regardless of case).
enum ReadSave {
    Character(Box<Character>),
    Stash(Vec<StashTab>),
}

impl ReadSave {
    /// The save of the file `name` whose content is `bytes`.
    fn read(name: &str, bytes: &[u8]) -> Result<ReadSave, ReadError> {
        if is_stash(name) {
            Ok(ReadSave::Stash(read_d2i(bytes)))
        } else {
            read_d2s(bytes).map(|character| ReadSave::Character(Box::new(character)))
        }
    }

    /// The kind of game whose tables describe this save, of the file `name`: of a character,
    /// its game version ([`GameKind::describing`]); of a shared stash, its file name.
    fn kind(&self, name: &str) -> GameKind {
        match self {
            ReadSave::Character(character) => GameKind::describing(character.game_version),
            ReadSave::Stash(_) => GameMode::of_shared_stash(name).game_kind,
        }
    }

    /// Whether this save, of the file `name`, is of the game mode `mode`, as the scan sees it:
    /// a character of no known kind of game is of every mode, a Classic one of none.
    fn is_of_mode(&self, name: &str, mode: GameMode) -> bool {
        match self {
            ReadSave::Character(character) => {
                !is_classic(character.game_version)
                    && GameMode::of_character(character.game_version, character.hardcore)
                        .is_none_or(|own| own == mode)
            }
            ReadSave::Stash(_) => GameMode::of_shared_stash(name) == mode,
        }
    }

    /// Its items, numbered as the scan numbers them.
    fn numbered(&self) -> Vec<NumberedItem<'_>> {
        match self {
            ReadSave::Character(character) => character_items(character),
            ReadSave::Stash(tabs) => stash_items(tabs),
        }
    }

    /// The item of `file`, this save, at `place`, as the scan lists it, named by `keys`.
    fn listed(
        &self,
        file: &SaveFile,
        place: &ItemPlace,
        language: Language,
        keys: &ItemKeys,
    ) -> ListedItem {
        let numbered = self.numbered();
        let found = numbered
            .iter()
            .find(|numbered| {
                numbered.origin.list() == Some(place.list)
                    && numbered.item.byte_range == place.byte_range
            })
            .expect("an item found in the save");
        let name = if is_stash(&file.name) {
            file.name.as_str()
        } else {
            base_name(&file.name)
        };
        let kind = self.kind(&file.name);
        let (location, (x, y)) = found.listed(kind);
        let level = match self {
            ReadSave::Character(character) => description_level(character),
            ReadSave::Stash(_) => STASH_LEVEL,
        };
        let id = ItemId {
            owner: OwnerId {
                folder: file.folder.clone(),
                name: name.to_owned(),
            },
            number: found.number,
        };
        ListedItem {
            key: keys.key(&id, found.item.identifier),
            duplicate_id: keys.is_duplicate(found.item.identifier),
            id,
            location,
            x,
            y,
            item: ItemDescriber::game(kind).describe_item(found.item, level, language),
        }
    }

    /// Whether every item list was read whole.
    fn is_whole(&self) -> bool {
        match self {
            ReadSave::Character(character) => character.item_error.is_none(),
            ReadSave::Stash(tabs) => tabs.iter().all(|tab| tab.error.is_none()),
        }
    }

    /// The item lists, for the resolution of a reference.
    fn items_of_lists(&self) -> SaveItems<'_> {
        match self {
            ReadSave::Character(character) => SaveItems::Character(character),
            ReadSave::Stash(tabs) => SaveItems::Stash(tabs),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use d2r_core::describe::described_item::DescribedItem;
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::game_mode::GameMode;
    use d2r_core::move_buffer::{ItemList, ItemReference, SaveFile};
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_save::character::read_d2s;
    use d2r_save::error::ReadError;
    use d2r_save::graft::{ListKind, insert_item, move_item, remove_item};
    use d2r_save::item::Mode;
    use d2r_save::item_position::{Placement, StoragePage};
    use d2r_save::stash::read_d2i;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{
        BufferEntry, BufferError, BufferListing, BufferService, BulkOutcome, ListedItem,
        RemovalReason, RemovedReference, ScannedItem, UnverifiedReference,
    };
    use crate::error_chain::ErrorChain;
    use crate::item_move::move_service::RefusedSource;
    use crate::save_store::{FileMetadata, SaveStoreError};
    use crate::scan::character_scan::scan_character;
    use crate::scan::item_id::{ItemId, OwnerId};
    use crate::scan::item_key::ItemKey;
    use crate::scan::item_keys::{ItemKeys, number_of};
    use crate::scan::numbered_items::{character_items, stash_items};
    use crate::scan::stash_scan::scan_stash;
    use crate::scan::{Languages, MiscItems, ScanView};
    use crate::testing::log_capture::captured;
    use crate::testing::move_buffer_store::FakeMoveBufferStore;
    use crate::testing::save_store::{FakeStore, SAVES, saves};
    use crate::time::timestamp::Timestamp;

    const LYDIA: &[u8] = include_bytes!("../../../../testdata/saves/Lydia.d2s");
    const STASH: &[u8] =
        include_bytes!("../../../../testdata/saves/ModernSharedStashSoftCoreV2.d2i");
    const STASH_NAME: &str = "ModernSharedStashSoftCoreV2.d2i";

    fn file(folder: &str, name: &str) -> SaveFile {
        SaveFile {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    /// Reference to the item `index` of the list `list` of `bytes`, kept as `file`.
    fn reference(
        file: SaveFile,
        bytes: &[u8],
        list: ItemList,
        index: usize,
        name: &str,
    ) -> ItemReference {
        let item = match list {
            ItemList::StashTab(tab) => read_d2i(bytes)[tab].items[index].clone(),
            // no reference save has an item on a mercenary
            _ => read_d2s(bytes).expect("character").items[index].clone(),
        };
        ItemReference::new(file, list, &item, bytes, name.to_owned())
    }

    /// Reference to the first item of Lydia (Venom Grip), kept in `folder`.
    fn venom_grip(folder: &str) -> ItemReference {
        reference(
            file(folder, "Lydia.d2s"),
            LYDIA,
            ItemList::Character,
            0,
            "Venom Grip",
        )
    }

    /// Reference to the first item of the third tab of the shared stash, kept in `folder`.
    fn sacred_charge(folder: &str) -> ItemReference {
        reference(
            file(folder, STASH_NAME),
            STASH,
            ItemList::StashTab(2),
            0,
            "Bul-Kathos' Sacred Charge",
        )
    }

    /// The buffer over `saves`, the miscellaneous items hidden, as by default.
    fn service<'a>(saves: &'a FakeStore, buffer: &'a FakeMoveBufferStore) -> BufferService<'a> {
        service_with(MiscItems::Hidden, saves, buffer)
    }

    /// The buffer over `saves`, the miscellaneous items `misc_items`.
    fn service_with<'a>(
        misc_items: MiscItems,
        saves: &'a FakeStore,
        buffer: &'a FakeMoveBufferStore,
    ) -> BufferService<'a> {
        BufferService {
            saves,
            buffer,
            saves_dir: Path::new(SAVES),
            misc_items,
            mode: GameMode::default(),
        }
    }

    /// Saves held in memory, under the folders `archives`: each file is `(path relative to
    /// the saves folder, content)`.
    fn store(archives: &[&str], files: &[(&str, &[u8])]) -> FakeStore {
        files
            .iter()
            .fold(FakeStore::new(&[], archives), |store, (path, content)| {
                store.with_file(path, Ok(content.to_vec()), 0)
            })
    }

    /// The item named `id` by the API (`<folder>/<name>#<number>`).
    fn item_id(id: &str) -> ItemId {
        let (owner, number) = id.rsplit_once('#').expect("an item identifier");
        let (folder, name) = owner.rsplit_once('/').expect("an owner identifier");
        ItemId {
            owner: OwnerId {
                folder: folder.to_owned(),
                name: name.to_owned(),
            },
            number: number.parse().expect("a number"),
        }
    }

    /// The item named `id` by the API (`<folder>/<name>#<number>`), as a compact item: without
    /// a game identifier to check.
    fn unchecked(id: &str) -> ScannedItem {
        ScannedItem {
            id: item_id(id),
            identifier: None,
        }
    }

    /// The item named `id` by the API (`<folder>/<name>#<number>`), seen by the last scan with
    /// the game identifier `identifier`.
    fn seen_as(id: &str, identifier: u32) -> ScannedItem {
        ScannedItem {
            id: item_id(id),
            identifier: Some(identifier),
        }
    }

    /// Lydia's save without her item `number`: the items after it take the number before.
    fn lydia_without(number: usize) -> Vec<u8> {
        let item = read_d2s(LYDIA).expect("character").items[number]
            .byte_range
            .clone();
        remove_item(LYDIA, ListKind::Character, item).expect("removed")
    }

    /// The game identifier of Lydia's item `number`, in her reference save.
    fn lydia_identifier(number: usize) -> u32 {
        read_d2s(LYDIA).expect("character").items[number]
            .identifier
            .expect("a complete item")
    }

    /// The item `number` of the save `name` whose content is `bytes`, described as the scan
    /// describes it (`ItemRecord.item`), in `language`.
    fn scanned(bytes: &[u8], name: &str, number: usize, language: Language) -> DescribedItem {
        let file = Path::new(name);
        let metadata = FileMetadata {
            modified: Timestamp::from_millis(0),
            size: 0,
        };
        let view = ScanView {
            languages: Languages {
                ui: language,
                items: language,
            },
            misc_items: MiscItems::Hidden,
            keys: &ItemKeys::default(),
        };
        let identifiers: Vec<_> = if name.ends_with(".d2i") {
            stash_items(&read_d2i(bytes))
                .iter()
                .map(|numbered| numbered.item.identifier)
                .collect()
        } else {
            character_items(&read_d2s(bytes).expect("character"))
                .iter()
                .map(|numbered| numbered.item.identifier)
                .collect()
        };
        let records = if name.ends_with(".d2i") {
            scan_stash(Ok((&read_d2i(bytes), bytes)), file, metadata, view).items
        } else {
            let character = read_d2s(bytes).expect("character");
            scan_character(Ok((&character, bytes)), file, metadata, "", &[], view).items
        };
        records
            .into_iter()
            .find(|record| number_of(&record.id, &identifiers) == number)
            .expect("a scanned item")
            .item
    }

    /// The game identifier of the item `id`, of Lydia or of the reference stash.
    fn identifier(id: &ItemId) -> Option<u32> {
        let numbered = if id.owner.name.ends_with(".d2i") {
            stash_items(&read_d2i(STASH))
                .iter()
                .map(|numbered| numbered.item.identifier)
                .collect::<Vec<_>>()
        } else {
            character_items(&read_d2s(LYDIA).expect("character"))
                .iter()
                .map(|numbered| numbered.item.identifier)
                .collect()
        };
        numbered[id.number]
    }

    /// The item `id`, listed at `location` on the cell or slot `(x, y)`, described as `item`,
    /// named by its key among no other save.
    fn listed(id: &str, location: Location, (x, y): (u16, u16), item: DescribedItem) -> ListedItem {
        let id = item_id(id);
        ListedItem {
            key: ItemKeys::default().key(&id, identifier(&id)),
            duplicate_id: false,
            id,
            location,
            x,
            y,
            item,
        }
    }

    /// The entry of `reference`, found in `file` at the place it records, listed as `item`.
    fn entry_in(reference: &ItemReference, file: SaveFile, item: ListedItem) -> BufferEntry {
        BufferEntry {
            reference: reference.clone(),
            file,
            place: reference.place.clone(),
            item,
        }
    }

    /// Venom Grip, the first item of Lydia, listed in her personal stash, in `folder`.
    fn venom_grip_listed(folder: &str) -> ListedItem {
        listed(
            &format!("{folder}/Lydia#0"),
            Location::Stash,
            (0, 4),
            scanned(LYDIA, "Lydia.d2s", 0, Language::En),
        )
    }

    /// Bul-Kathos' Sacred Charge, the first item of the third tab, listed in the shared stash
    /// `name` of `folder`.
    fn sacred_charge_listed(folder: &str, name: &str) -> ListedItem {
        listed(
            &format!("{folder}/{name}#62"),
            Location::StashTab(3),
            (0, 6),
            scanned(STASH, STASH_NAME, 62, Language::En),
        )
    }

    #[tag(integration)]
    #[test]
    fn the_identifiers_of_a_listing_are_those_of_the_items_found_again() {
        let listing = BufferListing {
            entries: vec![
                entry_in(
                    &venom_grip(""),
                    file("Archive", "Lydia.d2s"),
                    venom_grip_listed("Archive"),
                ),
                entry_in(
                    &sacred_charge(""),
                    file("", STASH_NAME),
                    sacred_charge_listed("", STASH_NAME),
                ),
            ],
            removed: vec![RemovedReference {
                name: "Shako".to_owned(),
                reason: RemovalReason::Missing,
            }],
            unverified: unverified("", "Lydia.d2s"),
        };
        assert_eq!(
            listing.item_ids(),
            ["9eb45d0e", "4897adc0"].map(str::to_owned).into()
        );
        assert_eq!(BufferListing::default().item_ids(), [].into());
    }

    // ------------------------------------------------------------------ add

    #[tag(integration)]
    #[test]
    fn an_item_is_added_by_its_identifier_in_the_api_named_in_the_language_of_the_items() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA), ("ModernStash.d2i", STASH)]);
        let buffer = FakeMoveBufferStore::default();
        let service = service(&saves, &buffer);
        assert_eq!(
            service.add_item(&unchecked("/Lydia#0"), Language::En),
            Ok(venom_grip(""))
        );
        // the 62nd item of the stash is the first one of its third tab
        let charge = reference(
            file("", "ModernStash.d2i"),
            STASH,
            ItemList::StashTab(2),
            0,
            "Fulgurance sacrée de Bul-Kathos",
        );
        assert_eq!(
            service.add_item(&unchecked("/ModernStash.d2i#62"), Language::Fr),
            Ok(charge.clone())
        );
        assert_eq!(buffer.references(), Some(vec![venom_grip(""), charge]));
        assert_eq!(buffer.writes(), 2);
    }

    #[tag(integration)]
    #[test]
    fn the_owner_is_found_whatever_the_case_of_its_name() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA), (STASH_NAME, STASH)]);
        let buffer = FakeMoveBufferStore::default();
        let service = service(&saves, &buffer);
        let added = service.add_item(&unchecked("/LYDIA#0"), Language::En);
        assert_eq!(added, Ok(venom_grip("")));
        let stash = service.add_item(
            &unchecked("/modernsharedstashsoftcorev2.D2I#62"),
            Language::En,
        );
        assert_eq!(stash.map(|added| added.file), Ok(file("", STASH_NAME)));
    }

    #[tag(integration)]
    #[test]
    fn the_same_item_is_not_added_twice() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default().with_references(vec![venom_grip("Old")]);
        let added = service(&saves, &buffer).add_item(&unchecked("/Lydia#0"), Language::En);
        assert_eq!(added, Err(BufferError::AlreadyInBuffer));
        assert_eq!(buffer.references(), Some(vec![venom_grip("Old")]));
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn the_last_item_of_a_save_can_be_added() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA), (STASH_NAME, STASH)]);
        let buffer = FakeMoveBufferStore::default();
        // Lydia's last item is her quiver, a miscellaneous item: listed, it is taken
        let service = service_with(MiscItems::Listed, &saves, &buffer);
        let lydia = service.add_item(&unchecked("/Lydia#51"), Language::En);
        assert_eq!(
            lydia.map(|added| (added.place.list, added.name)),
            Ok((ItemList::Character, "Arrows".to_owned()))
        );
        // the last item of the third tab
        let stash = service.add_item(&unchecked(&format!("/{STASH_NAME}#67")), Language::En);
        assert_eq!(
            stash.map(|added| added.place.list),
            Ok(ItemList::StashTab(2))
        );
    }

    #[tag(integration)]
    #[test]
    fn an_item_of_the_mercenary_is_added_by_its_number_after_those_of_the_character() {
        // Lydia's mercenary carries nothing: Venom Grip is copied onto him, in memory
        let lydia = read_d2s(LYDIA).expect("character");
        let grip = &LYDIA[lydia.items[0].byte_range.clone()];
        let with_mercenary_item =
            insert_item(LYDIA, ListKind::Mercenary, grip, lydia.version).expect("grafted");
        let saves = store(&[], &[("Lydia.d2s", &with_mercenary_item)]);
        let buffer = FakeMoveBufferStore::default();
        // Lydia has 52 items of her own
        let added = service(&saves, &buffer).add_item(&unchecked("/Lydia#52"), Language::En);
        let mercenary = read_d2s(&with_mercenary_item).expect("character");
        let expected = ItemReference::new(
            file("", "Lydia.d2s"),
            ItemList::Mercenary,
            &mercenary.merc_items[0],
            &with_mercenary_item,
            "Venom Grip".to_owned(),
        );
        assert_eq!(added, Ok(expected));
    }

    #[tag(integration)]
    #[test]
    fn adding_an_item_of_an_unknown_owner_or_number_is_refused() {
        let files = store(&["Archive"], &[("Lydia.d2s", LYDIA), (STASH_NAME, STASH)]);
        let buffer = FakeMoveBufferStore::default();
        let service = service(&files, &buffer);
        let owner = |folder: &str, name: &str| OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        };
        let refused = [
            (
                "/Nobody#0",
                BufferError::CharacterNotFound(owner("", "Nobody")),
            ),
            // a folder that does not exist holds no save, like for the move
            (
                "Gone/Lydia#0",
                BufferError::CharacterNotFound(owner("Gone", "Lydia")),
            ),
            (
                "Gone/Shared.d2i#0",
                BufferError::StashNotFound(owner("Gone", "Shared.d2i")),
            ),
            (
                "Archive/Lydia#0",
                BufferError::CharacterNotFound(owner("Archive", "Lydia")),
            ),
            (
                "../Lydia#0",
                BufferError::CharacterNotFound(owner("..", "Lydia")),
            ),
            (
                "/Other.d2i#0",
                BufferError::StashNotFound(owner("", "Other.d2i")),
            ),
            ("/Lydia#52", BufferError::NoSuchItem),
            // 197 items in its tabs: 38, 24, 6, 0 and 38, then 91 stacks
            (&format!("/{STASH_NAME}#197"), BufferError::NoSuchItem),
        ];
        for (id, error) in refused {
            assert_eq!(
                service.add_item(&unchecked(id), Language::En),
                Err(error),
                "{id}"
            );
        }
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn an_item_the_move_would_not_take_is_refused_from_the_buffer() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA), (STASH_NAME, STASH)]);
        let buffer = FakeMoveBufferStore::default();
        let service = service(&saves, &buffer);
        // Lydia's item 21 is a potion of her belt; the 106th item of the stash is a stack of
        // its materials tab
        let refused = [
            ("/Lydia#21".to_owned(), RefusedSource::Mode(Mode::Belt)),
            (format!("/{STASH_NAME}#106"), RefusedSource::MaterialsTab),
        ];
        for (id, source) in refused {
            assert_eq!(
                service.add_item(&unchecked(&id), Language::En),
                Err(BufferError::SourceNotAllowed(source)),
                "{id}"
            );
        }
        assert_eq!(buffer.writes(), 0);
    }

    /// Lydia's save, the potion of her belt (item 21) moved to a free cell of her personal
    /// stash: it keeps its number.
    fn lydia_with_a_potion_in_the_stash() -> Vec<u8> {
        let potion = read_d2s(LYDIA).expect("character").items[21]
            .byte_range
            .clone();
        let placement = Placement::Stored {
            page: StoragePage::Stash,
            x: 5,
            y: 5,
        };
        move_item(LYDIA, ListKind::Character, potion, placement).expect("moved")
    }

    /// Lydia's hidden items that the move takes, complete (with a game identifier): her key
    /// (item 8), her Tome of Town Portal (item 33) and her quiver, equipped (item 51).
    const LYDIA_HIDDEN: [&str; 3] = ["/Lydia#8", "/Lydia#33", "/Lydia#51"];

    #[tag(integration)]
    #[test]
    fn a_hidden_item_is_refused_from_the_buffer() {
        let lydia = lydia_with_a_potion_in_the_stash();
        let saves = store(&[], &[("Lydia.d2s", &lydia)]);
        let buffer = FakeMoveBufferStore::default();
        for id in LYDIA_HIDDEN {
            assert_eq!(
                service(&saves, &buffer).add_item(&unchecked(id), Language::En),
                Err(BufferError::HiddenItemNotBufferable),
                "{id}"
            );
        }
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn an_item_of_a_base_unknown_to_the_kind_of_game_is_not_found() {
        // the reference stash under the name of the Expansion: its Crafted Sunder Charm (47,
        // `cs2`) is of a base of Reign of the Warlock only, ignored by the scan
        let saves = store(&[], &[("SharedStashSoftCoreV2.d2i", STASH)]);
        let buffer = FakeMoveBufferStore::default();
        let expansion = BufferService {
            mode: GameMode::new(GameKind::Expansion, false),
            ..service(&saves, &buffer)
        };
        assert_eq!(
            expansion.add_item(&unchecked("/SharedStashSoftCoreV2.d2i#47"), Language::En),
            Err(BufferError::NoSuchItem)
        );
        assert!(
            expansion
                .add_item(&unchecked("/SharedStashSoftCoreV2.d2i#46"), Language::En)
                .is_ok()
        );
    }

    /// Classic, hardcore (not supported): a short staff with a game identifier (6), after the
    /// belt and the scrolls.
    const CLASSIC_HC: &[u8] = include_bytes!("../../../../testdata/saves/TestClassicHC.d2s");
    /// Offset of the game version in a save of version 104 or later.
    const GAME_VERSION_OFFSET: usize = 248;

    /// [`CLASSIC_HC`] made a character of Reign of the Warlock, hardcore (game version 3):
    /// the short staff (6) and its game identifier included.
    fn warlock_hc() -> Vec<u8> {
        let mut warlock = CLASSIC_HC.to_vec();
        warlock[GAME_VERSION_OFFSET] = 3;
        warlock
    }

    /// [`warlock_hc`], dead: the flag 0x08 of the character flags (offset 20).
    fn dead_warlock_hc() -> Vec<u8> {
        let mut dead = warlock_hc();
        dead[20] |= 0x08;
        dead
    }

    /// The buffer of Reign of the Warlock hardcore over `saves`.
    fn warlock_hardcore<'a>(
        saves: &'a FakeStore,
        buffer: &'a FakeMoveBufferStore,
    ) -> BufferService<'a> {
        BufferService {
            mode: GameMode::new(GameKind::Warlock, true),
            ..service(saves, buffer)
        }
    }

    #[tag(integration)]
    #[test]
    fn an_item_of_a_dead_hardcore_character_is_refused_from_the_buffer_and_logged() {
        let dead = dead_warlock_hc();
        let saves = store(&[], &[("Hardcore.d2s", &dead)]);
        let buffer = FakeMoveBufferStore::default();
        // checked before the item, which the save may not have
        for id in ["/Hardcore#6", "/Hardcore#99"] {
            let (added, logs) = captured(|| {
                warlock_hardcore(&saves, &buffer).add_item(&unchecked(id), Language::En)
            });
            assert_eq!(
                added,
                Err(BufferError::DeadHardcoreCharacter(OwnerId {
                    folder: String::new(),
                    name: "Hardcore".to_owned(),
                })),
                "{id}"
            );
            assert_eq!(
                logs,
                [(
                    Level::INFO,
                    format!(
                        "Buffer addition refused (DEAD_HARDCORE_CHARACTER): {}: /Hardcore is a \
                         dead hardcore character",
                        id.trim_start_matches('/')
                    )
                )]
            );
        }
        // the save of another mode than the buffer holds no item for it, dead or not
        assert_eq!(
            service(&saves, &buffer).add_item(&unchecked("/Hardcore#6"), Language::En),
            Err(BufferError::NoSuchItem)
        );
        assert_eq!(buffer.writes(), 0);
        // alive, the same item goes into the buffer of its mode
        let alive = warlock_hc();
        let alive = store(&[], &[("Hardcore.d2s", &alive)]);
        assert!(
            warlock_hardcore(&alive, &buffer)
                .add_item(&unchecked("/Hardcore#6"), Language::En)
                .is_ok()
        );
    }

    #[tag(integration)]
    #[test]
    fn an_item_of_a_classic_character_is_not_found_whatever_the_mode_of_the_buffer() {
        let saves = store(&[], &[("TestClassicHC.d2s", CLASSIC_HC)]);
        let buffer = FakeMoveBufferStore::default();
        for mode in GameMode::ALL {
            let service = BufferService {
                mode,
                ..service(&saves, &buffer)
            };
            assert_eq!(
                service.add_item(&unchecked("/TestClassicHC#6"), Language::En),
                Err(BufferError::CharacterNotFound(OwnerId {
                    folder: String::new(),
                    name: "TestClassicHC".to_owned(),
                })),
                "{mode}"
            );
        }
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn a_classic_character_is_not_searched_for_the_item_of_a_reference() {
        let saves = store(&[], &[("TestClassicHC.d2s", CLASSIC_HC)]);
        let staff = reference(
            file("", "TestClassicHC.d2s"),
            CLASSIC_HC,
            ItemList::Character,
            6,
            "Short Staff",
        );
        for mode in GameMode::ALL {
            let buffer =
                FakeMoveBufferStore::default().with_references_of(mode, vec![staff.clone()]);
            let service = BufferService {
                mode,
                ..service(&saves, &buffer)
            };
            let listing = service.list(Language::En, &ItemKeys::default());
            assert_eq!(listing.entries, [], "{mode}");
            assert_eq!(
                listing.removed,
                [RemovedReference {
                    name: "Short Staff".to_owned(),
                    reason: RemovalReason::Missing,
                }],
                "{mode}"
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn a_compact_item_is_refused_from_the_buffer_whatever_the_settings() {
        // the potion moved to her personal stash, compact: without game identifier
        let lydia = lydia_with_a_potion_in_the_stash();
        assert_eq!(
            read_d2s(&lydia).expect("character").items[21].identifier,
            None
        );
        let saves = store(&[], &[("Lydia.d2s", &lydia)]);
        let buffer = FakeMoveBufferStore::default();
        for misc_items in [MiscItems::Hidden, MiscItems::Listed] {
            assert_eq!(
                service_with(misc_items, &saves, &buffer)
                    .add_item(&unchecked("/Lydia#21"), Language::En),
                Err(BufferError::CompactItemNotBufferable),
                "{misc_items:?}"
            );
        }
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn with_the_misc_items_listed_a_hidden_item_goes_into_the_buffer() {
        let lydia = lydia_with_a_potion_in_the_stash();
        let saves = store(&[], &[("Lydia.d2s", &lydia)]);
        let buffer = FakeMoveBufferStore::default();
        let listed = service_with(MiscItems::Listed, &saves, &buffer);
        for id in LYDIA_HIDDEN {
            assert!(
                listed.add_item(&unchecked(id), Language::En).is_ok(),
                "{id}"
            );
        }
        assert_eq!(buffer.references().map(|added| added.len()), Some(3));
    }

    #[tag(integration)]
    #[test]
    fn a_hidden_item_added_while_listed_stays_in_the_buffer_once_hidden() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default();
        let tome = service_with(MiscItems::Listed, &saves, &buffer)
            .add_item(&unchecked("/Lydia#33"), Language::En)
            .expect("added");

        let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());

        assert_eq!(
            listing
                .entries
                .iter()
                .map(|entry| (
                    &entry.reference,
                    entry.item.id.to_string(),
                    entry.item.location
                ))
                .collect::<Vec<_>>(),
            [(&tome, "/Lydia#33".to_owned(), Location::Inventory)]
        );
        assert_eq!(listing.removed, []);
        assert_eq!(listing.entries[0].item.item.code, "tbk");
    }

    #[tag(integration)]
    #[test]
    fn an_unreadable_folder_or_save_or_an_invalid_save_is_refused() {
        let files = FakeStore::new(&[], &[])
            .with_file("Locked.d2s", Err("locked"), 0)
            .with_file("Broken.d2s", Ok(b"not a save".to_vec()), 0);
        let buffer = FakeMoveBufferStore::default();
        let readable = service(&files, &buffer);
        assert_eq!(
            readable.add_item(&unchecked("/Locked#0"), Language::En),
            Err(BufferError::Store(SaveStoreError::Unreadable {
                file: saves("Locked.d2s"),
                reason: "locked".to_owned(),
            }))
        );
        assert_eq!(
            readable.add_item(&unchecked("/Broken#0"), Language::En),
            Err(BufferError::Format(
                read_d2s(b"not a save").expect_err("not a save")
            ))
        );
        let unlistable = FakeStore::new(&[], &[]).with_unlistable("");
        let unlistable = service(&unlistable, &buffer);
        for id in ["/Lydia#0", "/Stash.d2i#0"] {
            assert!(
                matches!(
                    unlistable.add_item(&unchecked(id), Language::En),
                    Err(BufferError::Store(SaveStoreError::Unlistable { .. }))
                ),
                "{id}"
            );
        }
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn an_unreadable_buffer_is_logged_and_the_addition_starts_it_again() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default().unreadable("broken");
        let (added, logs) =
            captured(|| service(&saves, &buffer).add_item(&unchecked("/Lydia#0"), Language::En));
        assert_eq!(added, Ok(venom_grip("")));
        assert_eq!(
            logs,
            [
                (
                    Level::WARN,
                    "The move buffer cannot be read, it starts empty: broken".to_owned()
                ),
                (
                    Level::INFO,
                    "Item added to the buffer: Venom Grip, Lydia/stash".to_owned()
                )
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn an_addition_that_cannot_be_written_is_refused() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default().unwritable();
        let added = service(&saves, &buffer).add_item(&unchecked("/Lydia#0"), Language::En);
        assert_eq!(added, Err(BufferError::Unwritable("disk full".to_owned())));
        assert_eq!(buffer.references(), None);
    }

    #[tag(integration)]
    #[test]
    fn an_item_whose_number_now_holds_another_item_is_refused_as_changed() {
        // Venom Grip, Lydia's item 0, left her save since the scan: her item 1 is now the 0th
        let saves = store(&[], &[("Lydia.d2s", &lydia_without(0))]);
        let buffer = FakeMoveBufferStore::default();
        let added = service(&saves, &buffer)
            .add_item(&seen_as("/Lydia#0", lydia_identifier(0)), Language::En);
        assert_eq!(added, Err(BufferError::ItemChanged));
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn a_changed_item_is_refused_as_changed_before_being_refused_for_what_it_is() {
        // the scan saw Venom Grip at each number; found there now: a potion of the belt, a
        // tome hidden by the settings, and the potion once compact in the personal stash
        let compact = lydia_with_a_potion_in_the_stash();
        let grip = lydia_identifier(0);
        let buffer = FakeMoveBufferStore::default();
        for (save, number) in [(LYDIA, 21), (LYDIA, 33), (compact.as_slice(), 21)] {
            let saves = store(&[], &[("Lydia.d2s", save)]);
            let id = format!("/Lydia#{number}");
            assert_eq!(
                service(&saves, &buffer).add_item(&seen_as(&id, grip), Language::En),
                Err(BufferError::ItemChanged),
                "{id}"
            );
        }
        assert_eq!(buffer.writes(), 0);
    }

    // ------------------------------------------------------------- add_items

    #[tag(integration)]
    #[test]
    fn several_items_are_added_in_order_each_with_its_outcome_and_the_buffer_written_once() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA), (STASH_NAME, STASH)]);
        let buffer = FakeMoveBufferStore::default().with_references(vec![sacred_charge("")]);
        let items = [
            unchecked("/Lydia#0"),
            unchecked("/Nobody#0"),
            unchecked(&format!("/{STASH_NAME}#62")),
            unchecked("/Lydia#33"),
            unchecked("/Lydia#0"),
            unchecked("/Lydia#21"),
        ];
        let outcomes = service(&saves, &buffer).add_items(&items, Language::En);
        assert_eq!(
            outcomes,
            Ok(vec![
                BulkOutcome::Added(venom_grip("")),
                BulkOutcome::Refused(BufferError::CharacterNotFound(OwnerId {
                    folder: String::new(),
                    name: "Nobody".to_owned(),
                })),
                BulkOutcome::AlreadyInBuffer,
                BulkOutcome::Refused(BufferError::HiddenItemNotBufferable),
                BulkOutcome::AlreadyInBuffer,
                BulkOutcome::Refused(BufferError::SourceNotAllowed(RefusedSource::Mode(
                    Mode::Belt
                ))),
            ])
        );
        assert_eq!(
            buffer.references(),
            Some(vec![sacred_charge(""), venom_grip("")])
        );
        assert_eq!(buffer.writes(), 1);
    }

    #[tag(integration)]
    #[test]
    fn each_item_added_or_refused_is_logged_in_order_named_in_english() {
        let saves = store(
            &["Archive"],
            &[("Archive/Lydia.d2s", LYDIA), (STASH_NAME, STASH)],
        );
        let buffer = FakeMoveBufferStore::default();
        let items = [
            unchecked("Archive/Lydia#0"),
            unchecked("Archive/Lydia#0"),
            unchecked(&format!("/{STASH_NAME}#62")),
            unchecked("Archive/Lydia#21"),
        ];
        let (outcomes, logs) =
            captured(|| service(&saves, &buffer).add_items(&items, Language::Fr));
        assert_eq!(outcomes.map(|outcomes| outcomes.len()), Ok(4));
        let info = |line: &str| (Level::INFO, line.to_owned());
        assert_eq!(
            logs,
            [
                info("Item added to the buffer: Venom Grip, Archive/Lydia/stash"),
                info(
                    "Buffer addition refused (ALREADY_IN_BUFFER): Archive/Lydia#0: the item is \
                     already in the buffer"
                ),
                info(&format!(
                    "Item added to the buffer: Bul-Kathos' Sacred Charge, {STASH_NAME}/tab 3"
                )),
                info(
                    "Buffer addition refused (SOURCE_NOT_ALLOWED): Archive/Lydia#21: the item \
                     cannot be moved from where it lies: Mode(Belt)"
                ),
            ]
        );
    }

    #[tag(integration)]
    #[test]
    fn an_item_whose_save_cannot_be_read_is_logged_as_a_failure() {
        let files = FakeStore::new(&[], &[]).with_file("Locked.d2s", Err("locked"), 0);
        let buffer = FakeMoveBufferStore::default();
        let (outcome, logs) =
            captured(|| service(&files, &buffer).add_item(&unchecked("/Locked#0"), Language::En));
        assert!(outcome.is_err());
        assert_eq!(
            logs,
            [(
                Level::WARN,
                format!(
                    "Buffer addition failed (IO_ERROR): Locked#0: the saves could not be read: \
                     cannot read the file {}: locked",
                    saves("Locked.d2s").display()
                )
            )]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_changed_item_of_several_is_refused_as_changed_without_stopping_the_others() {
        // Lydia's item 1 left her save since the scan: her item 2 is now the 1st
        let saves = store(&[], &[("Lydia.d2s", &lydia_without(1))]);
        let buffer = FakeMoveBufferStore::default();
        let items = [
            seen_as("/Lydia#0", lydia_identifier(0)),
            seen_as("/Lydia#1", lydia_identifier(1)),
        ];
        let outcomes = service(&saves, &buffer).add_items(&items, Language::En);
        assert_eq!(
            outcomes,
            Ok(vec![
                BulkOutcome::Added(venom_grip("")),
                BulkOutcome::Refused(BufferError::ItemChanged),
            ])
        );
        assert_eq!(buffer.references(), Some(vec![venom_grip("")]));
    }

    #[tag(integration)]
    #[test]
    fn several_items_none_of_them_added_leave_the_buffer_unwritten() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default().with_references(vec![venom_grip("")]);
        let items = [unchecked("/Lydia#0"), unchecked("/Lydia#21")];
        let outcomes = service(&saves, &buffer).add_items(&items, Language::En);
        assert_eq!(
            outcomes,
            Ok(vec![
                BulkOutcome::AlreadyInBuffer,
                BulkOutcome::Refused(BufferError::SourceNotAllowed(RefusedSource::Mode(
                    Mode::Belt
                ))),
            ])
        );
        assert_eq!(buffer.writes(), 0);
        assert_eq!(
            service(&saves, &buffer).add_items(&[], Language::En),
            Ok(vec![])
        );
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn several_items_on_an_unreadable_buffer_start_it_again_with_one_warning() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default().unreadable("broken");
        let items = [unchecked("/Lydia#0"), unchecked("/Lydia#1")];
        let (outcomes, logs) =
            captured(|| service(&saves, &buffer).add_items(&items, Language::En));
        assert!(
            matches!(
                outcomes.as_deref(),
                Ok([BulkOutcome::Added(_), BulkOutcome::Added(_)])
            ),
            "{outcomes:?}"
        );
        assert_eq!(buffer.references().map(|added| added.len()), Some(2));
        let warnings: Vec<_> = logs
            .into_iter()
            .filter(|(level, _)| *level == Level::WARN)
            .collect();
        assert_eq!(
            warnings,
            [(
                Level::WARN,
                "The move buffer cannot be read, it starts empty: broken".to_owned()
            )]
        );
    }

    #[tag(integration)]
    #[test]
    fn several_items_that_cannot_be_written_fail_the_whole_call() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default().unwritable();
        let items = [unchecked("/Lydia#0"), unchecked("/Lydia#1")];
        let outcomes = service(&saves, &buffer).add_items(&items, Language::En);
        assert_eq!(
            outcomes,
            Err(BufferError::Unwritable("disk full".to_owned()))
        );
        assert_eq!(buffer.references(), None);
    }

    // ------------------------------------------------------------------ list

    #[tag(integration)]
    #[test]
    fn references_found_in_their_file_are_listed_and_the_buffer_is_not_rewritten() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA), ("ModernStash.d2i", STASH)]);
        let charge = sacred_charge("");
        let charge = ItemReference {
            file: file("", "ModernStash.d2i"),
            ..charge
        };
        let buffer =
            FakeMoveBufferStore::default().with_references(vec![venom_grip(""), charge.clone()]);
        let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());
        assert_eq!(
            listing,
            BufferListing {
                entries: vec![
                    entry_in(
                        &venom_grip(""),
                        file("", "Lydia.d2s"),
                        venom_grip_listed(""),
                    ),
                    entry_in(
                        &charge,
                        file("", "ModernStash.d2i"),
                        sacred_charge_listed("", "ModernStash.d2i"),
                    ),
                ],
                removed: Vec::new(),
                unverified: Vec::new(),
            }
        );
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn an_item_found_again_is_named_by_the_keys_of_the_scan() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default().with_references(vec![venom_grip("")]);
        // Venom Grip's identifier is held by another item of the scan
        let lydia = OwnerId {
            folder: String::new(),
            name: "Lydia".to_owned(),
        };
        let identifier = identifier(&item_id("/Lydia#0"));
        let keys = ItemKeys::of(&[
            (lydia.clone(), vec![identifier]),
            (
                OwnerId {
                    folder: "Archive".to_owned(),
                    name: "Lydia".to_owned(),
                },
                vec![identifier],
            ),
        ]);

        let listing = service(&saves, &buffer).list(Language::En, &keys);

        let duplicate = ItemKey::Duplicate {
            owner: lydia,
            identifier: identifier.expect("a complete item"),
        };
        assert_eq!(listing.entries[0].item.key, duplicate);
        assert!(listing.entries[0].item.duplicate_id);
        assert_eq!(listing.item_ids(), [duplicate.to_string()].into());
    }

    #[tag(integration)]
    #[test]
    fn an_item_whose_identifier_its_own_save_holds_twice_is_named_by_its_number() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default().with_references(vec![venom_grip("")]);
        let lydia = OwnerId {
            folder: String::new(),
            name: "Lydia".to_owned(),
        };
        // Venom Grip's identifier held a second time by Lydia
        let identifier = identifier(&item_id("/Lydia#0"));
        let keys = ItemKeys::of(&[(lydia, vec![identifier, identifier])]);

        let listing = service(&saves, &buffer).list(Language::En, &keys);

        let item = &listing.entries[0].item;
        assert_eq!(
            (item.key.to_string(), item.duplicate_id),
            ("/Lydia#0".to_owned(), true)
        );
    }

    #[tag(integration)]
    #[test]
    fn an_item_found_again_is_described_as_the_scan_describes_it_in_the_language_given() {
        // two items whose description depends on the level: M'avina's Embrace on Lydia,
        // described at her level, and a Harlequin Crest of the shared stash, at that of a stash
        let embrace = reference(
            file("", "Lydia.d2s"),
            LYDIA,
            ItemList::Character,
            13,
            "M'avina's Embrace",
        );
        let crest = reference(
            file("", STASH_NAME),
            STASH,
            ItemList::StashTab(0),
            23,
            "Harlequin Crest",
        );
        let saves = store(&[], &[("Lydia.d2s", LYDIA), (STASH_NAME, STASH)]);
        let buffer = FakeMoveBufferStore::default().with_references(vec![embrace, crest]);

        let entries = service(&saves, &buffer)
            .list(Language::Fr, &ItemKeys::default())
            .entries;

        let described: Vec<&DescribedItem> = entries.iter().map(|entry| &entry.item.item).collect();
        let number = |index: usize| entries[index].item.id.number;
        assert_eq!(
            described,
            [
                &scanned(LYDIA, "Lydia.d2s", number(0), Language::Fr),
                &scanned(STASH, STASH_NAME, number(1), Language::Fr),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_empty_or_absent_buffer_lists_nothing() {
        let saves = store(&[], &[]);
        let buffer = FakeMoveBufferStore::default();
        assert_eq!(
            service(&saves, &buffer).list(Language::En, &ItemKeys::default()),
            BufferListing::default()
        );
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn a_reference_is_found_again_in_the_file_of_the_same_name_of_another_folder() {
        let saves = store(
            &["Archive"],
            &[("Archive/Lydia.d2s", LYDIA), (STASH_NAME, STASH)],
        );
        let buffer = FakeMoveBufferStore::default()
            .with_references(vec![venom_grip(""), sacred_charge("Archive")]);
        let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());
        assert_eq!(
            listing.entries,
            [
                entry_in(
                    &venom_grip(""),
                    file("Archive", "Lydia.d2s"),
                    venom_grip_listed("Archive"),
                ),
                entry_in(
                    &sacred_charge("Archive"),
                    file("", STASH_NAME),
                    sacred_charge_listed("", STASH_NAME),
                ),
            ]
        );
        assert_eq!(listing.removed, []);
        assert_eq!(buffer.writes(), 0);
    }

    /// What became of a reference to Venom Grip kept in `folder`, whose hash no longer matches
    /// the item, among the saves `saves`: the file named by its removal.
    fn modified_in(saves: &FakeStore, folder: &str) -> Vec<RemovedReference> {
        let mut changed = venom_grip(folder);
        changed.hash ^= 1;
        let buffer = FakeMoveBufferStore::default().with_references(vec![changed]);
        service(saves, &buffer)
            .list(Language::En, &ItemKeys::default())
            .removed
    }

    fn modified(folder: &str) -> Vec<RemovedReference> {
        vec![RemovedReference {
            name: "Venom Grip".to_owned(),
            reason: RemovalReason::Modified {
                file: file(folder, "Lydia.d2s"),
            },
        }]
    }

    #[tag(integration)]
    #[test]
    fn the_file_of_the_reference_is_searched_first_then_the_root_then_the_archive_folders_by_name()
    {
        let archives = store(
            &["b", "A"],
            &[("b/Lydia.d2s", LYDIA), ("A/Lydia.d2s", LYDIA)],
        );
        assert_eq!(modified_in(&archives, "b"), modified("b"));
        assert_eq!(modified_in(&archives, "Gone"), modified("A"));
        let with_root = store(
            &["b", "A"],
            &[
                ("b/Lydia.d2s", LYDIA),
                ("A/Lydia.d2s", LYDIA),
                ("Lydia.d2s", LYDIA),
            ],
        );
        assert_eq!(modified_in(&with_root, "Gone"), modified(""));
        assert_eq!(modified_in(&with_root, "A"), modified("A"));
    }

    #[tag(integration)]
    #[test]
    fn an_archive_folder_with_a_ligature_is_searched_as_its_two_letters() {
        let archives = store(
            &["Zed", "Œuf"],
            &[("Zed/Lydia.d2s", LYDIA), ("Œuf/Lydia.d2s", LYDIA)],
        );
        assert_eq!(modified_in(&archives, "Gone"), modified("Œuf"));
    }

    #[tag(integration)]
    #[test]
    fn a_shared_stash_of_an_archive_folder_is_not_searched() {
        // the game only keeps shared stashes in the saves folder
        let saves = store(&["Archive"], &[(&format!("Archive/{STASH_NAME}"), STASH)]);
        for folder in ["Archive", ""] {
            let buffer =
                FakeMoveBufferStore::default().with_references(vec![sacred_charge(folder)]);
            let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());
            assert_eq!(
                listing.removed,
                [RemovedReference {
                    name: "Bul-Kathos' Sacred Charge".to_owned(),
                    reason: RemovalReason::Missing,
                }],
                "{folder}"
            );
        }
    }

    #[tag(integration)]
    #[test]
    fn a_folder_that_is_not_an_archive_folder_is_not_searched() {
        let saves = store(
            &[".git", "Old.d2s"],
            &[(".git/Lydia.d2s", LYDIA), ("Old.d2s/Lydia.d2s", LYDIA)],
        );
        let buffer = FakeMoveBufferStore::default().with_references(vec![venom_grip("")]);
        let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());
        assert_eq!(
            listing.removed,
            [RemovedReference {
                name: "Venom Grip".to_owned(),
                reason: RemovalReason::Missing,
            }]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_reference_whose_item_is_nowhere_is_removed_with_its_name_and_the_buffer_rewritten() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let mut unknown = venom_grip("");
        unknown.identifier = unknown.identifier.map(|identifier| !identifier);
        unknown.name = "Lost Shako".to_owned();
        let stash_gone = sacred_charge("");
        let buffer = FakeMoveBufferStore::default().with_references(vec![
            unknown,
            venom_grip(""),
            stash_gone,
        ]);
        let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());
        assert_eq!(
            listing,
            BufferListing {
                entries: vec![entry_in(
                    &venom_grip(""),
                    file("", "Lydia.d2s"),
                    venom_grip_listed(""),
                )],
                removed: vec![
                    RemovedReference {
                        name: "Lost Shako".to_owned(),
                        reason: RemovalReason::Missing,
                    },
                    RemovedReference {
                        name: "Bul-Kathos' Sacred Charge".to_owned(),
                        reason: RemovalReason::Missing,
                    },
                ],
                unverified: Vec::new(),
            }
        );
        assert_eq!(buffer.references(), Some(vec![venom_grip("")]));
        assert_eq!(buffer.writes(), 1);
    }

    #[tag(integration)]
    #[test]
    fn a_reference_whose_item_was_modified_is_removed_naming_its_file() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let mut changed = venom_grip("");
        changed.hash ^= 1;
        let buffer = FakeMoveBufferStore::default().with_references(vec![changed]);
        let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());
        assert_eq!(
            listing,
            BufferListing {
                entries: Vec::new(),
                removed: modified(""),
                unverified: Vec::new(),
            }
        );
        assert_eq!(buffer.references(), Some(Vec::new()));
    }

    #[tag(integration)]
    #[test]
    fn a_listing_whose_buffer_cannot_be_rewritten_is_given_and_the_failure_logged() {
        let saves = store(&[], &[]);
        let buffer = FakeMoveBufferStore::default()
            .with_references(vec![venom_grip("")])
            .unwritable();
        let (listing, logs) =
            captured(|| service(&saves, &buffer).list(Language::En, &ItemKeys::default()));
        assert_eq!(listing.removed.len(), 1);
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Cannot write the move buffer: disk full".to_owned()
            )]
        );
    }

    #[tag(integration)]
    #[test]
    fn an_unreadable_buffer_is_logged_and_lists_nothing() {
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let buffer = FakeMoveBufferStore::default().unreadable("broken");
        let (listing, logs) =
            captured(|| service(&saves, &buffer).list(Language::En, &ItemKeys::default()));
        assert_eq!(listing, BufferListing::default());
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The move buffer cannot be read, it starts empty: broken".to_owned()
            )]
        );
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn identical_items_without_identifier_are_found_in_their_list() {
        // Lydia's items 27 to 29 are full rejuvenation potions, compact (no identifier)
        let saves = store(&[], &[("Lydia.d2s", LYDIA)]);
        let potion = reference(
            file("", "Lydia.d2s"),
            LYDIA,
            ItemList::Character,
            28,
            "Full Rejuvenation Potion",
        );
        assert_eq!(potion.identifier, None);
        let buffer = FakeMoveBufferStore::default().with_references(vec![potion.clone()]);
        let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());
        // a potion of the belt is listed by its place in the belt
        let in_the_belt = listed(
            "/Lydia#28",
            Location::Belt,
            (11, 0),
            // the scan does not list a potion: described as Lydia's items are
            ItemDescriber::game(GameKind::Warlock).describe_item(
                &read_d2s(LYDIA).expect("character").items[28],
                i32::from(read_d2s(LYDIA).expect("character").level),
                Language::En,
            ),
        );
        assert_eq!(
            listing.entries,
            [entry_in(&potion, file("", "Lydia.d2s"), in_the_belt)]
        );
    }

    /// What the listing of a buffer holding Venom Grip (kept in the root) and a lost item
    /// gives among `saves`, and what the buffer holds afterwards.
    fn listed_with_a_lost_item(saves: &FakeStore) -> (BufferListing, Option<Vec<ItemReference>>) {
        let mut lost = venom_grip("Gone");
        lost.identifier = lost.identifier.map(|identifier| !identifier);
        lost.file.name = "Nobody.d2s".to_owned();
        let buffer = FakeMoveBufferStore::default().with_references(vec![venom_grip(""), lost]);
        let listing = service(saves, &buffer).list(Language::En, &ItemKeys::default());
        (listing, buffer.references())
    }

    fn unverified(folder: &str, name: &str) -> Vec<UnverifiedReference> {
        vec![UnverifiedReference {
            reference: venom_grip(""),
            file: file(folder, name),
        }]
    }

    #[tag(integration)]
    #[test]
    fn a_reference_whose_candidate_file_cannot_be_read_is_kept_unverified() {
        let saves = FakeStore::new(&[], &["Archive"])
            .with_file("Lydia.d2s", Err("locked"), 0)
            .with_file("Archive/Lydia.d2s", Ok(LYDIA.to_vec()), 0);
        let (listing, kept) = listed_with_a_lost_item(&saves);
        assert_eq!(listing.entries, []);
        assert_eq!(listing.removed.len(), 1);
        assert_eq!(listing.unverified, unverified("", "Lydia.d2s"));
        assert_eq!(kept, Some(vec![venom_grip("")]));
    }

    #[tag(integration)]
    #[test]
    fn a_reference_whose_candidate_save_is_invalid_or_read_in_part_is_kept_unverified() {
        let truncated = &LYDIA[..LYDIA.len() - 40];
        assert!(read_d2s(truncated).expect("character").item_error.is_some());
        for content in [b"not a save".as_slice(), truncated] {
            let saves = FakeStore::new(&[], &["Archive"])
                .with_file("Archive/Lydia.d2s", Ok(content.to_vec()), 0)
                .with_file("Lydia.d2s", Ok(LYDIA.to_vec()), 0);
            let mut moved = venom_grip("Archive");
            moved.hash ^= 1;
            let buffer = FakeMoveBufferStore::default().with_references(vec![moved.clone()]);
            let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());
            assert_eq!(
                listing.unverified,
                [UnverifiedReference {
                    reference: moved,
                    file: file("Archive", "Lydia.d2s"),
                }]
            );
            assert_eq!((listing.entries.len(), listing.removed.len()), (0, 0));
            assert_eq!(buffer.writes(), 0);
        }
    }

    #[tag(integration)]
    #[test]
    fn a_reference_whose_shared_stash_has_a_tab_read_in_part_is_kept_unverified() {
        // cut in the middle of the jewels of the fifth tab
        let truncated = &STASH[..read_d2i(STASH)[4].byte_range.start + 200];
        assert!(read_d2i(truncated).iter().any(|tab| tab.error.is_some()));
        let saves = store(&[], &[(STASH_NAME, truncated)]);
        let buffer = FakeMoveBufferStore::default().with_references(vec![sacred_charge("")]);
        let listing = service(&saves, &buffer).list(Language::En, &ItemKeys::default());
        assert_eq!(
            listing.unverified,
            [UnverifiedReference {
                reference: sacred_charge(""),
                file: file("", STASH_NAME),
            }]
        );
    }

    #[tag(integration)]
    #[test]
    fn a_candidate_after_the_file_that_holds_the_item_is_not_read() {
        let saves = FakeStore::new(&[], &["Archive"])
            .with_file("Lydia.d2s", Ok(LYDIA.to_vec()), 0)
            .with_file("Archive/Lydia.d2s", Err("locked"), 0);
        let (listing, _) = listed_with_a_lost_item(&saves);
        assert_eq!(
            listing.entries,
            [entry_in(
                &venom_grip(""),
                file("", "Lydia.d2s"),
                venom_grip_listed(""),
            )]
        );
        assert_eq!(listing.unverified, []);
    }

    // ------------------------------------------------------------------ remove, clear

    #[tag(integration)]
    #[test]
    fn a_reference_is_removed_from_the_buffer() {
        let saves = store(&[], &[]);
        let buffer =
            FakeMoveBufferStore::default().with_references(vec![venom_grip(""), sacred_charge("")]);
        assert_eq!(service(&saves, &buffer).remove(&venom_grip("")), Ok(()));
        assert_eq!(buffer.references(), Some(vec![sacred_charge("")]));
    }

    #[tag(integration)]
    #[test]
    fn a_reference_is_removed_whatever_the_name_it_is_given() {
        // the API names a reference without the name of its item
        let saves = store(&[], &[]);
        let buffer =
            FakeMoveBufferStore::default().with_references(vec![venom_grip(""), sacred_charge("")]);
        let mut unnamed = sacred_charge("");
        unnamed.name = String::new();
        assert_eq!(service(&saves, &buffer).remove(&unnamed), Ok(()));
        assert_eq!(buffer.references(), Some(vec![venom_grip("")]));
    }

    #[tag(integration)]
    #[test]
    fn removing_a_reference_that_is_not_in_the_buffer_is_refused() {
        let saves = store(&[], &[]);
        let buffer = FakeMoveBufferStore::default().with_references(vec![sacred_charge("")]);
        assert_eq!(
            service(&saves, &buffer).remove(&venom_grip("")),
            Err(BufferError::NotInBuffer)
        );
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn a_reference_of_another_place_identifier_or_hash_is_not_removed() {
        let saves = store(&[], &[]);
        let buffer = FakeMoveBufferStore::default().with_references(vec![venom_grip("")]);
        let mut elsewhere = venom_grip("");
        elsewhere.place.byte_range.end += 1;
        let mut other_identifier = venom_grip("");
        other_identifier.identifier = None;
        let mut other_hash = venom_grip("");
        other_hash.hash ^= 1;
        for other in [elsewhere, other_identifier, other_hash] {
            assert_eq!(
                service(&saves, &buffer).remove(&other),
                Err(BufferError::NotInBuffer),
                "{other:?}"
            );
        }
        assert_eq!(buffer.writes(), 0);
    }

    #[tag(integration)]
    #[test]
    fn a_removal_that_cannot_be_written_is_refused() {
        let saves = store(&[], &[]);
        let buffer = FakeMoveBufferStore::default()
            .with_references(vec![venom_grip("")])
            .unwritable();
        assert_eq!(
            service(&saves, &buffer).remove(&venom_grip("")),
            Err(BufferError::Unwritable("disk full".to_owned()))
        );
    }

    #[tag(unit)]
    #[test]
    fn every_error_has_an_english_text_for_the_logs() {
        let owner = |folder: &str, name: &str| OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        };
        let texts = [
            (
                BufferError::Store(SaveStoreError::Unreadable {
                    file: saves("Lydia.d2s"),
                    reason: "locked".to_owned(),
                }),
                "the saves could not be read",
            ),
            (
                BufferError::Format(ReadError::InvalidHuffmanCode),
                "the save cannot be read",
            ),
            (BufferError::NoSuchItem, "no such item in the save"),
            (
                BufferError::ItemChanged,
                "the item changed since the last scan",
            ),
            (
                BufferError::AlreadyInBuffer,
                "the item is already in the buffer",
            ),
            (
                BufferError::NotInBuffer,
                "the reference is not in the buffer",
            ),
            (
                BufferError::Unwritable("disk full".to_owned()),
                "the buffer cannot be written: disk full",
            ),
            (
                BufferError::CharacterNotFound(owner("Archive", "Lydia")),
                "no save of the character Archive/Lydia",
            ),
            (
                BufferError::StashNotFound(owner("", "Shared.d2i")),
                "no shared stash /Shared.d2i",
            ),
            (
                BufferError::SourceNotAllowed(RefusedSource::Corpse),
                "the item cannot be moved from where it lies: Corpse",
            ),
            (
                BufferError::HiddenItemNotBufferable,
                "a hidden item does not go into the buffer",
            ),
            (
                BufferError::DeadHardcoreCharacter(owner("Archive", "Azula")),
                "Archive/Azula is a dead hardcore character",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text, "{error:?}");
        }
        // the cause of a failure is kept for the logs
        let store = BufferError::Store(SaveStoreError::Unreadable {
            file: saves("Lydia.d2s"),
            reason: "locked".to_owned(),
        });
        assert_eq!(
            ErrorChain(&store).to_string(),
            format!(
                "the saves could not be read: cannot read the file {}: locked",
                saves("Lydia.d2s").display()
            )
        );
        let format = BufferError::Format(ReadError::InvalidHuffmanCode);
        assert_eq!(
            ErrorChain(&format).to_string(),
            "the save cannot be read: invalid Huffman code"
        );
    }

    // ------------------------------------------------------------------ game modes

    #[tag(integration)]
    #[test]
    fn each_action_uses_the_buffer_of_its_game_mode_and_leaves_the_others_untouched() {
        let hardcore = GameMode::new(GameKind::Warlock, true);
        let saves = store(&[], &[("Lydia.d2s", LYDIA), (STASH_NAME, STASH)]);
        let mut changed = venom_grip("");
        changed.hash ^= 1;
        let buffer = FakeMoveBufferStore::default()
            .with_references(vec![changed])
            .with_references_of(hardcore, vec![sacred_charge("")]);
        let service = service(&saves, &buffer);

        // the listing reads, and rewrites, the buffer of its mode only
        let listing = service.list(Language::En, &ItemKeys::default());
        assert_eq!(listing.entries, []);
        assert_eq!(listing.removed, modified(""));
        assert_eq!(buffer.references(), Some(Vec::new()));
        // a reference held by the buffer of another mode is not in this one
        assert_eq!(
            service.remove(&sacred_charge("")),
            Err(BufferError::NotInBuffer)
        );
        assert_eq!(
            service.add_item(&unchecked("/Lydia#0"), Language::En),
            Ok(venom_grip(""))
        );
        assert_eq!(
            service.add_item(&unchecked(&format!("/{STASH_NAME}#62")), Language::En),
            Ok(sacred_charge(""))
        );
        assert_eq!(
            buffer.references(),
            Some(vec![venom_grip(""), sacred_charge("")])
        );
        assert_eq!(service.remove(&venom_grip("")), Ok(()));
        assert_eq!(buffer.references(), Some(vec![sacred_charge("")]));
        assert_eq!(service.clear(), Ok(()));
        assert_eq!(buffer.references(), Some(Vec::new()));

        assert_eq!(
            buffer.references_of(hardcore),
            Some(vec![sacred_charge("")])
        );
        let expansion = GameMode::new(GameKind::Expansion, false);
        assert_eq!(buffer.references_of(expansion), None);
    }

    const EXPANSION_HARDCORE: &[u8] =
        include_bytes!("../../../../testdata/saves/TestExpensionHC.d2s");
    /// A shared stash of the Expansion hardcore, by its name.
    const HARDCORE_STASH_NAME: &str = "SharedStashHardCoreV2.d2i";

    /// The saves of two modes: Lydia and the shared stash of Reign of the Warlock softcore;
    /// a character of the Expansion hardcore, and the reference stash under the name of a
    /// shared stash of the Expansion hardcore.
    fn saves_of_two_modes() -> FakeStore {
        store(
            &[],
            &[
                ("Lydia.d2s", LYDIA),
                (STASH_NAME, STASH),
                ("TestExpensionHC.d2s", EXPANSION_HARDCORE),
                (HARDCORE_STASH_NAME, STASH),
            ],
        )
    }

    /// The buffer of the Expansion hardcore over `saves`.
    fn expansion_hardcore<'a>(
        saves: &'a FakeStore,
        buffer: &'a FakeMoveBufferStore,
    ) -> BufferService<'a> {
        BufferService {
            mode: GameMode::new(GameKind::Expansion, true),
            ..service(saves, buffer)
        }
    }

    #[tag(integration)]
    #[test]
    fn an_item_of_a_save_of_another_mode_is_not_added_to_the_buffer() {
        let saves = saves_of_two_modes();
        let buffer = FakeMoveBufferStore::default();
        let service = expansion_hardcore(&saves, &buffer);
        for id in ["/Lydia#0".to_owned(), format!("/{STASH_NAME}#62")] {
            assert_eq!(
                service.add_item(&unchecked(&id), Language::En),
                Err(BufferError::NoSuchItem),
                "{id}"
            );
        }
        // the items of the saves of its mode are taken as any other: the first item of the
        // hardcore character is a potion of its belt
        assert_eq!(
            service.add_item(&unchecked("/TestExpensionHC#0"), Language::En),
            Err(BufferError::SourceNotAllowed(RefusedSource::Mode(
                Mode::Belt
            )))
        );
        assert_eq!(buffer.writes(), 0);
        let added = service.add_item(
            &unchecked(&format!("/{HARDCORE_STASH_NAME}#62")),
            Language::En,
        );
        let charge = ItemReference {
            file: file("", HARDCORE_STASH_NAME),
            ..sacred_charge("")
        };
        assert_eq!(added, Ok(charge.clone()));
        assert_eq!(service.mode, GameMode::new(GameKind::Expansion, true));
        assert_eq!(buffer.references_of(service.mode), Some(vec![charge]));
        assert_eq!(buffer.references(), None);
    }

    #[tag(integration)]
    #[test]
    fn a_save_of_another_mode_is_not_searched_for_the_item_of_a_reference() {
        let saves = saves_of_two_modes();
        let charge = ItemReference {
            file: file("", HARDCORE_STASH_NAME),
            ..sacred_charge("")
        };
        let buffer = FakeMoveBufferStore::default().with_references_of(
            GameMode::new(GameKind::Expansion, true),
            vec![venom_grip(""), sacred_charge(""), charge.clone()],
        );
        let service = expansion_hardcore(&saves, &buffer);

        let listing = service.list(Language::En, &ItemKeys::default());

        let missing = |name: &str| RemovedReference {
            name: name.to_owned(),
            reason: RemovalReason::Missing,
        };
        assert_eq!(
            listing.removed,
            [missing("Venom Grip"), missing("Bul-Kathos' Sacred Charge")]
        );
        assert_eq!(
            listing.entries,
            [entry_in(
                &charge,
                file("", HARDCORE_STASH_NAME),
                sacred_charge_listed("", HARDCORE_STASH_NAME),
            )]
        );
        assert_eq!(buffer.references_of(service.mode), Some(vec![charge]));
    }

    #[tag(integration)]
    #[test]
    fn clearing_empties_the_buffer() {
        let saves = store(&[], &[]);
        let buffer =
            FakeMoveBufferStore::default().with_references(vec![venom_grip(""), sacred_charge("")]);
        assert_eq!(service(&saves, &buffer).clear(), Ok(()));
        assert_eq!(buffer.references(), Some(Vec::new()));
        let unwritable = FakeMoveBufferStore::default().unwritable();
        assert_eq!(
            service(&saves, &unwritable).clear(),
            Err(BufferError::Unwritable("disk full".to_owned()))
        );
    }
}
