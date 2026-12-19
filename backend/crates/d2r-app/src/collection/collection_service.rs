//! The use cases of the collections, kept through the `CollectionStore` port: start the
//! collection of a game mode, new or taken over from what exists (the Chronicle of its shared
//! stash, then every item its scan sees). The changes of the collections are made one at a
//! time.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use d2r_core::collection_catalogue::{Catalogue, EntryKind};
use d2r_core::describe::described_item::DescribedItem;
use d2r_save::chronicle::{Chronicle, ChronicleFind};
use thiserror::Error;

use crate::collection::collection_store::{CollectionStore, LoadedCollection};
use crate::collection::mode_collection::{Collection, Recorded, Recording, Sighting};
use crate::scan::snapshot::Snapshot;
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

/// How the user starts a collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartChoice {
    /// A new collection, with nothing found.
    New,
    /// The take-over of what exists: the Chronicle, then every item of the scan.
    TakeOver,
}

impl StartChoice {
    /// The choice in the logs.
    fn label(self) -> &'static str {
        match self {
            StartChoice::New => "new",
            StartChoice::TakeOver => "take-over",
        }
    }
}

/// Why a collection could not be started. Its `Display` is an English text for the logs.
#[derive(Debug, PartialEq, Error)]
pub enum CollectionError {
    /// The collection of the mode is already started.
    #[error("the collection is already started")]
    AlreadyStarted,
    /// The collection of the mode is kept but cannot be read, for the reason given.
    #[error("the collection cannot be read: {0}")]
    Unreadable(String),
    /// The collection cannot be written, for the reason given.
    #[error("the collection cannot be written: {0}")]
    Unwritable(String),
}

/// What the start of a collection recorded: the number of finds of each origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollectionStart {
    /// Finds taken from the Chronicle, with their date and source.
    pub from_chronicle: usize,
    /// Entries seen by the scan and not in the Chronicle: found before the take-over.
    pub found_before: usize,
}

/// The use cases of the collections, kept through `store`.
pub struct CollectionService<'a> {
    /// The collections of the data folder.
    pub store: &'a dyn CollectionStore,
    /// The clock that dates the start.
    pub clock: &'a dyn Clock,
    /// The lock of the collections, shared by every service over `store`: a change reads then
    /// writes a collection, and two changes never cross.
    pub writing: &'a Mutex<()>,
}

impl CollectionService<'_> {
    /// Starts the collection of the mode of `snapshot` (the mode shown), as `choice` says:
    /// empty, or taken over from the Chronicle of its shared stashes and the items of its scan.
    /// A collection already started, or kept but unreadable, is refused and left as it is.
    pub fn start(
        &self,
        snapshot: &Snapshot,
        choice: StartChoice,
    ) -> Result<CollectionStart, CollectionError> {
        let _writing = self.writing();
        let mode = snapshot.game_mode;
        match self.store.load(mode) {
            LoadedCollection::NotStarted => {}
            LoadedCollection::Started(_) => {
                tracing::info!("Collection start refused for {mode}: it is already started");
                return Err(CollectionError::AlreadyStarted);
            }
            LoadedCollection::Unreadable { reason } => {
                tracing::warn!(
                    "Collection start refused for {mode}: the collection cannot be read, it is \
                     kept as it is: {reason}"
                );
                return Err(CollectionError::Unreadable(reason));
            }
        }
        let now = self.clock.now();
        let mut collection = Collection::start(now);
        let start = match choice {
            StartChoice::New => CollectionStart {
                from_chronicle: 0,
                found_before: 0,
            },
            StartChoice::TakeOver => take_over(&mut collection, snapshot, now),
        };
        if let Err(error) = self.store.save(mode, &collection) {
            tracing::error!("The collection of {mode} cannot be written: {error}");
            return Err(CollectionError::Unwritable(error.to_string()));
        }
        tracing::info!(
            "Collection started for {mode} ({}): {} finds from the Chronicle, {} found before",
            choice.label(),
            start.from_chronicle,
            start.found_before
        );
        Ok(start)
    }

    /// The lock of the changes of the collections; a thread that panicked while holding it left
    /// no collection half written, as each collection is written whole.
    fn writing(&self) -> MutexGuard<'_, ()> {
        self.writing.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Records in `collection`, taken over at `now`, the finds of the Chronicles of `snapshot`,
/// then every entry of the catalogue of its mode that its items hold (socketed items
/// included), as found before.
fn take_over(collection: &mut Collection, snapshot: &Snapshot, now: Timestamp) -> CollectionStart {
    let mode = snapshot.game_mode;
    let catalogue = Catalogue::game(mode.game_kind);
    let mut start = CollectionStart {
        from_chronicle: 0,
        found_before: 0,
    };
    for stash in &snapshot.chronicles {
        let chronicle = match &stash.chronicle {
            Ok(chronicle) => chronicle,
            Err(error) => {
                tracing::warn!(
                    "The Chronicle of {} cannot be read, the take-over goes on with the scan \
                     alone: {error}",
                    stash.stash_id
                );
                continue;
            }
        };
        let mut ignored = 0;
        for (find, key) in chronicle_keys(chronicle, catalogue) {
            let Some(key) = key else {
                ignored += 1;
                continue;
            };
            let sighting = Sighting::chronicle(key, find.source, find.minutes);
            if collection.record(sighting, Recording::TakeOver) == Recorded::New {
                start.from_chronicle += 1;
            }
        }
        if ignored > 0 {
            tracing::debug!(
                "{ignored} finds of the Chronicle of {} are not in the catalogue of {mode}, \
                 ignored",
                stash.stash_id
            );
        }
    }
    let language = snapshot.languages.items;
    for indexed in &snapshot.items {
        for item in with_socketed(&indexed.record.item) {
            let Some(key) = catalogue.key_of(item, language) else {
                continue;
            };
            let sighting = Sighting::found_before(key, now);
            if collection.record(sighting, Recording::TakeOver) == Recorded::New {
                start.found_before += 1;
            }
        }
    }
    start
}

/// Each find of `chronicle` with the key of its entry in `catalogue`, none when the catalogue
/// has none: the set items and the uniques by their identifier, the runewords by the
/// identifier of their name.
fn chronicle_keys<'a>(
    chronicle: &'a Chronicle,
    catalogue: &'a Catalogue,
) -> impl Iterator<Item = (&'a ChronicleFind, Option<&'a str>)> {
    let runewords: HashMap<i64, &str> = catalogue
        .entries()
        .iter()
        .filter_map(|entry| match entry.kind {
            EntryKind::Runeword { name_id, .. } => Some((name_id, entry.key.as_str())),
            _ => None,
        })
        .collect();
    let by_key = |prefix: &'a str| {
        move |find: &'a ChronicleFind| {
            let entry = catalogue.entry(&format!("{prefix}:{}", find.id));
            (find, entry.map(|entry| entry.key.as_str()))
        }
    };
    chronicle
        .set_items
        .iter()
        .map(by_key("set"))
        .chain(chronicle.uniques.iter().map(by_key("unique")))
        .chain(
            chronicle
                .runewords
                .iter()
                .map(move |find| (find, runewords.get(&i64::from(find.id)).copied())),
        )
}

/// `item` then the items socketed in it, at every depth.
fn with_socketed(item: &DescribedItem) -> Vec<&DescribedItem> {
    let mut items = vec![item];
    for socketed in &item.socketed {
        items.extend(with_socketed(socketed));
    }
    items
}

#[cfg(test)]
mod tests;
