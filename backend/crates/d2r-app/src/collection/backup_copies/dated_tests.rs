//! The restore of a backup of the collection puts back the whole of the mode: the trophies of
//! the backup are added, and its dated collection is put back, kept or replaced as the user
//! chose; over fake stores of the collections and of the dated collections.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind::Warlock;
use d2r_test_tag::tag;
use tracing::Level;

use super::{CollectionCopyError, CopyRestore};
use crate::collection::collection_dto::{CollectionRestored, DatedOutcome};
use crate::collection::collection_service::SharedCollections;
use crate::collection::dated_collection::DatedCollection;
use crate::collection::dated_restore::DatedChoice;
use crate::collection::dated_service::DatedState;
use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use crate::collection::mode_collection::Collection;
use crate::collection::rune_counts::RuneCounts;
use crate::collection::start_snapshot::StartSnapshot;
use crate::collection::trophy::Trophy;
use crate::testing::clock::FakeClock;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::testing::log_capture::{Logged, captured};
use crate::time::timestamp::Timestamp;

/// Reign of the Warlock, softcore.
const WARLOCK: GameMode = GameMode::new(Warlock, false);

/// 2026-12-09 23:30 UTC: 2026-12-10 00:30 at UTC+1.
const T0: i64 = 1_796_859_000_000;

/// The dated folder of the backup.
const DAY: &str = "copies\\20261208-ROTW";
/// Its copy of the collection.
const COPY: &str = "copies\\20261208-ROTW\\collection.json";
/// Its copy of the dated collection.
const DATED_COPY: &str = "copies\\20261208-ROTW\\collection-dated.json";
/// Its copy of the trophies.
const TROPHIES_COPY: &str = "copies\\20261208-ROTW\\collection-trophies.json";
/// Where the collection replaced at [`T0`] is set aside.
const SET_ASIDE: &str = "data\\set-aside\\20261210\\collection-ROTW-003000.json";
/// Where the dated collection replaced at [`T0`] is set aside.
const DATED_SET_ASIDE: &str = "data\\set-aside\\20261210\\dated-collection-ROTW-003000.json";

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

/// The stores of a mode holding a collection, and a backup holding a collection, the dated
/// collection started at 50 and the trophies started at 10 and 20.
struct Stores {
    collections: FakeCollectionStore,
    dated: FakeDatedCollectionStore,
}

impl Stores {
    fn new() -> Self {
        Stores {
            collections: FakeCollectionStore::default()
                .with_collection(WARLOCK, Collection::start(Timestamp::from_millis(1)))
                .with_copy(COPY, Collection::start(Timestamp::from_millis(2)))
                .with_dated_copy(DATED_COPY, dated(50))
                .with_trophies_copy(TROPHIES_COPY, vec![trophy(10), trophy(20)]),
            dated: FakeDatedCollectionStore::default(),
        }
    }

    /// The collections of these stores.
    fn shared(&self) -> SharedCollections {
        SharedCollections::new(
            Arc::new(self.collections.clone()),
            Arc::new(self.collections.clone()),
            Arc::new(self.dated.clone()),
        )
    }

    /// The restore of the backup, the user's choice `dated`, by `collections`, with its logs.
    fn restored(
        collections: &SharedCollections,
        dated: Option<DatedChoice>,
    ) -> (Result<CollectionRestored, CollectionCopyError>, Vec<Logged>) {
        let clock = FakeClock::new(T0, 0).in_zone(|_| 3600);
        captured(|| {
            collections.restore_copy(
                &clock,
                CopyRestore {
                    mode: WARLOCK,
                    day: "20261208-ROTW",
                    folder: Some(Path::new(DAY)),
                    data_dir: Path::new("data"),
                    dated,
                },
            )
        })
    }
}

/// The dated collection of `collections` held in memory, as the Collection tab lists it.
fn held(collections: &SharedCollections) -> DatedState {
    let clock = FakeClock::new(T0, 0);
    collections
        .service(&clock, true)
        .dated_overview(WARLOCK)
        .dated
}

