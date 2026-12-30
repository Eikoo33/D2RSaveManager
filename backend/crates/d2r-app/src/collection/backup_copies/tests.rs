//! The copies of a collection listed and restored, over a fake store of the collections.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind::Warlock;
use d2r_test_tag::tag;
use tracing::Level;

use super::{
    CollectionCopyError, CopyRestore, restore_refused_while_running, set_aside_in_free_file,
};
use crate::collection::collection_dto::{CollectionBackup, CollectionRestored, DatedOutcome};
use crate::collection::collection_service::SharedCollections;
use crate::collection::collection_store::LoadedCollection;
use crate::collection::dated_collection::DatedCollection;
use crate::collection::mode_collection::{Collection, Recording, Sighting};
use crate::collection::rune_counts::RuneCounts;
use crate::collection::start_snapshot::StartSnapshot;
use crate::collection::trophy::Trophy;
use crate::exclusive_work::ExclusiveWork;
use crate::storage_layout::DatedFolder;
use crate::testing::clock::FakeClock;
use crate::testing::collection_store::FakeCollectionStore;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::testing::log_capture::captured;
use crate::time::timestamp::Timestamp;

/// Reign of the Warlock, softcore.
const WARLOCK: GameMode = GameMode::new(Warlock, false);

/// 2026-12-09 23:30 UTC: 2026-12-10 00:30 at UTC+1.
const T0: i64 = 1_796_859_000_000;

/// The dated folder of a copy.
const DAY: &str = "copies\\20261208-ROTW";
/// Its copy of the collection.
const COPY: &str = "copies\\20261208-ROTW\\collection.json";
/// The data folder.
const DATA: &str = "data";
/// Where the collection replaced at [`T0`] is set aside.
const SET_ASIDE: &str = "data\\set-aside\\20261210\\collection-ROTW-003000.json";

/// A collection started at `millis` with the first `found` runes found, novelties, and an
/// entry outside the catalogue.
fn collection(millis: i64, found: usize) -> Collection {
    let mut collection = Collection::start(Timestamp::from_millis(millis));
    for rune in 1..=found {
        let key = format!("rune:r{rune:02}");
        collection.record(
            Sighting::scan(key, Timestamp::from_millis(millis)),
            Recording::AfterStart,
        );
    }
    collection.record(
        Sighting::scan("unique:99999", Timestamp::from_millis(millis)),
        Recording::AfterStart,
    );
    collection
}

/// The dated folder `day` of the copies, of date `date`.
fn folder(day: &str, date: &str) -> DatedFolder {
    DatedFolder {
        day: day.rsplit('\\').next().expect("a name").to_owned(),
        date: date.to_owned(),
        path: PathBuf::from(day),
    }
}

#[tag(unit)]
#[test]
fn the_copies_of_the_dated_folders_are_listed_in_their_order_readable_or_not() {
    let store = FakeCollectionStore::default()
        .with_copy("copies\\20261210-ROTW\\collection.json", collection(7, 3))
        .with_dated_copy(
            "copies\\20261210-ROTW\\collection-dated.json",
            DatedCollection::start(
                Timestamp::from_millis(8),
                StartSnapshot::new([], RuneCounts::default()),
            ),
        )
        .with_trophies_copy(
            "copies\\20261210-ROTW\\collection-trophies.json",
            vec![Trophy::restore(
                Timestamp::from_millis(1),
                Timestamp::from_millis(2),
                BTreeMap::new(),
            )],
        )
        .unreadable_copy(COPY, "bad json")
        .unreadable_copy("copies\\20261208-ROTW\\collection-dated.json", "bad json")
        .unreadable_copy(
            "copies\\20261208-ROTW\\collection-trophies.json",
            "bad json",
        );
    let folders = vec![
        folder("copies\\20261210-ROTW", "2026-12-10"),
        folder("copies\\20261209-ROTW", "2026-12-09"),
        folder(DAY, "2026-12-08"),
    ];
    assert_eq!(
        shared(&store).list_copies(folders, WARLOCK),
        [
            CollectionBackup {
                day: "20261210-ROTW".to_owned(),
                date: "2026-12-10".to_owned(),
                readable: true,
                started_at: Some(Timestamp::from_millis(7)),
                found: Some(3),
                dated_started_at: Some(Timestamp::from_millis(8)),
                dated_unreadable: false,
                trophies: Some(1),
                current_won_as_trophy: false,
            },
            CollectionBackup {
                day: "20261208-ROTW".to_owned(),
                date: "2026-12-08".to_owned(),
                readable: false,
                started_at: None,
                found: None,
                dated_started_at: None,
                dated_unreadable: true,
                trophies: None,
                current_won_as_trophy: false,
            },
        ]
    );
}

