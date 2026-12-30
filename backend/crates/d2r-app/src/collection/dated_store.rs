//! Port to the dated collections and the trophies of the data folder, one set per game mode;
//! the adapter lives in `d2r-infra`. It is apart from `collection_store`: the global collection
//! keeps its port as it is, and the dated collections have a life of their own (deleted by the
//! user, turned into trophies).

use std::io;
use std::path::Path;

use d2r_core::game_mode::GameMode;

use crate::collection::dated_collection::DatedCollection;
use crate::collection::trophy::Trophy;

/// The dated collection of a game mode, as the store holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadedDatedCollection {
    /// No dated collection is kept for this mode.
    Absent,
    /// The dated collection kept, in progress or complete.
    Kept(DatedCollection),
    /// The dated collection is kept but cannot be read; never overwritten nor deleted
    /// silently.
    Unreadable {
        /// Why it cannot be read (for the logs).
        reason: String,
    },
}

/// Reading and writing of the dated collections and of the trophies. Each game mode has its
/// own: a write for `mode` never touches another mode, nor its global collection.
pub trait DatedCollectionStore {
    /// The dated collection of `mode`. One that cannot be read is logged as a warning.
    fn load_dated(&self, mode: GameMode) -> LoadedDatedCollection;

    /// Writes `dated` as the dated collection of `mode`, replacing the one kept; written whole
    /// or not at all.
    fn save_dated(&self, mode: GameMode, dated: &DatedCollection) -> io::Result<()>;

    /// Deletes the dated collection of `mode`, readable or not. Whether there was one.
    fn delete_dated(&self, mode: GameMode) -> io::Result<bool>;

    /// Copies the file of the dated collection of `mode`, as it is (readable or not), to the
    /// new file `to`, creating its folders; refused with
    /// `io::ErrorKind::AlreadyExists` when `to` exists. Whether there was a file
    /// to copy.
    fn set_aside_dated(&self, mode: GameMode, to: &Path) -> io::Result<bool>;

    /// The trophies of `mode`, sorted by start date; why they cannot be read otherwise, logged
    /// as a warning.
    fn trophies(&self, mode: GameMode) -> Result<Vec<Trophy>, String>;

    /// Writes `trophies` as the trophies of `mode`, replacing those kept, sorted by start
    /// date; written whole or not at all. The caller gives one trophy per start date.
    fn save_trophies(&self, mode: GameMode, trophies: &[Trophy]) -> io::Result<()>;

    /// Adds `trophy` to the trophies of `mode`, written whole or not at all. A trophy of the
    /// same start date is replaced, so that adding it again changes nothing. Refused when the
    /// trophies kept cannot be read: they are never overwritten.
    fn add_trophy(&self, mode: GameMode, trophy: &Trophy) -> io::Result<()>;
}