fn in_progress(millis: i64) -> DatedState {
    DatedState::InProgress {
        started_at: Timestamp::from_millis(millis),
        found: 0,
        paused: false,
        ended_at: None,
    }
}

fn info(text: &str) -> Logged {
    (Level::INFO, text.to_owned())
}

/// The log of the restore of the collection of the backup, none replaced before.
fn collection_restored() -> Logged {
    info(&format!(
        "Collection of Reign of the Warlock, softcore restored from the backup 20261208-ROTW: 0 \
         finds before, 0 finds after; the collection replaced set aside in {SET_ASIDE}"
    ))
}

#[tag(unit)]
#[test]
fn the_dated_collection_and_the_trophies_of_the_backup_are_put_back_when_the_mode_has_none() {
    let stores = Stores::new();
    let collections = stores.shared();
    // nothing is held in memory before the restore
    assert_eq!(held(&collections), DatedState::Absent);

    let (restored, logs) = Stores::restored(&collections, None);

    assert_eq!(
        restored,
        Ok(CollectionRestored {
            day: "20261208-ROTW".to_owned(),
            started_at: Timestamp::from_millis(2),
            found: 0,
            set_aside: Some(SET_ASIDE.to_owned()),
            dated: DatedOutcome::Restored,
            dated_set_aside: None,
            dated_won_as_trophy: false,
            trophies_added: 2,
        })
    );
    assert_eq!(
        stores.dated.load_dated(WARLOCK),
        LoadedDatedCollection::Kept(dated(50))
    );
    assert_eq!(held(&collections), in_progress(50));
    assert_eq!(
        stores.dated.trophies(WARLOCK),
        Ok(vec![trophy(10), trophy(20)])
    );
    assert_eq!(stores.dated.set_aside_files(), []);
    assert_eq!(
        logs,
        [
            info(
                "Trophies of Reign of the Warlock, softcore restored from the backup \
                 20261208-ROTW: 2 added"
            ),
            info(
                "Dated collection of Reign of the Warlock, softcore put back from the backup \
                 20261208-ROTW"
            ),
            collection_restored(),
        ]
    );
}

/// The refusal logged for a restore of the backup.
fn refused(why: &str) -> Logged {
    info(&format!(
        "Restore of the collection of Reign of the Warlock, softcore from the backup \
         20261208-ROTW refused: {why}"
    ))
}

#[tag(unit)]
#[test]
fn another_dated_collection_in_progress_is_neither_replaced_nor_kept_without_a_choice() {
    let mut stores = Stores::new();
    stores.dated = stores.dated.clone().with_dated(WARLOCK, dated(40));
    let collections = stores.shared();

    let (restored, logs) = Stores::restored(&collections, None);

    assert_eq!(restored, Err(CollectionCopyError::DatedChoiceRequired));
    assert_eq!(
        logs,
        [refused(
            "the backup holds another dated collection than the one in progress: a choice is \
             required"
        )]
    );
    // nothing changed
    assert_eq!(held(&collections), in_progress(40));
    assert_eq!(stores.dated.trophies(WARLOCK), Ok(vec![]));
    assert_eq!(stores.dated.writes(), 0);
    assert_eq!(stores.collections.set_aside_files(), []);
    assert_eq!(
        stores.collections.collection(WARLOCK),
        Some(Collection::start(Timestamp::from_millis(1)))
    );
}