#[tag(unit)]
#[test]
fn a_copy_says_when_one_of_its_trophies_ends_the_dated_collection_in_progress() {
    let trophy = |millis| {
        vec![Trophy::restore(
            Timestamp::from_millis(millis),
            Timestamp::from_millis(millis + 1),
            BTreeMap::new(),
        )]
    };
    let store = FakeCollectionStore::default()
        .with_copy("copies\\20261210-ROTW\\collection.json", collection(7, 3))
        .with_trophies_copy("copies\\20261210-ROTW\\collection-trophies.json", trophy(8))
        .with_copy("copies\\20261209-ROTW\\collection.json", collection(7, 3))
        .with_trophies_copy("copies\\20261209-ROTW\\collection-trophies.json", trophy(9))
        .with_copy(COPY, collection(7, 3))
        .unreadable_copy("copies\\20261208-ROTW\\collection-trophies.json", "bad")
        // a copy that cannot be read is never restored: it ends nothing
        .unreadable_copy("copies\\20261207-ROTW\\collection.json", "bad")
        .with_trophies_copy("copies\\20261207-ROTW\\collection-trophies.json", trophy(8));
    let in_progress = DatedCollection::start(
        Timestamp::from_millis(8),
        StartSnapshot::new([], RuneCounts::default()),
    );
    let dated = FakeDatedCollectionStore::default().with_dated(WARLOCK, in_progress);
    let collections = SharedCollections::new(
        Arc::new(store.clone()),
        Arc::new(store.clone()),
        Arc::new(dated),
    );
    let folders = vec![
        folder("copies\\20261210-ROTW", "2026-12-10"),
        folder("copies\\20261209-ROTW", "2026-12-09"),
        folder(DAY, "2026-12-08"),
        folder("copies\\20261207-ROTW", "2026-12-07"),
    ];
    let won: Vec<_> = collections
        .list_copies(folders.clone(), WARLOCK)
        .iter()
        .map(|copy| copy.current_won_as_trophy)
        .collect();
    assert_eq!(won, [true, false, false, false]);
    // no dated collection in progress: none is won
    let won: Vec<_> = shared(&store)
        .list_copies(folders, WARLOCK)
        .iter()
        .map(|copy| copy.current_won_as_trophy)
        .collect();
    assert_eq!(won, [false, false, false, false]);
}

/// The collections of `store`.
fn shared(store: &FakeCollectionStore) -> SharedCollections {
    SharedCollections::new(
        Arc::new(store.clone()),
        Arc::new(store.clone()),
        Arc::new(FakeDatedCollectionStore::default()),
    )
}

/// The clock of [`T0`], at UTC+1.
fn clock() -> FakeClock {
    FakeClock::new(T0, 0).in_zone(|_| 3600)
}

/// The restore of the copy of [`DAY`], found or not.
fn restore(found: bool) -> CopyRestore<'static> {
    CopyRestore {
        mode: WARLOCK,
        day: "20261208-ROTW",
        folder: found.then_some(Path::new(DAY)),
        data_dir: Path::new(DATA),
        dated: None,
    }
}

