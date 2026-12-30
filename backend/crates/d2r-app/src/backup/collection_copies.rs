//! Copy of the collections of a game mode into the dated folder of its mode, at each backup,
//! through the `CollectionCopyStore` port, each in the format of the file it copies, at the
//! top of the dated folder:
//!
//! - `collection.json`: the global collection, as the application knows it;
//! - `collection-dated.json`: the dated collection in progress, when there is one;
//! - `collection-trophies.json`: the trophies, when there is at least one.
//!
//! One copy of each per day and per mode: the copy of the day is replaced when what it copies
//! changed since. A collection not started, or nothing to copy, gives no copy. Neither does an
//! empty collection, dated or not, of a mode without character. What cannot be read is not
//! copied either, so that it never replaces the copy of the day. It is logged once: by this
//! module for the collection, read from memory; by the store for the dated collection and the
//! trophies, read from it at each backup.

use std::io;
use std::path::Path;

use d2r_core::game_mode::GameMode;

use crate::backup::{CopyFailure, CopyReport};
use crate::collection::collection_service::SharedCollections;
use crate::collection::collection_store::LoadedCollection;
use crate::collection::copy_store::{
    COPY_FILE, CollectionCopyStore, DATED_COPY_FILE, TROPHIES_COPY_FILE,
};
use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use crate::collection::mode_collection::Collection;
use crate::time::clock::Clock;

/// What the copy of one collection file of a mode did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CollectionCopy {
    /// Nothing to copy: the collection is not started, or there is no dated collection or no
    /// trophy.
    Nothing,
    /// The collection is empty and its mode has no character: left out of the backup.
    LeftOut,
    /// What is copied cannot be read: not copied.
    Unreadable,
    /// The copy of the day was already up to date.
    Unchanged,
    /// The file was copied.
    Copied,
    /// The copy failed.
    Failed,
}

impl CollectionCopy {
    /// Whether the copy fills the dated folder: there is something readable to copy.
    pub(crate) fn fills_folder(self) -> bool {
        matches!(
            self,
            CollectionCopy::Unchanged | CollectionCopy::Copied | CollectionCopy::Failed
        )
    }
}

/// Where the copies of the collections of a game mode go.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CopyTarget<'a> {
    /// The game mode.
    pub(crate) mode: GameMode,
    /// Its dated folder.
    pub(crate) target: &'a Path,
    /// The name of that folder, `YYYYMMDD-<suffix of the mode>`.
    pub(crate) folder: &'a str,
    /// The backup takes at least one character of the mode, active or archived.
    pub(crate) has_character: bool,
}

impl CopyTarget<'_> {
    /// Whether `collection` is left out of the backup: nothing was found yet, and its mode has
    /// no character.
    fn leaves_out(&self, collection: &Collection) -> bool {
        !self.has_character && collection.is_empty()
    }
}

/// What the copies of the dated collection and of the trophies of a mode did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DatedCopies {
    /// The copy of the dated collection.
    pub(crate) dated: CollectionCopy,
    /// The copy of the trophies.
    pub(crate) trophies: CollectionCopy,
}

/// What a mode keeps of one kind of collection file, for its copy.
struct Kept<T> {
    /// What it is, for the logs (`collection`, `dated collection`, `trophies`).
    what: &'static str,
    /// The name of its copy in the dated folder.
    file: &'static str,
    /// What is kept, none when there is nothing to copy; why it cannot be read otherwise.
    kept: Result<Option<T>, String>,
    /// The store logged already that it cannot be read.
    unreadable_logged: bool,
}

/// The `what` of `mode` that cannot be read for `reason`, so is not copied to `target`; logged
/// unless its store `logged` it already.
fn unreadable(
    what: &str,
    mode: GameMode,
    target: &Path,
    reason: &str,
    logged: bool,
) -> CollectionCopy {
    if !logged {
        tracing::warn!(
            "The {what} of {mode} cannot be read, not copied to the backup {}: {reason}",
            target.display()
        );
    }
    CollectionCopy::Unreadable
}