#[tag(unit)]
#[test]
fn the_dated_collection_of_the_backup_replaces_the_one_in_progress_once_set_aside_if_chosen() {
    let mut stores = Stores::new();
    stores.dated = stores.dated.clone().with_dated(WARLOCK, dated(40));
    let collections = stores.shared();
    assert_eq!(held(&collections), in_progress(40));

    let (restored, logs) = Stores::restored(&collections, Some(DatedChoice::Replace));

    let restored = restored.expect("restored");
    assert_eq!(
        (restored.dated, restored.dated_set_aside.as_deref()),
        (DatedOutcome::Replaced, Some(DATED_SET_ASIDE))
    );
    assert_eq!(
        stores.dated.set_aside_files(),
        [(WARLOCK, PathBuf::from(DATED_SET_ASIDE))]
    );
    assert_eq!(
        stores.dated.load_dated(WARLOCK),
        LoadedDatedCollection::Kept(dated(50))
    );
    assert_eq!(held(&collections), in_progress(50));
    assert!(logs.contains(&info(&format!(
        "Dated collection of Reign of the Warlock, softcore replaced by the one of the backup \
         20261208-ROTW; the one in progress set aside in {DATED_SET_ASIDE}"
    ))));
}

#[tag(unit)]
#[test]
fn a_dated_collection_set_aside_in_the_same_second_as_another_takes_a_numbered_name() {
    let mut stores = Stores::new();
    stores.dated = stores.dated.clone().with_dated(WARLOCK, dated(40));
    // a version already set aside in that second, as a deletion just before does
    let taken = Path::new(DATED_SET_ASIDE);
    assert!(
        stores
            .dated
            .set_aside_dated(WARLOCK, taken)
            .expect("set aside")
    );
    let collections = stores.shared();

    let (restored, logs) = Stores::restored(&collections, Some(DatedChoice::Replace));

    let numbered = DATED_SET_ASIDE.replace(".json", "-2.json");
    let restored = restored.expect("restored");
    assert_eq!(restored.dated_set_aside, Some(numbered.clone()));
    assert_eq!(
        stores.dated.set_aside_files(),
        [taken, Path::new(&numbered)].map(|file| (WARLOCK, file.to_path_buf()))
    );
    assert_eq!(
        stores.dated.load_dated(WARLOCK),
        LoadedDatedCollection::Kept(dated(50))
    );
    assert!(logs.contains(&info(&format!(
        "Dated collection of Reign of the Warlock, softcore replaced by the one of the backup \
         20261208-ROTW; the one in progress set aside in {numbered}"
    ))));
}

#[tag(unit)]
#[test]
fn the_dated_collection_in_progress_is_kept_if_chosen_and_the_rest_is_restored() {
    let mut stores = Stores::new();
    stores.dated = stores.dated.clone().with_dated(WARLOCK, dated(40));
    let collections = stores.shared();

    let (restored, logs) = Stores::restored(&collections, Some(DatedChoice::Keep));

    let restored = restored.expect("restored");
    assert_eq!(
        (
            restored.dated,
            restored.dated_set_aside,
            restored.trophies_added
        ),
        (DatedOutcome::Kept, None, 2)
    );
    assert_eq!(stores.dated.set_aside_files(), []);
    assert_eq!(held(&collections), in_progress(40));
    assert_eq!(
        stores.dated.load_dated(WARLOCK),
        LoadedDatedCollection::Kept(dated(40))
    );
    assert_eq!(
        stores.collections.collection(WARLOCK),
        Some(Collection::start(Timestamp::from_millis(2)))
    );
    assert!(logs.contains(&info(
        "Dated collection of Reign of the Warlock, softcore in progress kept, as the user chose: \
         the one of the backup 20261208-ROTW is not put back"
    )));
}

#[tag(unit)]
#[test]
fn the_same_dated_collection_in_progress_is_replaced_without_a_choice() {
    let mut stores = Stores::new();
    let mut later = dated(50);
    later.pause(Timestamp::from_millis(60));
    stores.dated = stores.dated.clone().with_dated(WARLOCK, later);
    let collections = stores.shared();

    let (restored, _) = Stores::restored(&collections, None);

    assert_eq!(restored.expect("restored").dated, DatedOutcome::Replaced);
    assert_eq!(
        stores.dated.load_dated(WARLOCK),
        LoadedDatedCollection::Kept(dated(50))
    );
}

