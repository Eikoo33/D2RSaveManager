//! The use cases of the collections, kept through the `CollectionStore` port: start the
//! collection of a game mode, new or taken over from what exists (the Chronicle of its shared
//! stash, then every item its scan sees); after each scan, record in it what the scan saw for
//! the first time; count its novelties and clear them once the user has seen them. The
//! collections are read once from the store and kept in memory; their changes are made one at
//! a time.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use d2r_core::collection_catalogue::{Catalogue, EntryKind};
use d2r_core::describe::described_item::DescribedItem;
use d2r_core::game_mode::GameMode;
use d2r_save::chronicle::{Chronicle, ChronicleFind};
use d2r_save::error::ReadError;
use thiserror::Error;

use crate::collection::collection_store::{CollectionStore, LoadedCollection};
use crate::collection::collection_view::collection_view;
use crate::collection::mode_collection::{Collection, Recorded, Recording, Sighting};
use crate::models::collection::CollectionView;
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

/// Why a collection could not be started or changed. Its `Display` is an English text for the
/// logs.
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

/// The collections of the modes read from the store since the application started, as they
/// are now: the store is read once per mode, then each change is written to it.
#[derive(Default)]
pub struct KnownCollections(HashMap<GameMode, Known>);

/// The collection of a mode, as known in memory.
struct Known {
    /// The collection, as read or as changed since.
    collection: LoadedCollection,
    /// Changed since its last write, which failed: written again at the next scan.
    unsaved: bool,
}

/// The use cases of the collections, kept through `store`.
pub struct CollectionService<'a> {
    /// The collections of the data folder.
    pub store: &'a dyn CollectionStore,
    /// The clock that dates the start.
    pub clock: &'a dyn Clock,
    /// The collections known in memory, shared by every service over `store`; its lock makes
    /// the changes one at a time: a change reads then writes a collection, and two changes
    /// never cross.
    pub known: &'a Mutex<KnownCollections>,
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
        let mut known = self.known();
        let mode = snapshot.game_mode;
        let kept = known.of(self.store, mode);
        match &kept.collection {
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
                return Err(CollectionError::Unreadable(reason.clone()));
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
        self.write(mode, &collection, false)?;
        kept.collection = LoadedCollection::Started(collection);
        tracing::info!(
            "Collection started for {mode} ({}): {} finds from the Chronicle, {} found before",
            choice.label(),
            start.from_chronicle,
            start.found_before
        );
        Ok(start)
    }

    /// Records in the collection of the mode of `snapshot`, if it is started, what the scan
    /// saw for the first time, as novelties: the finds of its Chronicles, then the entries its
    /// items hold, dated the end of the scan.
    pub fn record_scan(&self, snapshot: &Snapshot) {
        let mut known = self.known();
        let mode = snapshot.game_mode;
        let Known {
            collection: LoadedCollection::Started(collection),
            unsaved,
        } = known.of(self.store, mode)
        else {
            return;
        };
        let at = snapshot.scanned_at;
        let recorded = record_snapshot(
            collection,
            snapshot,
            Recording::AfterStart,
            &|key| Sighting::scan(key, at),
            &|stash, error| {
                tracing::debug!(
                    "The Chronicle of {stash} cannot be read, the scan records the items alone: \
                     {error}"
                );
            },
        );
        let changed = recorded.new_finds() + recorded.updated > 0;
        if changed {
            tracing::info!(
                "Collection of {mode}: {} new finds, {} updated from the Chronicle",
                recorded.new_finds(),
                recorded.updated
            );
        }
        if changed || *unsaved {
            *unsaved = self.write(mode, collection, *unsaved).is_err();
        }
    }

    /// Number of novelties of the collection of `mode`: 0 when it is not started.
    pub fn novelties(&self, mode: GameMode) -> usize {
        match &self.known().of(self.store, mode).collection {
            LoadedCollection::Started(collection) => {
                collection.novelties(Catalogue::game(mode.game_kind))
            }
            LoadedCollection::NotStarted | LoadedCollection::Unreadable { .. } => 0,
        }
    }

    /// The user has seen the collection of `mode`: none of its finds is a novelty any more.
    /// Returns how many were; written only when there were some. When it cannot be written,
    /// its novelties stay.
    pub fn mark_seen(&self, mode: GameMode) -> Result<usize, CollectionError> {
        let mut known = self.known();
        let kept = known.of(self.store, mode);
        let LoadedCollection::Started(collection) = &kept.collection else {
            return Ok(0);
        };
        let cleared = collection.novelties(Catalogue::game(mode.game_kind));
        if cleared == 0 {
            return Ok(0);
        }
        let mut seen = collection.clone();
        seen.clear_novelties();
        self.write(mode, &seen, false)?;
        *kept = Known {
            collection: LoadedCollection::Started(seen),
            unsaved: false,
        };
        tracing::debug!("Collection of {mode}: {cleared} novelties seen");
        Ok(cleared)
    }

    /// The collection of the mode of `snapshot` (the mode shown), as the Collection tab shows
    /// it with the items of `snapshot`. Records nothing.
    pub fn view(&self, snapshot: &Snapshot) -> CollectionView {
        let mut known = self.known();
        let kept = known.of(self.store, snapshot.game_mode);
        collection_view(&kept.collection, snapshot, self.clock)
    }

    /// Writes `collection` as the collection of `mode`; a failure is logged as an error,
    /// unless the last write of a scan failed too (`failing`): while the disk keeps failing,
    /// each scan tries again and only the first failure is an error.
    fn write(
        &self,
        mode: GameMode,
        collection: &Collection,
        failing: bool,
    ) -> Result<(), CollectionError> {
        self.store.save(mode, collection).map_err(|error| {
            if failing {
                tracing::debug!("The collection of {mode} still cannot be written: {error}");
            } else {
                tracing::error!("The collection of {mode} cannot be written: {error}");
            }
            CollectionError::Unwritable(error.to_string())
        })
    }

    /// The collections known in memory, locked; a thread that panicked while holding them left
    /// no collection half written, as each collection is written whole.
    fn known(&self) -> MutexGuard<'_, KnownCollections> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl KnownCollections {
    /// The collection of `mode`, read from `store` the first time.
    fn of(&mut self, store: &dyn CollectionStore, mode: GameMode) -> &mut Known {
        self.0.entry(mode).or_insert_with(|| Known {
            collection: store.load(mode),
            unsaved: false,
        })
    }
}