/// Copies `kept` into the dated folder of `to`, unless `is_copy` finds its copy there up to
/// date; written by `save`, which gives the size written. Counted in `report` as a file named
/// `<folder>/<file>`. A copy that failed is logged, and what cannot be read unless its store
/// logged it.
fn copy_one<T>(
    kept: Kept<T>,
    to: &CopyTarget<'_>,
    report: &mut CopyReport,
    is_copy: impl FnOnce(&Path, &T) -> bool,
    save: impl FnOnce(&Path, &T) -> io::Result<u64>,
) -> CollectionCopy {
    let Kept {
        what,
        file,
        kept,
        unreadable_logged,
    } = kept;
    let CopyTarget {
        mode,
        target,
        folder,
        ..
    } = *to;
    let value = match kept {
        Ok(None) => return CollectionCopy::Nothing,
        Err(reason) => return unreadable(what, mode, target, &reason, unreadable_logged),
        Ok(Some(value)) => value,
    };
    let path = target.join(file);
    if is_copy(&path, &value) {
        report.add_unchanged();
        return CollectionCopy::Unchanged;
    }
    let name = format!("{folder}/{file}");
    match save(&path, &value) {
        Ok(size) => {
            report.add_copied(&name, size);
            CollectionCopy::Copied
        }
        Err(error) => {
            tracing::warn!(
                "The {what} of {mode} could not be copied to the backup {}: {error}",
                target.display()
            );
            report.add_failed(CopyFailure {
                file: name,
                reason: error.to_string(),
                temporary_left: None,
            });
            CollectionCopy::Failed
        }
    }
}

/// Copies the collection of `to.mode`, as `collections` knows it (read with `clock`), into the
/// dated folder of `to`, as `collection.json` (see [`copy_one`]), unless it is left out
/// ([`CopyTarget::leaves_out`]).
pub(crate) fn copy_collection(
    collections: &SharedCollections,
    clock: &dyn Clock,
    to: &CopyTarget<'_>,
    report: &mut CopyReport,
) -> CollectionCopy {
    // only the global collection is read: the setting of the dated collections does not matter
    let kept = match collections.service(clock, false).current(to.mode) {
        LoadedCollection::NotStarted => Ok(None),
        LoadedCollection::Started(collection) if to.leaves_out(&collection) => {
            return CollectionCopy::LeftOut;
        }
        LoadedCollection::Started(collection) => Ok(Some(collection)),
        LoadedCollection::Unreadable { reason } => Err(reason),
    };
    let copies = &*collections.copies;
    copy_one(
        Kept {
            what: "collection",
            file: COPY_FILE,
            kept,
            unreadable_logged: false,
        },
        to,
        report,
        |file, collection| copies.load_copy(file) == LoadedCollection::Started(collection.clone()),
        |file, collection| copies.save_copy(file, collection),
    )
}

/// Copies the dated collection of `to.mode`, as `dated` keeps it, into the dated folder of `to`
/// through `copies`, as `collection-dated.json` (see [`copy_one`]), unless it is left out
/// ([`CopyTarget::leaves_out`]).
fn copy_dated_collection(
    dated: &dyn DatedCollectionStore,
    copies: &dyn CollectionCopyStore,
    to: &CopyTarget<'_>,
    report: &mut CopyReport,
) -> CollectionCopy {
    let kept = match dated.load_dated(to.mode) {
        LoadedDatedCollection::Absent => Ok(None),
        LoadedDatedCollection::Kept(dated) if to.leaves_out(dated.collection()) => {
            return CollectionCopy::LeftOut;
        }
        LoadedDatedCollection::Kept(collection) => Ok(Some(collection)),
        LoadedDatedCollection::Unreadable { reason } => Err(reason),
    };
    copy_one(
        Kept {
            what: "dated collection",
            file: DATED_COPY_FILE,
            kept,
            unreadable_logged: true,
        },
        to,
        report,
        |file, collection| {
            copies.load_dated_copy(file) == LoadedDatedCollection::Kept(collection.clone())
        },
        |file, collection| copies.save_dated_copy(file, collection),
    )
}