#[tag(unit)]
#[test]
fn a_dated_collection_whose_start_date_is_that_of_a_trophy_is_not_put_back() {
    let mut stores = Stores::new();
    stores.dated = stores.dated.clone().with_trophy(WARLOCK, trophy(50));
    let collections = stores.shared();

    let (restored, logs) = Stores::restored(&collections, None);

    let restored = restored.expect("restored");
    assert_eq!(
        (restored.dated, restored.trophies_added),
        (DatedOutcome::AlreadyTrophy, 2)
    );
    assert_eq!(
        stores.dated.load_dated(WARLOCK),
        LoadedDatedCollection::Absent
    );
    assert_eq!(
        stores.dated.trophies(WARLOCK),
        Ok(vec![trophy(10), trophy(20), trophy(50)])
    );
    assert!(logs.contains(&info(
        "Dated collection of the backup 20261208-ROTW not put back for Reign of the Warlock, \
         softcore: a trophy has its start date"
    )));
}

#[tag(unit)]
#[test]
fn trophies_of_the_mode_that_cannot_be_read_refuse_a_restore_that_brings_trophies() {
    let mut stores = Stores::new();
    stores.dated = stores
        .dated
        .clone()
        .unreadable_trophies(WARLOCK, "bad json");
    let collections = stores.shared();

    let (restored, logs) = Stores::restored(&collections, None);

    assert_eq!(
        restored,
        Err(CollectionCopyError::TrophiesUnreadable(
            "bad json".to_owned()
        ))
    );
    assert_eq!(
        logs,
        [refused("the trophies of the mode cannot be read: bad json")]
    );
    assert_eq!(stores.collections.set_aside_files(), []);
    assert_eq!(stores.dated.writes(), 0);
    assert_eq!(
        stores.collections.collection(WARLOCK),
        Some(Collection::start(Timestamp::from_millis(1)))
    );

    // a backup that brings neither trophies nor a dated collection does not read them
    let stores = Stores {
        collections: FakeCollectionStore::default()
            .with_copy(COPY, Collection::start(Timestamp::from_millis(2))),
        dated: FakeDatedCollectionStore::default().unreadable_trophies(WARLOCK, "bad json"),
    };
    let (restored, _) = Stores::restored(&stores.shared(), None);
    let restored = restored.expect("restored");
    assert_eq!(
        (restored.dated, restored.trophies_added),
        (DatedOutcome::None, 0)
    );

    // a backup that brings a dated collection alone, or trophies alone, reads them
    for collections in [
        FakeCollectionStore::default()
            .with_copy(COPY, Collection::start(Timestamp::from_millis(2)))
            .with_dated_copy(DATED_COPY, dated(50)),
        FakeCollectionStore::default()
            .with_copy(COPY, Collection::start(Timestamp::from_millis(2)))
            .with_trophies_copy(TROPHIES_COPY, vec![trophy(10)]),
    ] {
        let stores = Stores {
            collections,
            dated: FakeDatedCollectionStore::default().unreadable_trophies(WARLOCK, "bad json"),
        };
        let (restored, _) = Stores::restored(&stores.shared(), None);
        assert_eq!(
            restored,
            Err(CollectionCopyError::TrophiesUnreadable(
                "bad json".to_owned()
            ))
        );
    }
}

