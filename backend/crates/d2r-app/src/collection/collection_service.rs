//! The use cases of the collections, kept through the `CollectionStore` port: after each scan,
//! start the global collection of each game mode whose saves it sees and that has none yet, by
//! the take-over of what exists (the Chronicle of its shared stashes, then every item the scan
//! sees), or record in the collection of every mode, shown or not, what the scan saw of it for
//! the first time; count its novelties and clear them once the user has seen them. The
//! collections are read once from the store and kept in memory; their changes are made one at
//! a time.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Display;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use d2r_core::collection_catalogue::{Catalogue, EntryKind};
use d2r_core::describe::described_item::DescribedItem;
use d2r_core::game_mode::GameMode;
use d2r_game_data::language::Language;
use d2r_save::chronicle::{Chronicle, ChronicleFind};
use d2r_save::error::ReadError;
use thiserror::Error;

use crate::collection::catalogue_dto::CatalogueMatch;
use crate::collection::catalogue_search::search_catalogue;
use crate::collection::collection_dto::CollectionView;
use crate::collection::collection_store::{CollectionStore, LoadedCollection};
use crate::collection::collection_view::collection_view;
use crate::collection::copy_store::CollectionCopyStore;
use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use crate::collection::mode_collection::{Collection, Recorded, Recording, Sighting};
use crate::collection::rune_counts::{RuneCounts, RuneGain};
use crate::scan::item_identities::ItemIdentities;
use crate::scan::mode_entries::ModeEntries;
use crate::scan::snapshot::Snapshot;
use crate::scan::stash_scan::{StashChronicle, units};
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

/// Why a collection could not be changed. Its `Display` is an English text for the logs.
#[derive(Debug, PartialEq, Error)]
pub enum CollectionError {
    /// The collection cannot be written, for the reason given.
    #[error("the collection cannot be written: {0}")]
    Unwritable(String),
}

/// The collections of the modes read from the stores since the application started, as they
/// are now: the stores are read once per mode, then each change is written to them.
#[derive(Default)]
pub struct KnownCollections {
    /// The global collection of each mode.
    global: HashMap<GameMode, Known>,
    /// The dated collection of each mode.
    dated: HashMap<GameMode, KnownDated>,
}

/// The collection of a mode, as known in memory.
pub(super) struct Known {
    /// The collection, as read or as changed since.
    pub(super) collection: LoadedCollection,
    /// Changed since its last write, which failed: written again at the next scan.
    pub(super) unsaved: bool,
}

/// The dated collection of a mode, as known in memory.
pub(super) struct KnownDated {
    /// The dated collection, as read or as changed since.
    pub(super) dated: LoadedDatedCollection,
    /// Changed since its last write, which failed: written again at the next scan.
    pub(super) unsaved: bool,
    /// Complete, and the last try to keep it as a trophy failed.
    pub(super) trophy_failing: bool,
    /// Paused, and the last scan with the dated collections on could not resume it.
    pub(super) resume_postponed: bool,
}

/// The collections of the data folder, their copies, and the collections known in memory,
/// shared by every service that reads or changes them.
#[derive(Clone)]
pub struct SharedCollections {
    /// The collections of the data folder.
    pub store: Arc<dyn CollectionStore + Send + Sync>,
    /// The copies of the collections made by the backups.
    pub copies: Arc<dyn CollectionCopyStore + Send + Sync>,
    /// The dated collections and the trophies of the data folder.
    pub dated: Arc<dyn DatedCollectionStore + Send + Sync>,
    /// The collections known in memory.
    pub known: Arc<Mutex<KnownCollections>>,
}

impl SharedCollections {
    /// The collections of `store`, their copies `copies` and the dated collections of
    /// `dated`, none known in memory yet.
    pub fn new(
        store: Arc<dyn CollectionStore + Send + Sync>,
        copies: Arc<dyn CollectionCopyStore + Send + Sync>,
        dated: Arc<dyn DatedCollectionStore + Send + Sync>,
    ) -> Self {
        SharedCollections {
            store,
            copies,
            dated,
            known: Arc::default(),
        }
    }