/// Records in `collection`, taken over at `now`, the finds of the Chronicles of `snapshot`,
/// then every entry of the catalogue of its mode that its items hold (socketed items
/// included), as found before.
fn take_over(collection: &mut Collection, snapshot: &Snapshot, now: Timestamp) -> CollectionStart {
    let recorded = record_snapshot(
        collection,
        snapshot,
        Recording::TakeOver,
        &|key| Sighting::found_before(key, now),
        &|stash, error| {
            tracing::warn!(
                "The Chronicle of {stash} cannot be read, the take-over goes on with the scan \
                 alone: {error}"
            );
        },
    );
    CollectionStart {
        from_chronicle: recorded.from_chronicle,
        found_before: recorded.from_items,
    }
}

/// What recording a snapshot changed in a collection.
#[derive(Default)]
struct SnapshotFinds {
    /// New finds of the Chronicles.
    from_chronicle: usize,
    /// Finds of a scan or of the take-over that took the date and source of the Chronicle.
    updated: usize,
    /// New finds of the items.
    from_items: usize,
}

impl SnapshotFinds {
    /// Number of new finds.
    fn new_finds(&self) -> usize {
        self.from_chronicle + self.from_items
    }
}

/// Records in `collection`, as `recording` says, the finds of the Chronicles of `snapshot`
/// (each unreadable Chronicle given to `unreadable`, with its stash), then every entry of the
/// catalogue of its mode that its items hold (socketed items included), seen as `held` says.
fn record_snapshot(
    collection: &mut Collection,
    snapshot: &Snapshot,
    recording: Recording,
    held: &dyn Fn(&str) -> Sighting,
    unreadable: &dyn Fn(&str, &ReadError),
) -> SnapshotFinds {
    let mode = snapshot.game_mode;
    let catalogue = Catalogue::game(mode.game_kind);
    let mut recorded = SnapshotFinds::default();
    for stash in &snapshot.chronicles {
        let chronicle = match &stash.chronicle {
            Ok(chronicle) => chronicle,
            Err(error) => {
                unreadable(&stash.stash_id, error);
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
            match collection.record(sighting, recording) {
                Recorded::New => recorded.from_chronicle += 1,
                Recorded::Updated => recorded.updated += 1,
                Recorded::Unchanged => {}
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
            if collection.record(held(key), recording) == Recorded::New {
                recorded.from_items += 1;
            }
        }
    }
    recorded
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
pub(super) fn with_socketed(item: &DescribedItem) -> Vec<&DescribedItem> {
    let mut items = vec![item];
    for socketed in &item.socketed {
        items.extend(with_socketed(socketed));
    }
    items
}

#[cfg(test)]
mod scan_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;