#[tag(unit)]
#[test]
fn a_dated_collection_or_trophies_of_the_backup_that_cannot_be_read_are_not_put_back() {
    let mut stores = Stores::new();
    stores.collections = stores
        .collections
        .clone()
        .unreadable_copy(DATED_COPY, "bad json")
        .unreadable_copy(TROPHIES_COPY, "locked");
    stores.dated = stores.dated.clone().with_dated(WARLOCK, dated(40));
    let collections = stores.shared();

    let (restored, logs) = Stores::restored(&collections, None);

    let restored = restored.expect("restored");
    assert_eq!(
        (restored.dated, restored.trophies_added),
        (DatedOutcome::Unreadable, 0)
    );
    assert_eq!(held(&collections), in_progress(40));
    assert_eq!(
        logs,
        [
            (
                Level::WARN,
                "The dated collection kept in the backup 20261208-ROTW cannot be read, it is not \
                 put back for Reign of the Warlock, softcore: bad json"
                    .to_owned()
            ),
            (
                Level::WARN,
                "The trophies kept in the backup 20261208-ROTW cannot be read, none is added to \
                 those of Reign of the Warlock, softcore: locked"
                    .to_owned()
            ),
            collection_restored(),
        ]
    );
}

#[tag(unit)]
#[test]
fn a_dated_collection_of_the_backup_that_cannot_be_read_leaves_the_one_in_progress_alone() {
    let mut stores = Stores::new();
    stores.collections = stores
        .collections
        .clone()
        .unreadable_copy(DATED_COPY, "bad json");
    stores.dated = stores.dated.clone().with_dated(WARLOCK, dated(40));
    let collections = stores.shared();

    let (restored, _) = Stores::restored(&collections, None);

    // the collection and the trophies are restored, the answer says the dated one is unreadable
    let restored = restored.expect("restored");
    assert_eq!(
        (
            restored.started_at,
            restored.dated,
            restored.dated_set_aside,
            restored.trophies_added
        ),
        (Timestamp::from_millis(2), DatedOutcome::Unreadable, None, 2)
    );
    assert_eq!(
        stores.collections.collection(WARLOCK),
        Some(Collection::start(Timestamp::from_millis(2)))
    );
    assert_eq!(
        stores.dated.trophies(WARLOCK),
        Ok(vec![trophy(10), trophy(20)])
    );
    // the dated collection in progress is untouched
    assert_eq!(stores.dated.set_aside_files(), []);
    assert_eq!(
        stores.dated.load_dated(WARLOCK),
        LoadedDatedCollection::Kept(dated(40))
    );
    assert_eq!(held(&collections), in_progress(40));
}

#[tag(unit)]
#[test]
fn a_dated_collection_in_progress_that_cannot_be_set_aside_is_not_replaced() {
    let mut stores = Stores::new();
    stores.dated = stores
        .dated
        .clone()
        .with_dated(WARLOCK, dated(40))
        .refusing_set_aside();
    let collections = stores.shared();

    let (restored, logs) = Stores::restored(&collections, Some(DatedChoice::Replace));

    assert_eq!(
        restored,
        Err(CollectionCopyError::DatedNotSetAside(
            "access denied".to_owned()
        ))
    );
    assert_eq!(
        logs,
        [(
            Level::ERROR,
            format!(
                "Restore of the collection of Reign of the Warlock, softcore from the backup \
                 20261208-ROTW failed: the dated collection in progress cannot be set aside in \
                 {DATED_SET_ASIDE}: access denied"
            )
        )]
    );
    assert_eq!(stores.dated.writes(), 0);
    assert_eq!(stores.dated.trophies(WARLOCK), Ok(vec![]));
    assert_eq!(held(&collections), in_progress(40));
}