    /// The use cases of these collections, dated by `clock`, the dated collections used when
    /// `dated_collections` (the setting).
    pub fn service<'a>(
        &'a self,
        clock: &'a dyn Clock,
        dated_collections: bool,
    ) -> CollectionService<'a> {
        CollectionService {
            store: &*self.store,
            dated: &*self.dated,
            clock,
            known: &self.known,
            dated_collections,
        }
    }
}

/// The use cases of the collections, kept through `store`.
pub struct CollectionService<'a> {
    /// The collections of the data folder.
    pub store: &'a dyn CollectionStore,
    /// The dated collections and the trophies of the data folder.
    pub dated: &'a dyn DatedCollectionStore,
    /// The clock that dates the start of a collection.
    pub clock: &'a dyn Clock,
    /// The collections known in memory, shared by every service over `store`; its lock makes
    /// the changes one at a time: a change reads then writes a collection, and two changes
    /// never cross.
    pub known: &'a Mutex<KnownCollections>,
    /// The setting that turns the dated collections on: off, they are kept as they are and
    /// nothing is recorded in them.
    pub dated_collections: bool,
}

impl CollectionService<'_> {
    /// Records in the collections of each mode what the scan of `snapshot` saw of it: the
    /// mode shown, then the modes not shown ([`Snapshot::other_modes`]); for each, its global
    /// collection as `record_seen` says, a mode having saves when the scan found some of it
    /// ([`Snapshot::game_modes`]), then its dated collection as `record_dated` says.
    pub fn record_scan(&self, snapshot: &Snapshot) {
        let at = snapshot.scanned_at;
        let saves_of = |mode| snapshot.game_modes.contains(&mode);
        let shown = snapshot.game_mode;
        let seen_shown = || Seen::shown(snapshot);
        self.record_seen(shown, at, saves_of(shown), &seen_shown);
        self.record_dated(shown, at, &seen_shown);
        for other in &snapshot.other_modes {
            let mode = other.game_mode;
            let seen_other = || Seen::not_shown(other);
            self.record_seen(mode, at, saves_of(mode), &seen_other);
            self.record_dated(mode, at, &seen_other);
        }
    }

    /// Records in the collection of `mode` what a scan ended at `at` saw of it (`seen`, only
    /// taken then). A mode that has saves (`has_saves`) and no collection yet gets its global
    /// collection by take-over ([`CollectionService::take_over`]). A collection kept but
    /// unreadable is left as it is. Otherwise, in a started collection, what the scan saw for
    /// the first time is recorded as novelties: the finds of its
    /// Chronicles, then the entries its items hold, dated `at`. A rune is recorded only when it
    /// was picked up, not made in the Horadric Cube ([`recorded_runes`]); when every save of the
    /// mode was read, the number of each rune it holds is kept for the next scan.
    fn record_seen<'a>(
        &self,
        mode: GameMode,
        at: Timestamp,
        has_saves: bool,
        seen: &dyn Fn() -> Seen<'a>,
    ) {
        let mut known = self.known();
        let kept = known.of(self.store, mode);
        if has_saves && kept.collection == LoadedCollection::NotStarted {
            let collection = self.take_over(&seen());
            kept.unsaved = self.write(mode, &collection, false).is_err();
            kept.collection = LoadedCollection::Started(collection);
            return;
        }
        let Known {
            collection: LoadedCollection::Started(collection),
            unsaved,
        } = kept
        else {
            return;
        };
        let seen = seen();
        let catalogue = Catalogue::game(mode.game_kind);
        let held = held_runes(&seen.held);
        let runes = recorded_runes(
            "Collection",
            collection,
            &held,
            seen.every_save_read,
            catalogue,
            mode,
        );
        let recorded = record_finds(
            collection,
            &seen,
            Recording::AfterStart,
            &|key| records(runes.as_ref(), key).then(|| Sighting::scan(key, at)),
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
        let counted = seen.every_save_read && collection.rune_counts() != Some(&held);
        if counted {
            collection.keep_rune_counts(held);
        }
        if changed || counted || *unsaved {
            *unsaved = self.write(mode, collection, *unsaved).is_err();
        }
    }

    /// The global collection of the mode of `seen`, started now by the take-over of what it
    /// holds: the finds of its Chronicles, then every entry its items hold, as found before,
    /// none of them a novelty. When every save of the mode was read, the number of each rune
    /// it holds is kept from the start.
    fn take_over(&self, seen: &Seen<'_>) -> Collection {
        let now = self.clock.now();
        let mut collection = Collection::start(now);
        let recorded = record_finds(
            &mut collection,
            seen,
            Recording::TakeOver,
            &|key| Some(Sighting::found_before(key, now)),
            &|stash, error| {
                tracing::warn!(
                    "The Chronicle of {stash} cannot be read, the take-over goes on with the \
                     scan alone: {error}"
                );
            },
        );
        if seen.every_save_read {
            collection.keep_rune_counts(held_runes(&seen.held));
        }
        tracing::info!(
            "Global collection of {} started by take-over: {} finds from the Chronicle, {} \
             found before",
            seen.mode,
            recorded.from_chronicle,
            recorded.from_items
        );
        collection
    }

    /// The collection of `mode` as it is known now, read from the store the first time.
    pub fn current(&self, mode: GameMode) -> LoadedCollection {
        self.known().of(self.store, mode).collection.clone()
    }

    /// Number of novelties of the collection of `mode`: those of its dated collection while
    /// the dated collections are on and it can be read, otherwise those of its global
    /// collection, 0 when it is not started.
    pub fn novelties(&self, mode: GameMode) -> usize {
        if let Some(novelties) = self.dated_novelties(mode) {
            return novelties;
        }
        match &self.known().of(self.store, mode).collection {
            LoadedCollection::Started(collection) => {
                collection.novelties(Catalogue::game(mode.game_kind))
            }
            LoadedCollection::NotStarted | LoadedCollection::Unreadable { .. } => 0,
        }
    }

    /// The user has seen the collections of `mode`: none of the finds of its global
    /// collection, then of its dated collection while the dated collections are on, is a
    /// novelty any more. Returns how many were; each collection written only when it had
    /// some. When one cannot be written, its novelties stay.
    pub fn mark_seen(&self, mode: GameMode) -> Result<usize, CollectionError> {
        let global = self.mark_global_seen(mode)?;
        Ok(global + self.mark_dated_seen(mode)?)
    }

    /// The user has seen the global collection of `mode`, as [`CollectionService::mark_seen`]
    /// says.
    fn mark_global_seen(&self, mode: GameMode) -> Result<usize, CollectionError> {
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

    /// The entries of the catalogue of the mode of `snapshot` (the mode shown) whose name
    /// matches `text`, with their copies in `snapshot` and their state in the global
    /// collection. Records nothing.
    pub fn search_catalogue(&self, snapshot: &Snapshot, text: &str) -> Vec<CatalogueMatch> {
        let mut known = self.known();
        let kept = known.of(self.store, snapshot.game_mode);
        search_catalogue(&kept.collection, snapshot, text)
    }

    /// Writes `collection` as the collection of `mode`; a failure is logged by
    /// [`log_unwritable`].
    fn write(
        &self,
        mode: GameMode,
        collection: &Collection,
        failing: bool,
    ) -> Result<(), CollectionError> {
        self.store.save(mode, collection).map_err(|error| {
            log_unwritable("collection", mode, &error, failing);
            CollectionError::Unwritable(error.to_string())
        })
    }

    /// The collections known in memory, locked; a thread that panicked while holding them left
    /// no collection half written, as each collection is written whole.
    pub(super) fn known(&self) -> MutexGuard<'_, KnownCollections> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Logs that the `what` of `mode` (the collection or the dated collection) cannot be written.
/// The failure is an error, unless the last write of a scan failed too (`failing`): while the
/// disk keeps failing, each scan tries again and only the first failure is an error.
pub(super) fn log_unwritable(what: &str, mode: GameMode, error: &dyn Display, failing: bool) {
    if failing {
        tracing::debug!("The {what} of {mode} still cannot be written: {error}");
    } else {
        tracing::error!("The {what} of {mode} cannot be written: {error}");
    }
}

impl KnownDated {
    /// The dated collection `dated`, as read or written: nothing to write again, no trophy nor
    /// resume tried yet.
    pub(super) fn read(dated: LoadedDatedCollection) -> Self {
        KnownDated {
            dated,
            unsaved: false,
            trophy_failing: false,
            resume_postponed: false,
        }
    }
}

impl KnownCollections {
    /// Forgets the collection of `mode`, which an import of the data replaced in the store:
    /// it is read again from the store the next time.
    pub fn forget(&mut self, mode: GameMode) {
        self.global.remove(&mode);
    }

    /// Forgets the dated collection of `mode`, which an import of the data or a restore
    /// replaced in the store: it is read again from the store the next time.
    pub fn forget_dated(&mut self, mode: GameMode) {
        self.dated.remove(&mode);
    }

    /// The collection of `mode`, read from `store` the first time.
    pub(super) fn of(&mut self, store: &dyn CollectionStore, mode: GameMode) -> &mut Known {
        self.global.entry(mode).or_insert_with(|| Known {
            collection: store.load(mode),
            unsaved: false,
        })
    }

    /// The dated collection of `mode`, read from `store` the first time.
    pub(super) fn dated_of(
        &mut self,
        store: &dyn DatedCollectionStore,
        mode: GameMode,
    ) -> &mut KnownDated {
        self.dated
            .entry(mode)
            .or_insert_with(|| KnownDated::read(store.load_dated(mode)))
    }
}

/// What recording what a scan saw changed in a collection.
#[derive(Default)]
struct RecordedFinds {
    /// New finds of the Chronicles.
    from_chronicle: usize,
    /// Finds of a scan or of the take-over that took the date and source of the Chronicle.
    updated: usize,
    /// New finds of the items.
    from_items: usize,
}

impl RecordedFinds {
    /// Number of new finds.
    fn new_finds(&self) -> usize {
        self.from_chronicle + self.from_items
    }
}

/// What a scan saw of a mode, for its collections.
pub(super) struct Seen<'a> {
    /// The mode.
    pub(super) mode: GameMode,
    /// The key of each entry of the catalogue of the mode its items hold (socketed items
    /// included), with how many of it.
    pub(super) held: Cow<'a, [(&'static str, u64)]>,
    /// The Chronicles of its shared stashes.
    pub(super) chronicles: &'a [StashChronicle],
    /// Every save of the mode was read.
    pub(super) every_save_read: bool,
    /// The identities of its complete items.
    pub(super) identities: &'a ItemIdentities,
}