/// Keeps the complete dated collection `dated` of `mode` as a trophy, then deletes it. Whether
/// it was complete: a collection in progress is left as it is.
///
/// The complete collection is written first by the scan that completes it. The trophy is
/// added next, then the dated collection is deleted. A stop between two writes loses nothing:
/// the complete collection is still kept, and doing this again adds no second trophy. A
/// failure is logged as an error, unless the last try failed too (`failing`); the dated
/// collection is then kept.
pub fn keep_as_trophy(
    store: &dyn DatedCollectionStore,
    mode: GameMode,
    dated: &DatedCollection,
    failing: bool,
) -> io::Result<bool> {
    let Some(trophy) = Trophy::of(dated) else {
        return Ok(false);
    };
    store
        .add_trophy(mode, &trophy)
        .and_then(|()| store.delete_dated(mode))
        .map(|_| true)
        .inspect_err(|error| {
            if failing {
                tracing::debug!(
                    "The dated collection of {mode} still cannot be kept as a trophy: {error}"
                );
            } else {
                tracing::error!(
                    "The dated collection of {mode} cannot be kept as a trophy, it is kept as \
                     it is: {error}"
                );
            }
        })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::num::NonZeroU32;

    use d2r_core::collection_catalogue::Catalogue;
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{DatedCollectionStore, LoadedDatedCollection, keep_as_trophy};
    use crate::collection::dated_collection::{DatedCollection, SeenInMode};
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::collection::trophy::Trophy;
    use crate::scan::item_identities::SeenItem;
    use crate::scan::item_identity::ItemIdentity;
    use crate::testing::dated_collection_store::FakeDatedCollectionStore;
    use crate::testing::log_capture::captured;
    use crate::time::timestamp::Timestamp;

    const WARLOCK: GameMode = GameMode::new(GameKind::Warlock, false);

    fn at(minutes: i64) -> Timestamp {
        Timestamp::from_millis(minutes * 60_000)
    }

    fn catalogue() -> &'static Catalogue {
        Catalogue::game(GameKind::Warlock)
    }

    /// A dated collection started at `at(start)` whose scan at `at(start + 5)` saw `entries`
    /// entries of the catalogue.
    fn dated(start: i64, entries: usize) -> DatedCollection {
        let mut dated =
            DatedCollection::start(at(start), StartSnapshot::new([], RuneCounts::default()));
        let items: Vec<SeenItem<'_>> = (1..)
            .zip(catalogue().entries().iter().take(entries))
            .map(|(identifier, entry)| SeenItem {
                key: &entry.key,
                identity: ItemIdentity::Id(NonZeroU32::new(identifier).expect("not zero")),
            })
            .collect();
        let seen = SeenInMode {
            at: at(start + 5),
            chronicle: &[],
            items: &items,
            runes: Some(&RuneCounts::restore(BTreeMap::new())),
        };
        dated.record(&seen, catalogue());
        dated
    }

    fn complete(start: i64) -> DatedCollection {
        dated(start, catalogue().entries().len())
    }

    fn trophy(dated: &DatedCollection) -> Trophy {
        Trophy::of(dated).expect("complete")
    }

    #[tag(unit)]
    #[test]
    fn a_complete_dated_collection_becomes_a_trophy_and_is_deleted() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, complete(0))
            .with_trophy(WARLOCK, trophy(&complete(-100)));
        let (kept, logs) = captured(|| keep_as_trophy(&store, WARLOCK, &complete(0), false));
        assert!(kept.expect("kept"));
        assert_eq!(logs, []);
        assert_eq!(store.load_dated(WARLOCK), LoadedDatedCollection::Absent);
        assert_eq!(
            store.trophies(WARLOCK),
            Ok(vec![trophy(&complete(-100)), trophy(&complete(0))])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_in_progress_is_left_as_it_is() {
        let store = FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(0, 3));
        assert!(!keep_as_trophy(&store, WARLOCK, &dated(0, 3), false).expect("nothing"));
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(dated(0, 3))
        );
        assert_eq!(store.trophies(WARLOCK), Ok(vec![]));
    }

    #[tag(unit)]
    #[test]
    fn trophies_that_cannot_be_read_keep_the_dated_collection() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, complete(0))
            .unreadable_trophies(WARLOCK, "bad json");
        let (kept, logs) = captured(|| keep_as_trophy(&store, WARLOCK, &complete(0), false));
        assert!(kept.is_err());
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "The dated collection of Reign of the Warlock, softcore cannot be kept as a \
                 trophy, it is kept as it is: the trophies cannot be read: bad json"
                    .to_owned()
            )]
        );
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(complete(0))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failure_that_lasts_is_logged_for_debugging_only() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, complete(0))
            .unreadable_trophies(WARLOCK, "bad json");
        let (kept, logs) = captured(|| keep_as_trophy(&store, WARLOCK, &complete(0), true));
        assert!(kept.is_err());
        assert_eq!(
            logs,
            [(
                Level::DEBUG,
                "The dated collection of Reign of the Warlock, softcore still cannot be kept as \
                 a trophy: the trophies cannot be read: bad json"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_stop_before_the_deletion_loses_nothing_and_adds_no_second_trophy() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(WARLOCK, complete(0))
            .undeletable();
        let (kept, logs) = captured(|| keep_as_trophy(&store, WARLOCK, &complete(0), false));
        assert!(kept.is_err());
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "The dated collection of Reign of the Warlock, softcore cannot be kept as a \
                 trophy, it is kept as it is: file in use"
                    .to_owned()
            )]
        );
        // the trophy is added and the complete collection still kept
        assert_eq!(store.trophies(WARLOCK), Ok(vec![trophy(&complete(0))]));
        assert_eq!(
            store.load_dated(WARLOCK),
            LoadedDatedCollection::Kept(complete(0))
        );
        // done again: one trophy, and no dated collection left
        store.make_deletable();
        assert!(keep_as_trophy(&store, WARLOCK, &complete(0), false).expect("kept"));
        assert_eq!(store.trophies(WARLOCK), Ok(vec![trophy(&complete(0))]));
        assert_eq!(store.load_dated(WARLOCK), LoadedDatedCollection::Absent);
    }
}