#[tag(unit)]
#[test]
fn trophies_or_a_dated_collection_that_cannot_be_written_stop_the_restore() {
    // the trophies, written first
    let mut stores = Stores::new();
    stores.dated = stores.dated.clone().unwritable();
    let collections = stores.shared();
    let (restored, logs) = Stores::restored(&collections, None);
    assert_eq!(
        restored,
        Err(CollectionCopyError::Unwritable("disk full".to_owned()))
    );
    assert_eq!(
        logs,
        [(
            Level::ERROR,
            "Restore of the collection of Reign of the Warlock, softcore from the backup \
             20261208-ROTW failed: the trophies cannot be written: disk full"
                .to_owned()
        )]
    );
    assert_eq!(held(&collections), DatedState::Absent);

    // the dated collection, written next
    let stores = Stores {
        collections: FakeCollectionStore::default()
            .with_copy(COPY, Collection::start(Timestamp::from_millis(2)))
            .with_dated_copy(DATED_COPY, dated(50)),
        dated: FakeDatedCollectionStore::default().unwritable(),
    };
    let collections = stores.shared();
    let (restored, logs) = Stores::restored(&collections, None);
    assert_eq!(
        restored,
        Err(CollectionCopyError::Unwritable("disk full".to_owned()))
    );
    assert_eq!(
        logs,
        [(
            Level::ERROR,
            "Restore of the collection of Reign of the Warlock, softcore from the backup \
             20261208-ROTW failed: the dated collection cannot be written: disk full"
                .to_owned()
        )]
    );
    assert_eq!(held(&collections), DatedState::Absent);
    assert_eq!(stores.collections.collection(WARLOCK), None);

    // the collection, written last: the memory follows what was written
    let mut stores = Stores::new();
    stores.collections = stores.collections.clone().unwritable();
    let collections = stores.shared();
    let (restored, _) = Stores::restored(&collections, None);
    assert_eq!(
        restored,
        Err(CollectionCopyError::Unwritable("disk full".to_owned()))
    );
    assert_eq!(held(&collections), in_progress(50));
}

/// The log of the end of the dated collection in progress, won as a trophy of the backup.
fn ended(set_aside: &str) -> Logged {
    info(&format!(
        "Dated collection of Reign of the Warlock, softcore in progress ended: a trophy of the \
         backup 20261208-ROTW has its start date; the one in progress set aside in {set_aside}"
    ))
}

/// The stores of a mode whose dated collection in progress started at `current`, and of a
/// backup holding the trophies started at 10 and 20 and the dated collection `brought`.
fn winning(current: i64, brought: LoadedDatedCollection) -> Stores {
    let mut collections = FakeCollectionStore::default()
        .with_collection(WARLOCK, Collection::start(Timestamp::from_millis(1)))
        .with_copy(COPY, Collection::start(Timestamp::from_millis(2)))
        .with_trophies_copy(TROPHIES_COPY, vec![trophy(10), trophy(20)]);
    collections = match brought {
        LoadedDatedCollection::Absent => collections,
        LoadedDatedCollection::Kept(dated) => collections.with_dated_copy(DATED_COPY, dated),
        LoadedDatedCollection::Unreadable { reason } => {
            collections.unreadable_copy(DATED_COPY, &reason)
        }
    };
    Stores {
        collections,
        dated: FakeDatedCollectionStore::default().with_dated(WARLOCK, dated(current)),
    }
}

#[tag(unit)]
#[test]
fn a_trophy_of_the_backup_ends_the_dated_collection_in_progress_it_already_won() {
    let unreadable = LoadedDatedCollection::Unreadable {
        reason: "bad json".to_owned(),
    };
    // nothing brought, one that cannot be read, or the same one: none is put back
    for (brought, outcome) in [
        (LoadedDatedCollection::Absent, DatedOutcome::None),
        (unreadable, DatedOutcome::Unreadable),
        (
            LoadedDatedCollection::Kept(dated(20)),
            DatedOutcome::AlreadyTrophy,
        ),
    ] {
        let stores = winning(20, brought);
        let collections = stores.shared();
        assert_eq!(held(&collections), in_progress(20));

        // no choice is asked: the one in progress is already a trophy
        let (restored, logs) = Stores::restored(&collections, None);

        let restored = restored.expect("restored");
        assert_eq!(
            (
                restored.dated,
                restored.dated_set_aside.as_deref(),
                restored.dated_won_as_trophy,
                restored.trophies_added
            ),
            (outcome, Some(DATED_SET_ASIDE), true, 2)
        );
        assert_eq!(
            stores.dated.set_aside_files(),
            [(WARLOCK, PathBuf::from(DATED_SET_ASIDE))]
        );
        assert_eq!(
            stores.dated.load_dated(WARLOCK),
            LoadedDatedCollection::Absent
        );
        assert_eq!(held(&collections), DatedState::Absent);
        assert_eq!(
            stores.dated.trophies(WARLOCK),
            Ok(vec![trophy(10), trophy(20)])
        );
        assert_eq!(
            stores.collections.collection(WARLOCK),
            Some(Collection::start(Timestamp::from_millis(2)))
        );
        assert!(logs.contains(&ended(DATED_SET_ASIDE)), "{logs:?}");
    }
}