#[tag(unit)]
#[test]
fn a_copy_restored_replaces_the_collection_kept_and_held_once_the_current_one_is_set_aside() {
    let store = FakeCollectionStore::default()
        .with_collection(WARLOCK, collection(1, 5))
        .with_copy(COPY, collection(2, 3));
    let collections = shared(&store);
    // the collection is held in memory before the restore
    let clock = clock();
    assert_eq!(collections.service(&clock, true).novelties(WARLOCK), 5);
    let (restored, logs) = captured(|| collections.restore_copy(&clock, restore(true)));
    assert_eq!(
        restored,
        Ok(CollectionRestored {
            day: "20261208-ROTW".to_owned(),
            started_at: Timestamp::from_millis(2),
            found: 3,
            set_aside: Some(SET_ASIDE.to_owned()),
            dated: DatedOutcome::None,
            dated_set_aside: None,
            dated_won_as_trophy: false,
            trophies_added: 0,
        })
    );
    assert_eq!(
        store.set_aside_files(),
        [(WARLOCK, PathBuf::from(SET_ASIDE))]
    );
    assert_eq!(store.collection(WARLOCK), Some(collection(2, 3)));
    assert_eq!(
        collections.service(&clock, true).current(WARLOCK),
        LoadedCollection::Started(collection(2, 3))
    );
    assert_eq!(collections.service(&clock, true).novelties(WARLOCK), 3);
    assert_eq!(
        logs,
        [(
            Level::INFO,
            format!(
                "Collection of Reign of the Warlock, softcore restored from the backup \
                 20261208-ROTW: 5 finds before, 3 finds after; the collection replaced set \
                 aside in {SET_ASIDE}"
            )
        )]
    );
}

#[tag(unit)]
#[test]
fn collections_replaced_in_the_same_second_are_set_aside_under_numbered_names() {
    let store = FakeCollectionStore::default()
        .with_collection(WARLOCK, collection(1, 5))
        .with_copy(COPY, collection(2, 3));
    let collections = shared(&store);
    let clock = clock();
    collections
        .restore_copy(&clock, restore(true))
        .expect("the first restored");
    let numbered = |number: u32| SET_ASIDE.replace(".json", &format!("-{number}.json"));
    for number in [2, 3] {
        let (restored, logs) = captured(|| collections.restore_copy(&clock, restore(true)));
        assert_eq!(
            restored.expect("restored").set_aside,
            Some(numbered(number))
        );
        assert_eq!(
            logs,
            [(
                Level::INFO,
                format!(
                    "Collection of Reign of the Warlock, softcore restored from the backup \
                     20261208-ROTW: 3 finds before, 3 finds after; the collection replaced set \
                     aside in {}",
                    numbered(number)
                )
            )]
        );
    }
    assert_eq!(
        store.set_aside_files(),
        [SET_ASIDE.to_owned(), numbered(2), numbered(3)].map(|file| (WARLOCK, file.into()))
    );
}

#[tag(unit)]
#[test]
fn the_names_of_a_second_stop_at_the_hundredth_with_the_refusal_of_the_store() {
    let tried = Mutex::new(Vec::new());
    let (file, copied) =
        set_aside_in_free_file(Path::new(DATA), &clock(), "collection-ROTW", &|file| {
            let mut tried = tried.lock().expect("tried");
            // a test that fails rather than a loop that never ends
            assert!(tried.len() < 100, "a 101st name tried: {}", file.display());
            tried.push(file.to_path_buf());
            Err(io::ErrorKind::AlreadyExists.into())
        });
    let last = SET_ASIDE.replace(".json", "-100.json");
    assert_eq!(file, PathBuf::from(&last));
    assert_eq!(
        copied.expect_err("refused").kind(),
        io::ErrorKind::AlreadyExists
    );
    let tried = tried.into_inner().expect("tried");
    assert_eq!(tried.len(), 100);
    assert_eq!(tried[0], PathBuf::from(SET_ASIDE));
    assert_eq!(tried[99], PathBuf::from(last));
}