/// Copies the dated collection and the trophies of `to.mode`, as `dated` keeps them, into the
/// dated folder of `to` through `copies`, as `collection-dated.json` and
/// `collection-trophies.json` (see [`copy_one`]). Nothing is copied when there is no dated
/// collection, nor when there is no trophy, nor of a dated collection left out. What cannot be
/// read is logged by the store.
pub(crate) fn copy_dated_collections(
    dated: &dyn DatedCollectionStore,
    copies: &dyn CollectionCopyStore,
    to: &CopyTarget<'_>,
    report: &mut CopyReport,
) -> DatedCopies {
    let dated_copy = copy_dated_collection(dated, copies, to, report);
    let kept = dated
        .trophies(to.mode)
        .map(|trophies| (!trophies.is_empty()).then_some(trophies));
    let trophies_copy = copy_one(
        Kept {
            what: "trophies",
            file: TROPHIES_COPY_FILE,
            kept,
            unreadable_logged: true,
        },
        to,
        report,
        |file, trophies| copies.load_trophies_copy(file).as_ref() == Ok(trophies),
        |file, trophies| copies.save_trophies_copy(file, trophies),
    );
    DatedCopies {
        dated: dated_copy,
        trophies: trophies_copy,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::Warlock;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{CollectionCopy, CopyTarget, DatedCopies, copy_dated_collections};
    use crate::backup::{CopyFailure, CopyReport};
    use crate::collection::dated_collection::DatedCollection;
    use crate::collection::mode_collection::{Collection, Recording, Sighting};
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::collection::trophy::Trophy;
    use crate::testing::collection_store::{COPY_SIZE, FakeCollectionStore};
    use crate::testing::dated_collection_store::FakeDatedCollectionStore;
    use crate::testing::log_capture::captured;
    use crate::time::timestamp::Timestamp;

    /// Reign of the Warlock, softcore.
    const WARLOCK: GameMode = GameMode::new(Warlock, false);
    /// Its dated folder.
    const DAY: &str = "C:\\copies\\20261210-ROTW";
    /// The copy of its dated collection.
    const DATED_COPY: &str = "C:\\copies\\20261210-ROTW\\collection-dated.json";
    /// The copy of its trophies.
    const TROPHIES_COPY: &str = "C:\\copies\\20261210-ROTW\\collection-trophies.json";

    fn dated(millis: i64) -> DatedCollection {
        DatedCollection::start(
            Timestamp::from_millis(millis),
            StartSnapshot::new([], RuneCounts::default()),
        )
    }

    fn trophy(millis: i64) -> Trophy {
        Trophy::restore(
            Timestamp::from_millis(millis),
            Timestamp::from_millis(millis + 1),
            BTreeMap::new(),
        )
    }

    /// The dated collections of `dated` copied by `copies` into the dated folder of Reign of
    /// the Warlock, with the report and the logs.
    fn copied(
        dated: &FakeDatedCollectionStore,
        copies: &FakeCollectionStore,
    ) -> (DatedCopies, CopyReport, Vec<(Level, String)>) {
        copied_with(true, dated, copies)
    }

    /// Like [`copied`], the mode having a character or not.
    fn copied_with(
        has_character: bool,
        dated: &FakeDatedCollectionStore,
        copies: &FakeCollectionStore,
    ) -> (DatedCopies, CopyReport, Vec<(Level, String)>) {
        let mut report = CopyReport::default();
        let target = CopyTarget {
            mode: WARLOCK,
            target: Path::new(DAY),
            folder: "20261210-ROTW",
            has_character,
        };
        let (done, logs) = captured(|| copy_dated_collections(dated, copies, &target, &mut report));
        (done, report, logs)
    }

    #[tag(unit)]
    #[test]
    fn the_dated_collection_and_the_trophies_are_copied_next_to_the_collection() {
        let dated_store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, dated(1))
            .with_trophy(WARLOCK, trophy(0));
        let copies = FakeCollectionStore::default();
        let (done, report, logs) = copied(&dated_store, &copies);
        assert_eq!(
            done,
            DatedCopies {
                dated: CollectionCopy::Copied,
                trophies: CollectionCopy::Copied
            }
        );
        assert_eq!((report.copied, report.bytes), (2, 2 * COPY_SIZE));
        assert_eq!(
            report.names,
            "20261210-ROTW/collection-dated.json\n20261210-ROTW/collection-trophies.json"
        );
        assert_eq!(copies.dated_copy(DATED_COPY), Some(dated(1)));
        assert_eq!(copies.trophies_copy(TROPHIES_COPY), Some(vec![trophy(0)]));
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn nothing_is_copied_without_a_dated_collection_nor_a_trophy() {
        let copies = FakeCollectionStore::default();
        let (done, report, logs) = copied(&FakeDatedCollectionStore::default(), &copies);
        assert_eq!(
            done,
            DatedCopies {
                dated: CollectionCopy::Nothing,
                trophies: CollectionCopy::Nothing
            }
        );
        assert!(!done.dated.fills_folder());
        assert!(!done.trophies.fills_folder());
        assert_eq!(report, CopyReport::default());
        assert_eq!(copies.copy_files(), Vec::<PathBuf>::new());
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn without_a_character_an_empty_dated_collection_is_left_out_and_the_trophies_are_copied() {
        let dated_store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, dated(1))
            .with_trophy(WARLOCK, trophy(0));
        let copies = FakeCollectionStore::default().with_dated_copy(DATED_COPY, dated(1));
        let (done, report, logs) = copied_with(false, &dated_store, &copies);
        assert_eq!(
            done,
            DatedCopies {
                dated: CollectionCopy::LeftOut,
                trophies: CollectionCopy::Copied
            }
        );
        assert!(!done.dated.fills_folder());
        assert_eq!(report.names, "20261210-ROTW/collection-trophies.json");
        assert_eq!(report.unchanged, 0);
        assert_eq!(copies.dated_copy(DATED_COPY), Some(dated(1)));
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn without_a_character_a_dated_collection_with_a_find_is_copied() {
        let mut collection = Collection::start(Timestamp::from_millis(1));
        collection.record(
            Sighting::scan("set:7", Timestamp::from_millis(2)),
            Recording::AfterStart,
        );
        let found = DatedCollection::restore(
            collection,
            StartSnapshot::new([], RuneCounts::default()),
            None,
            Vec::new(),
        );
        let dated_store = FakeDatedCollectionStore::default().with_dated(WARLOCK, found.clone());
        let copies = FakeCollectionStore::default();
        let (done, _, _) = copied_with(false, &dated_store, &copies);
        assert_eq!(done.dated, CollectionCopy::Copied);
        assert_eq!(copies.dated_copy(DATED_COPY), Some(found));
    }

    #[tag(unit)]
    #[test]
    fn copies_of_the_day_already_up_to_date_are_unchanged() {
        let dated_store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, dated(1))
            .with_trophy(WARLOCK, trophy(0));
        let copies = FakeCollectionStore::default()
            .with_dated_copy(DATED_COPY, dated(1))
            .with_trophies_copy(TROPHIES_COPY, vec![trophy(0)])
            .unwritable_copies();
        let (done, report, _) = copied(&dated_store, &copies);
        assert_eq!(
            done,
            DatedCopies {
                dated: CollectionCopy::Unchanged,
                trophies: CollectionCopy::Unchanged
            }
        );
        assert_eq!((report.copied, report.unchanged), (0, 2));
        // changed since the copy of the day
        let changed = FakeCollectionStore::default()
            .with_dated_copy(DATED_COPY, dated(0))
            .with_trophies_copy(TROPHIES_COPY, vec![]);
        let (done, report, _) = copied(&dated_store, &changed);
        assert_eq!(done.dated, CollectionCopy::Copied);
        assert_eq!(done.trophies, CollectionCopy::Copied);
        assert_eq!(report.copied, 2);
        assert_eq!(changed.dated_copy(DATED_COPY), Some(dated(1)));
    }

    #[tag(unit)]
    #[test]
    fn unreadable_dated_collection_and_trophies_are_not_copied_and_keep_the_copies_of_the_day() {
        let dated_store = FakeDatedCollectionStore::default()
            .unreadable_dated(WARLOCK, "bad json")
            .unreadable_trophies(WARLOCK, "locked");
        let copies = FakeCollectionStore::default()
            .with_dated_copy(DATED_COPY, dated(1))
            .with_trophies_copy(TROPHIES_COPY, vec![trophy(0)]);
        let (done, report, logs) = copied(&dated_store, &copies);
        assert_eq!(
            done,
            DatedCopies {
                dated: CollectionCopy::Unreadable,
                trophies: CollectionCopy::Unreadable
            }
        );
        assert!(!done.dated.fills_folder());
        assert_eq!(report, CopyReport::default());
        assert_eq!(copies.dated_copy(DATED_COPY), Some(dated(1)));
        assert_eq!(copies.trophies_copy(TROPHIES_COPY), Some(vec![trophy(0)]));
        // the store logs what it cannot read, at each read
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn copies_that_fail_are_failures_of_the_backup() {
        let dated_store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, dated(1))
            .with_trophy(WARLOCK, trophy(0));
        let copies = FakeCollectionStore::default().unwritable_copies();
        let (done, report, logs) = copied(&dated_store, &copies);
        assert_eq!(
            done,
            DatedCopies {
                dated: CollectionCopy::Failed,
                trophies: CollectionCopy::Failed
            }
        );
        assert!(done.dated.fills_folder());
        assert_eq!((report.copied, report.failed), (0, 2));
        assert_eq!(
            report.failures,
            ["collection-dated.json", "collection-trophies.json"].map(|file| CopyFailure {
                file: format!("20261210-ROTW/{file}"),
                reason: "backup disk full".to_owned(),
                temporary_left: None,
            })
        );
        assert_eq!(
            logs,
            [
                (
                    Level::WARN,
                    format!(
                        "The dated collection of Reign of the Warlock, softcore could not be \
                         copied to the backup {DAY}: backup disk full"
                    )
                ),
                (
                    Level::WARN,
                    format!(
                        "The trophies of Reign of the Warlock, softcore could not be copied to \
                         the backup {DAY}: backup disk full"
                    )
                ),
            ]
        );
    }
}