impl<'a> Seen<'a> {
    /// What the scan of `snapshot` saw of the mode shown, from the descriptions of its items.
    fn shown(snapshot: &'a Snapshot) -> Self {
        let catalogue = Catalogue::game(snapshot.game_mode.game_kind);
        Seen {
            mode: snapshot.game_mode,
            held: Cow::Owned(held_entries(snapshot, catalogue)),
            chronicles: &snapshot.chronicles,
            every_save_read: every_save_read(snapshot),
            identities: &snapshot.identities,
        }
    }

    /// What a scan saw of a mode it does not show, as `entries` hold it.
    fn not_shown(entries: &'a ModeEntries) -> Self {
        Seen {
            mode: entries.game_mode,
            held: Cow::Borrowed(&entries.held),
            chronicles: &entries.chronicles,
            every_save_read: entries.every_save_read,
            identities: &entries.identities,
        }
    }
}

/// Records in `collection`, as `recording` says, the finds of the Chronicles of `seen` (each
/// unreadable Chronicle given to `unreadable`, with its stash), then every entry of the
/// catalogue of its mode that its items hold, seen as `held` says, none for an entry not to
/// record.
fn record_finds(
    collection: &mut Collection,
    seen: &Seen<'_>,
    recording: Recording,
    held: &dyn Fn(&str) -> Option<Sighting>,
    unreadable: &dyn Fn(&str, &ReadError),
) -> RecordedFinds {
    let mode = seen.mode;
    let catalogue = Catalogue::game(mode.game_kind);
    let mut recorded = RecordedFinds::default();
    for stash in seen.chronicles {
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
    for &(key, _) in seen.held.iter() {
        let Some(sighting) = held(key) else {
            continue;
        };
        if collection.record(sighting, recording) == Recorded::New {
            recorded.from_items += 1;
        }
    }
    recorded
}

/// The key of each entry of `catalogue` the items of `snapshot` hold (socketed items
/// included), with how many of it: the quantity of a stack of the materials tab, otherwise 1.
pub(super) fn held_entries(
    snapshot: &Snapshot,
    catalogue: &'static Catalogue,
) -> Vec<(&'static str, u64)> {
    let language = snapshot.languages.items;
    let mut entries = Vec::new();
    for indexed in &snapshot.items {
        let record = &indexed.record;
        for (depth, item) in with_socketed(&record.item).into_iter().enumerate() {
            if let Some(key) = catalogue.key_of(item, language) {
                entries.push((key, if depth == 0 { units(record) } else { 1 }));
            }
        }
    }
    entries
}

/// The number of each rune among the entries `held`, with how many of each: every rune,
/// socketed ones included.
pub(super) fn held_runes(held: &[(&str, u64)]) -> RuneCounts {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for &(key, units) in held {
        if let Some(code) = key.strip_prefix("rune:") {
            *counts.entry(code.to_owned()).or_default() += units;
        }
    }
    RuneCounts::restore(counts)
}

/// Every save of `snapshot` was read: its saves folder exists, and none of its characters and
/// shared stashes has an error (a save that cannot be read, or one of its items).
fn every_save_read(snapshot: &Snapshot) -> bool {
    snapshot.root_exists
        && snapshot
            .characters
            .iter()
            .all(|character| character.error.is_none())
        && snapshot.stashes.iter().all(|stash| stash.error.is_none())
}

/// The codes of the runes `held` by a scan that `collection` (named `name` in the logs)
/// records, none for every one:
///
/// 1. without the numbers of a recorded scan, every rune held, as before the numbers were kept;
/// 2. when a save of the scan could not be read (`every_save_read` false), no rune: its runes
///    are missing from `held`, and would come back as a false rise; the runes wait for a scan
///    that reads every save, compared with the numbers of the last one;
/// 3. otherwise, each rune whose number rose because one was picked up; a rune that the
///    Horadric Cube can have made from the runes lost just below is not recorded, and logged
///    when it is not found yet (named in English from `catalogue`, the mode being `mode`).
pub(super) fn recorded_runes(
    name: &str,
    collection: &Collection,
    held: &RuneCounts,
    every_save_read: bool,
    catalogue: &Catalogue,
    mode: GameMode,
) -> Option<BTreeSet<String>> {
    let before = collection.rune_counts()?;
    let mut picked_up = BTreeSet::new();
    if !every_save_read {
        return Some(picked_up);
    }
    for (code, gain) in held.gains(before) {
        let key = format!("rune:{code}");
        match gain {
            RuneGain::PickedUp => {
                picked_up.insert(code);
            }
            RuneGain::MadeInCube if collection.find(&key).is_none() => {
                let rune = catalogue
                    .entry(&key)
                    .map_or("", |entry| entry.name.text(Language::En));
                tracing::info!(
                    "{name} of {mode}: {rune} ({code}) taken as made in the Horadric Cube, not \
                     recorded"
                );
            }
            RuneGain::MadeInCube => {}
        }
    }
    Some(picked_up)
}

/// Whether the entry `key` is recorded when only the runes `runes` are (every one when none).
fn records(runes: Option<&BTreeSet<String>>, key: &str) -> bool {
    match (runes, key.strip_prefix("rune:")) {
        (Some(runes), Some(code)) => runes.contains(code),
        _ => true,
    }
}

/// Each find of `chronicle` with the key of its entry in `catalogue`, none when the catalogue
/// has none: the set items and the uniques by their identifier, the runewords by the
/// identifier of their name.
pub(super) fn chronicle_keys<'a>(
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
mod catalogue_tests;
#[cfg(test)]
mod dated_tests;
#[cfg(test)]
mod other_mode_tests;
#[cfg(test)]
mod rune_tests;
#[cfg(test)]
mod scan_tests;
#[cfg(test)]
pub(super) mod tests;
#[cfg(test)]
mod view_tests;