#[tag(unit)]
#[test]
fn a_refusal_of_the_store_other_than_an_existing_file_tries_no_other_name() {
    let tried = Mutex::new(Vec::new());
    let (file, copied) =
        set_aside_in_free_file(Path::new(DATA), &clock(), "collection-ROTW", &|file| {
            let mut tried = tried.lock().expect("tried");
            assert!(tried.is_empty(), "another name tried: {}", file.display());
            tried.push(file.to_path_buf());
            Err(io::Error::other("data disk full"))
        });
    assert_eq!(file, PathBuf::from(SET_ASIDE));
    assert_eq!(copied.expect_err("refused").to_string(), "data disk full");
    assert_eq!(
        tried.into_inner().expect("tried"),
        [PathBuf::from(SET_ASIDE)]
    );
}

#[tag(unit)]
#[test]
fn a_copy_restored_in_place_of_no_collection_or_of_an_unreadable_one() {
    let store = FakeCollectionStore::default().with_copy(COPY, collection(2, 3));
    let clock = clock();
    let (restored, logs) = captured(|| shared(&store).restore_copy(&clock, restore(true)));
    assert_eq!(restored.expect("restored").set_aside, None);
    assert_eq!(store.set_aside_files(), []);
    assert_eq!(store.collection(WARLOCK), Some(collection(2, 3)));
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "Collection of Reign of the Warlock, softcore restored from the backup \
             20261208-ROTW: not started before, 3 finds after; no collection replaced"
                .to_owned()
        )]
    );
    let unreadable = FakeCollectionStore::default()
        .unreadable(WARLOCK, "bad json")
        .with_copy(COPY, collection(2, 3));
    let (restored, logs) = captured(|| shared(&unreadable).restore_copy(&clock, restore(true)));
    assert_eq!(
        restored.expect("restored").set_aside.as_deref(),
        Some(SET_ASIDE)
    );
    assert_eq!(unreadable.collection(WARLOCK), Some(collection(2, 3)));
    assert!(
        logs[0].1.contains(": unreadable before, 3 finds after;"),
        "{logs:?}"
    );
}

#[tag(unit)]
#[test]
fn a_copy_missing_or_unreadable_is_refused_and_changes_nothing() {
    let store = FakeCollectionStore::default()
        .with_collection(WARLOCK, collection(1, 5))
        .unreadable_copy(COPY, "bad json");
    let collections = shared(&store);
    let clock = clock();
    let not_found = Err(CollectionCopyError::NotFound {
        day: "20261208-ROTW".to_owned(),
    });
    let refused_not_found = (
        Level::INFO,
        "Restore of the collection of Reign of the Warlock, softcore from the backup \
         20261208-ROTW refused: it does not hold the collection"
            .to_owned(),
    );
    // no dated folder
    let (restored, logs) = captured(|| collections.restore_copy(&clock, restore(false)));
    assert_eq!(restored, not_found);
    assert_eq!(logs, std::slice::from_ref(&refused_not_found));
    // a dated folder without a copy
    let empty = FakeCollectionStore::default();
    let (restored, logs) = captured(|| shared(&empty).restore_copy(&clock, restore(true)));
    assert_eq!(restored, not_found);
    assert_eq!(logs, [refused_not_found]);
    // a copy that cannot be read
    let (restored, logs) = captured(|| collections.restore_copy(&clock, restore(true)));
    assert_eq!(
        restored,
        Err(CollectionCopyError::Unreadable {
            day: "20261208-ROTW".to_owned(),
            reason: "bad json".to_owned(),
        })
    );
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "Restore of the collection of Reign of the Warlock, softcore from the backup \
             20261208-ROTW refused: the collection kept in it cannot be read: bad json"
                .to_owned()
        )]
    );
    assert_eq!(store.set_aside_files(), []);
    assert_eq!(store.collection(WARLOCK), Some(collection(1, 5)));
    assert_eq!(store.writes(), 0);
}