#[tag(unit)]
#[test]
fn a_dated_collection_of_the_backup_takes_the_place_of_the_one_in_progress_it_ended() {
    let stores = winning(10, LoadedDatedCollection::Kept(dated(50)));
    let collections = stores.shared();

    let (restored, logs) = Stores::restored(&collections, None);

    let restored = restored.expect("restored");
    assert_eq!(
        (
            restored.dated,
            restored.dated_set_aside.as_deref(),
            restored.dated_won_as_trophy
        ),
        (DatedOutcome::Restored, Some(DATED_SET_ASIDE), true)
    );
    assert_eq!(
        stores.dated.set_aside_files(),
        [(WARLOCK, PathBuf::from(DATED_SET_ASIDE))]
    );
    assert_eq!(
        stores.dated.load_dated(WARLOCK),
        LoadedDatedCollection::Kept(dated(50))
    );
    assert_eq!(held(&collections), in_progress(50));
    assert_eq!(
        logs,
        [
            info(
                "Trophies of Reign of the Warlock, softcore restored from the backup \
                 20261208-ROTW: 2 added"
            ),
            ended(DATED_SET_ASIDE),
            info(
                "Dated collection of Reign of the Warlock, softcore put back from the backup \
                 20261208-ROTW"
            ),
            collection_restored(),
        ]
    );
}

#[tag(unit)]
#[test]
fn a_dated_collection_already_won_that_cannot_be_set_aside_stops_the_restore() {
    let mut stores = winning(10, LoadedDatedCollection::Absent);
    stores.dated = stores.dated.clone().refusing_set_aside();
    let collections = stores.shared();

    let (restored, _) = Stores::restored(&collections, None);

    assert_eq!(
        restored,
        Err(CollectionCopyError::DatedNotSetAside(
            "access denied".to_owned()
        ))
    );
    assert_eq!(stores.dated.writes(), 0);
    assert_eq!(stores.dated.trophies(WARLOCK), Ok(vec![]));
    assert_eq!(held(&collections), in_progress(10));
    assert_eq!(
        stores.collections.collection(WARLOCK),
        Some(Collection::start(Timestamp::from_millis(1)))
    );
}

#[tag(unit)]
#[test]
fn a_dated_collection_already_won_that_cannot_be_deleted_stops_the_restore() {
    let mut stores = winning(10, LoadedDatedCollection::Absent);
    stores.dated = stores.dated.clone().undeletable();
    let collections = stores.shared();

    let (restored, logs) = Stores::restored(&collections, None);

    assert_eq!(
        restored,
        Err(CollectionCopyError::Unwritable("file in use".to_owned()))
    );
    assert_eq!(
        logs.last(),
        Some(&(
            Level::ERROR,
            "Restore of the collection of Reign of the Warlock, softcore from the backup \
             20261208-ROTW failed: the dated collection in progress cannot be deleted: file in \
             use"
            .to_owned()
        ))
    );
    // the trophies are written, the one in progress stays, the collection is not restored
    assert_eq!(
        stores.dated.trophies(WARLOCK),
        Ok(vec![trophy(10), trophy(20)])
    );
    assert_eq!(held(&collections), in_progress(10));
    assert_eq!(
        stores.collections.collection(WARLOCK),
        Some(Collection::start(Timestamp::from_millis(1)))
    );
}