#[tag(unit)]
#[test]
fn a_collection_that_cannot_be_set_aside_is_not_replaced() {
    let store = FakeCollectionStore::default()
        .with_collection(WARLOCK, collection(1, 5))
        .with_copy(COPY, collection(2, 3))
        .refusing_set_aside();
    let collections = shared(&store);
    let clock = clock();
    let (restored, logs) = captured(|| collections.restore_copy(&clock, restore(true)));
    assert_eq!(
        restored,
        Err(CollectionCopyError::NotSetAside(
            "data disk full".to_owned()
        ))
    );
    assert_eq!(store.collection(WARLOCK), Some(collection(1, 5)));
    assert_eq!(
        collections.service(&clock, true).current(WARLOCK),
        LoadedCollection::Started(collection(1, 5))
    );
    assert_eq!(
        logs,
        [(
            Level::ERROR,
            format!(
                "Restore of the collection of Reign of the Warlock, softcore from the backup \
                 20261208-ROTW failed: the current collection cannot be set aside in \
                 {SET_ASIDE}: data disk full"
            )
        )]
    );
}

#[tag(unit)]
#[test]
fn a_collection_that_cannot_be_written_keeps_the_one_held() {
    let store = FakeCollectionStore::default()
        .with_collection(WARLOCK, collection(1, 5))
        .with_copy(COPY, collection(2, 3))
        .unwritable();
    let collections = shared(&store);
    let clock = clock();
    let (restored, logs) = captured(|| collections.restore_copy(&clock, restore(true)));
    assert_eq!(
        restored,
        Err(CollectionCopyError::Unwritable("disk full".to_owned()))
    );
    assert_eq!(
        collections.service(&clock, true).current(WARLOCK),
        LoadedCollection::Started(collection(1, 5))
    );
    assert_eq!(
        logs,
        [(
            Level::ERROR,
            "Restore of the collection of Reign of the Warlock, softcore from the backup \
             20261208-ROTW failed: the collection cannot be written: disk full"
                .to_owned()
        )]
    );
}

#[tag(unit)]
#[test]
fn a_restore_asked_while_a_backup_runs_is_refused_with_what_runs_and_logged() {
    let cases = [
        (
            None,
            CollectionCopyError::BackupRunning,
            "a backup is running",
        ),
        (
            Some(ExclusiveWork::BackupDeletion),
            CollectionCopyError::BackupDeletionRunning,
            "a backup deletion is running",
        ),
        (
            Some(ExclusiveWork::DataImport),
            CollectionCopyError::DataImportRunning,
            "an import of the data is running",
        ),
        (
            Some(ExclusiveWork::CollectionRestore),
            CollectionCopyError::CollectionRestoreRunning,
            "a restore of the collection is running",
        ),
    ];
    for (running, expected, why) in cases {
        let (refused, logs) =
            captured(|| restore_refused_while_running(WARLOCK, "20261208-ROTW", running));
        assert_eq!(refused, Err(expected));
        assert_eq!(
            logs,
            [(
                Level::INFO,
                format!(
                    "Restore of the collection of Reign of the Warlock, softcore from the backup \
                     20261208-ROTW refused: {why}"
                )
            )]
        );
    }
}

#[tag(unit)]
#[test]
fn the_refusals_have_an_english_text_for_the_logs() {
    let day = || "20261208-ROTW".to_owned();
    let texts = [
        CollectionCopyError::NotFound { day: day() },
        CollectionCopyError::Unreadable {
            day: day(),
            reason: "bad".to_owned(),
        },
        CollectionCopyError::BackupRunning,
        CollectionCopyError::DataImportRunning,
        CollectionCopyError::CollectionRestoreRunning,
        CollectionCopyError::NotSetAside("full".to_owned()),
        CollectionCopyError::Unwritable("full".to_owned()),
    ]
    .map(|error| error.to_string());
    assert_eq!(
        texts,
        [
            "the backup 20261208-ROTW does not hold the collection",
            "the collection kept in the backup 20261208-ROTW cannot be read: bad",
            "a backup is running",
            "an import of the data is running",
            "a restore of the collection is running",
            "the current collection cannot be set aside: full",
            "the collection cannot be written: full",
        ]
    );
}
