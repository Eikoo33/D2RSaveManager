//! The dated collections through the facade: copied by each backup, kept in memory as the data
//! folder holds them after an import or a restore, put back by a restore of a backup of the
//! collection, and their start and deletion refused while a backup or a work runs.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};

use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_test_tag::tag;
use tracing::Level;

use super::{
    COPIES, EIKAR, Facade, Fixture, STASH, T0, with_backups, with_collection_copies, with_lydia,
    zip,
};
use crate::backup::BackupTrigger;
use crate::collection::backup_copies::CollectionCopyError;
use crate::collection::collection_dto::DatedOutcome;
use crate::collection::dated_collection::DatedCollection;
use crate::collection::dated_collections_dto::{
    DatedCollectionStarted, DatedCollectionState, TrophyEntry,
};
use crate::collection::dated_restore::DatedChoice;
use crate::collection::dated_service::{
    DatedAction, DatedBlocked, DatedCollectionError, DatedOverview, DatedState,
};
use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use crate::collection::rune_counts::RuneCounts;
use crate::collection::start_snapshot::StartSnapshot;
use crate::collection::trophy::Trophy;
use crate::data::data_dto::{ImportedTrophies, TrophiesImported};
use crate::data::data_folder::{CheckedContent, DataFile};
use crate::data::data_import::DataImportError;
use crate::exclusive_work::ExclusiveWork;
use crate::history::history_store::HistoryPageSize;
use crate::inbound::{
    Application, BackupCommands, CollectionCommands, DataCommands, SettingsCommands, TrayFacade,
};
use crate::scan::library::ScanTrigger;
use crate::scan::scan_history::ScanFilter;
use crate::settings::SettingsUpdate;
use crate::testing::bounded_wait::received;
use crate::testing::data_folder::FakeDataFolder;
use crate::testing::dated_collection_store::FakeDatedCollectionStore;
use crate::testing::log_capture::captured;
use crate::time::timestamp::Timestamp;

/// The dated folder of the backups of the mode shown on the day of [`T0`].
fn day_of_t0() -> PathBuf {
    PathBuf::from(COPIES).join("20260615-ROTW")
}

/// A trophy started at `millis`, without finds.
fn trophy(millis: i64) -> Trophy {
    Trophy::restore(
        Timestamp::from_millis(millis),
        Timestamp::from_millis(millis + 1),
        BTreeMap::new(),
    )
}

#[tag(integration)]
#[test]
fn a_backup_copies_the_collection_the_dated_collection_and_the_trophies_of_the_mode() {
    let mut fixture = with_backups();
    fixture.dated_collections = fixture
        .dated_collections
        .clone()
        .with_trophy(GameMode::default(), trophy(1));
    let facade = fixture.facade();
    facade.start_dated_collection().expect("started");

    facade.run_backup(BackupTrigger::Manual).expect("copied");

    let day = day_of_t0();
    let file = |name: &str| day.join(name).display().to_string();
    assert!(fixture.collections.copy(&file("collection.json")).is_some());
    assert_eq!(
        fixture
            .collections
            .dated_copy(&file("collection-dated.json"))
            .map(|dated| dated.started_at()),
        Some(Timestamp::from_millis(T0))
    );
    assert_eq!(
        fixture
            .collections
            .trophies_copy(&file("collection-trophies.json")),
        Some(vec![trophy(1)])
    );
}

/// A dated collection started at `millis`, its snapshot empty.
fn dated(millis: i64) -> DatedCollection {
    DatedCollection::start(
        Timestamp::from_millis(millis),
        StartSnapshot::new([], RuneCounts::default()),
    )
}

/// `fixture`, whose data folder writes the dated collection of a zip as [`dated`] of
/// `imported` in its store of the dated collections.
fn importing_dated(mut fixture: Fixture, imported: i64) -> Fixture {
    let store = fixture.dated_collections.clone();
    fixture.data = FakeDataFolder::default()
        .with_dated_store(&store)
        .checking(
            b"dated",
            Ok(CheckedContent::DatedCollection(dated(imported))),
        )
        .after_write(move |file, _| {
            if let DataFile::DatedCollection(mode) = file {
                store.save_dated(*mode, &dated(imported)).expect("saved");
            }
        });
    fixture
}

#[tag(integration)]
#[test]
fn a_dated_collection_imported_is_the_one_held_at_once_and_the_scans_keep_it() {
    let fixture = importing_dated(with_lydia("en"), T0 - 5);
    let facade = fixture.facade();
    // none is held before the import
    assert_eq!(facade.dated_collections().dated, DatedState::Absent);

    facade
        .import_data(&zip(&[("collection/rotw-dated.json", "dated")]), None)
        .expect("imported");

    // the scan after the import records the items of Lydia in it: its snapshot is empty
    let started_at = held_since;
    assert_eq!(started_at(&facade), Some(Timestamp::from_millis(T0 - 5)));
    facade.rescan_now();
    assert_eq!(started_at(&facade), Some(Timestamp::from_millis(T0 - 5)));
    let LoadedDatedCollection::Kept(kept) =
        fixture.dated_collections.load_dated(GameMode::default())
    else {
        panic!("no dated collection kept");
    };
    assert_eq!(kept.started_at(), Timestamp::from_millis(T0 - 5));
}

/// The start of the dated collection held by `facade`, if one is held.
fn held_since(facade: &Facade) -> Option<Timestamp> {
    match facade.dated_collections().dated {
        DatedState::InProgress { started_at, .. } => Some(started_at),
        DatedState::Absent | DatedState::Unreadable => None,
    }
}

#[tag(integration)]
#[test]
fn an_import_that_brings_another_dated_collection_follows_the_choice_of_the_user() {
    let fixture = importing_dated(with_lydia("en"), T0 - 5);
    let facade = fixture.facade();
    facade.start_dated_collection().expect("started");
    let size = HistoryPageSize::new(20).expect("a page size");
    let scans = facade.scan_page(ScanFilter::All, 0, size).total;
    let import = || zip(&[("collection/rotw-dated.json", "dated")]);

    // without a choice: refused before any write, and nothing scanned again
    assert_eq!(
        facade.import_data(&import(), None),
        Err(DataImportError::DatedChoiceRequired {
            modes: vec![GameMode::default()]
        })
    );
    assert_eq!(facade.scan_page(ScanFilter::All, 0, size).total, scans);
    assert!(fixture.data.written().is_empty());
    // kept: the one in progress stays the one held
    let kept = facade.import_data(&import(), Some(DatedChoice::Keep));
    assert_eq!(
        kept.map(|result| result.dated_collections[0].dated),
        Ok(DatedOutcome::Kept)
    );
    assert_eq!(held_since(&facade), Some(Timestamp::from_millis(T0)));
    // replaced: the one of the zip is held at once
    let replaced = facade.import_data(&import(), Some(DatedChoice::Replace));
    assert_eq!(
        replaced.map(|result| result.dated_collections[0].dated),
        Ok(DatedOutcome::Replaced)
    );
    assert_eq!(held_since(&facade), Some(Timestamp::from_millis(T0 - 5)));
}

#[tag(integration)]
#[test]
fn an_import_reads_again_only_the_dated_collections_it_wrote() {
    let fixture = importing_dated(with_lydia("en"), T0 - 5);
    let facade = fixture.facade();
    facade.start_dated_collection().expect("started");
    // the store changed behind the back of the application: only a read would show it
    fixture
        .dated_collections
        .save_dated(GameMode::default(), &dated(T0 - 9))
        .expect("saved");

    // the mode shown keeps its dated collection, the other mode gets the one of the zip
    let imported = facade.import_data(
        &zip(&[
            ("collection/rotw-dated.json", "dated"),
            ("collection/expansion-dated.json", "dated"),
        ]),
        Some(DatedChoice::Keep),
    );

    assert_eq!(
        imported.map(|result| result
            .dated_collections
            .iter()
            .map(|dated| dated.dated)
            .collect::<Vec<_>>()),
        Ok(vec![DatedOutcome::Kept, DatedOutcome::Restored])
    );
    assert_eq!(held_since(&facade), Some(Timestamp::from_millis(T0)));
}

#[tag(integration)]
#[test]
fn a_dated_collection_that_an_import_failed_to_write_is_not_read_again() {
    let mut fixture = importing_dated(with_lydia("en"), T0 - 5);
    fixture.data = fixture
        .data
        .clone()
        .failing_write("collection/rotw-dated.json", "disk full");
    let facade = fixture.facade();
    facade.start_dated_collection().expect("started");
    // the store changed behind the back of the application: only a read would show it
    fixture
        .dated_collections
        .save_dated(GameMode::default(), &dated(T0 - 9))
        .expect("saved");

    let imported = facade.import_data(
        &zip(&[("collection/rotw-dated.json", "dated")]),
        Some(DatedChoice::Replace),
    );

    assert!(
        matches!(imported, Err(DataImportError::WriteFailed { .. })),
        "{imported:?}"
    );
    assert_eq!(held_since(&facade), Some(Timestamp::from_millis(T0)));
}

#[tag(integration)]
#[test]
fn a_dated_collection_that_an_imported_trophy_ended_is_forgotten_and_a_new_one_can_start() {
    let mut fixture = with_lydia("en");
    let store = fixture.dated_collections.clone();
    fixture.data = FakeDataFolder::default()
        .with_dated_store(&store)
        .checking(b"trophies", Ok(CheckedContent::Trophies(vec![trophy(T0)])));
    let facade = fixture.facade();
    facade.start_dated_collection().expect("started");
    assert_eq!(held_since(&facade), Some(Timestamp::from_millis(T0)));
    let zip = zip(&[("collection/rotw-trophies.json", "trophies")]);
    let inspection = facade.inspect_data_import(&zip).expect("inspected");
    assert_eq!(
        inspection.trophies,
        [ImportedTrophies {
            mode: GameMode::default(),
            trophies: 1,
            trophies_added: 1,
        }]
    );

    // a trophy of the zip has its start date: it was already won elsewhere
    let imported = facade.import_data(&zip, None).expect("imported");

    assert_eq!(
        imported.trophies,
        [TrophiesImported {
            mode: GameMode::default(),
            trophies_added: 1,
        }]
    );

    assert_eq!(
        imported
            .dated_collections
            .iter()
            .map(|dated| (dated.dated, dated.won_as_trophy))
            .collect::<Vec<_>>(),
        [(DatedOutcome::None, true)]
    );
    // forgotten at once, and the scan after the import does not bring it back
    assert_eq!(held_since(&facade), None);
    facade.rescan_now();
    assert_eq!(held_since(&facade), None);
    assert_eq!(
        store.load_dated(GameMode::default()),
        LoadedDatedCollection::Absent
    );
    assert_eq!(store.trophies(GameMode::default()), Ok(vec![trophy(T0)]));
    // a new one can start
    assert!(facade.start_dated_collection().is_ok());
}

#[tag(integration)]
#[test]
fn a_dated_collection_an_import_wrote_before_a_later_file_failed_is_read_again() {
    let mut fixture = importing_dated(with_lydia("en"), T0 - 5);
    fixture.data = fixture
        .data
        .clone()
        .failing_write("favourites/rotw/Runes.json", "disk full");
    let facade = fixture.facade();
    // none is held before the import
    assert_eq!(held_since(&facade), None);

    let imported = facade.import_data(
        &zip(&[
            ("collection/rotw-dated.json", "dated"),
            ("favourites/rotw/Runes.json", "{}"),
        ]),
        None,
    );

    assert!(
        matches!(imported, Err(DataImportError::WriteFailed { .. })),
        "{imported:?}"
    );
    assert_eq!(held_since(&facade), Some(Timestamp::from_millis(T0 - 5)));
}

#[tag(integration)]
#[test]
fn a_dated_collection_an_import_ended_is_forgotten_even_when_the_next_deletion_fails() {
    let expansion = GameMode::new(GameKind::Expansion, false);
    let mut fixture = with_lydia("en");
    fixture.dated_collections = fixture
        .dated_collections
        .clone()
        .with_dated(expansion, dated(T0 - 3))
        .undeletable_for(expansion);
    let store = fixture.dated_collections.clone();
    fixture.data = FakeDataFolder::default()
        .with_dated_store(&store)
        .checking(b"shown", Ok(CheckedContent::Trophies(vec![trophy(T0)])))
        .checking(b"other", Ok(CheckedContent::Trophies(vec![trophy(T0 - 3)])));
    let facade = fixture.facade();
    facade.start_dated_collection().expect("started");

    // both dated collections in progress were won elsewhere: the second one cannot be deleted
    let imported = facade.import_data(
        &zip(&[
            ("collection/rotw-trophies.json", "shown"),
            ("collection/expansion-trophies.json", "other"),
        ]),
        None,
    );

    assert!(
        matches!(imported, Err(DataImportError::WriteFailed { .. })),
        "{imported:?}"
    );
    // the first one was deleted: it is forgotten, and no scan writes it back
    assert_eq!(held_since(&facade), None);
    facade.rescan_now();
    assert_eq!(held_since(&facade), None);
    assert_eq!(
        store.load_dated(GameMode::default()),
        LoadedDatedCollection::Absent
    );
}

#[tag(integration)]
#[test]
fn a_dated_collection_that_a_restored_trophy_ended_is_forgotten_and_a_new_one_can_start() {
    let mut fixture = with_collection_copies();
    fixture.collections = fixture.collections.clone().with_trophies_copy(
        "C:\\D2R\\copies\\20261216-ROTW\\collection-trophies.json",
        vec![trophy(T0 - 9)],
    );
    fixture.dated_collections = fixture
        .dated_collections
        .clone()
        .with_dated(GameMode::default(), dated(T0 - 9));
    let facade = fixture.facade();
    assert_eq!(held_since(&facade), Some(Timestamp::from_millis(T0 - 9)));

    let restored = facade
        .restore_collection("20261216-ROTW", None)
        .expect("restored");

    assert_eq!(
        (restored.dated, restored.dated_won_as_trophy),
        (DatedOutcome::None, true)
    );
    assert_eq!(held_since(&facade), None);
    facade.rescan_now();
    assert_eq!(held_since(&facade), None);
    assert_eq!(
        fixture.dated_collections.load_dated(GameMode::default()),
        LoadedDatedCollection::Absent
    );
    assert!(facade.start_dated_collection().is_ok());
}

/// What the start and the deletion of the dated collection of the mode shown answer, and what
/// they log, asked from `facade`.
fn start_and_delete(facade: &Facade) -> Answers {
    captured(|| {
        (
            facade.start_dated_collection(),
            facade.delete_dated_collection().map(drop),
        )
    })
}

/// The answers of [`start_and_delete`] and their logs.
type Answers = (
    (
        Result<Timestamp, DatedCollectionError>,
        Result<(), DatedCollectionError>,
    ),
    Vec<(Level, String)>,
);

/// The answers of [`start_and_delete`] refused while `running` runs, and their logs.
fn refused_while(running: Option<ExclusiveWork>, why: &str) -> Answers {
    let refused = |action| DatedCollectionError::Blocked(DatedBlocked { action, running });
    (
        (
            Err(refused(DatedAction::Start)),
            Err(refused(DatedAction::Deletion)),
        ),
        vec![
            (
                Level::INFO,
                format!(
                    "Start of a dated collection of Reign of the Warlock, softcore refused: {why}"
                ),
            ),
            (
                Level::INFO,
                format!(
                    "Deletion of the dated collection of Reign of the Warlock, softcore refused: \
                     {why}"
                ),
            ),
        ],
    )
}

#[tag(integration)]
#[test]
fn a_dated_collection_is_neither_started_nor_deleted_while_a_backup_or_a_work_runs() {
    let fixture = with_collection_copies();
    let facade = Arc::new(fixture.facade());
    let (answers, answers_rx) = mpsc::channel();

    let (during, sent) = (facade.clone(), answers.clone());
    fixture.target.during_next_copy(move || {
        sent.send(start_and_delete(&during)).expect("test waiting");
    });
    facade.run_backup(BackupTrigger::Manual).expect("copied");
    assert_eq!(
        received(
            &answers_rx,
            "the answer asked during the copy of the backup"
        ),
        refused_while(None, "a backup is running")
    );

    let (during, sent) = (facade.clone(), answers.clone());
    fixture.collections.during_next_set_aside(move || {
        sent.send(start_and_delete(&during)).expect("test waiting");
    });
    facade
        .restore_collection("20261216-ROTW", None)
        .expect("restored");
    assert_eq!(
        received(
            &answers_rx,
            "the answer asked during the restore of the collection"
        ),
        refused_while(
            Some(ExclusiveWork::CollectionRestore),
            "a restore of the collection is running"
        )
    );

    let during = Mutex::new(Some((facade.clone(), answers)));
    let _ = fixture.data.clone().after_write(move |_, _| {
        if let Some((during, sent)) = during.lock().expect("once").take() {
            sent.send(start_and_delete(&during)).expect("test waiting");
        }
    });
    // a zip without settings: their lock is held while they are written
    facade
        .import_data(&zip(&[("favourites/rotw/Runes.json", "{}")]), None)
        .expect("imported");
    assert_eq!(
        received(
            &answers_rx,
            "the answer asked during the import of the data"
        ),
        refused_while(
            Some(ExclusiveWork::DataImport),
            "an import of the data is running"
        )
    );

    // once nothing runs
    assert!(facade.start_dated_collection().is_ok());
    assert!(facade.delete_dated_collection().is_ok());
}

#[tag(integration)]
#[test]
fn a_dated_collection_restored_is_the_one_held_at_once_and_the_scans_keep_it() {
    let mut fixture = with_collection_copies();
    fixture.collections = fixture.collections.clone().with_dated_copy(
        "C:\\D2R\\copies\\20261216-ROTW\\collection-dated.json",
        dated(T0 - 5),
    );
    fixture.dated_collections = fixture
        .dated_collections
        .clone()
        .with_dated(GameMode::default(), dated(T0 - 9));
    let facade = fixture.facade();
    let started_at = held_since;
    // the one in progress is held before the restore
    assert_eq!(started_at(&facade), Some(Timestamp::from_millis(T0 - 9)));
    assert_eq!(
        facade.restore_collection("20261216-ROTW", None),
        Err(CollectionCopyError::DatedChoiceRequired)
    );

    let restored = facade
        .restore_collection("20261216-ROTW", Some(DatedChoice::Replace))
        .expect("restored");

    assert_eq!(restored.dated, DatedOutcome::Replaced);
    assert_eq!(started_at(&facade), Some(Timestamp::from_millis(T0 - 5)));
    // the scan records the items of Lydia in it, and writes it: its snapshot is empty
    facade.rescan_now();
    assert_eq!(started_at(&facade), Some(Timestamp::from_millis(T0 - 5)));
    let LoadedDatedCollection::Kept(kept) =
        fixture.dated_collections.load_dated(GameMode::default())
    else {
        panic!("no dated collection kept");
    };
    assert_eq!(kept.started_at(), Timestamp::from_millis(T0 - 5));
}

#[tag(integration)]
#[test]
fn the_dated_collection_of_the_mode_shown_starts_records_and_is_deleted_following_the_setting() {
    let fixture = with_lydia("en");
    let facade = fixture.facade();
    let mode = GameMode::default();
    let dated = &fixture.dated_collections;
    assert_eq!(
        facade.dated_collection(),
        Err(DatedCollectionError::NotFound)
    );
    // started now, over what the saves hold: nothing found yet
    assert_eq!(
        facade.start_dated_collection(),
        Ok(Timestamp::from_millis(T0))
    );
    assert_eq!(
        facade.dated_collections(),
        DatedOverview {
            enabled: true,
            total: 676,
            dated: DatedState::InProgress {
                started_at: Timestamp::from_millis(T0),
                found: 0,
                paused: false,
                ended_at: None,
            },
            trophies: Ok(Vec::new()),
        }
    );
    assert_eq!(facade.dated_collection().map(|view| view.found), Ok(0));
    assert_eq!(
        facade.trophy(Timestamp::from_millis(T0)),
        Err(DatedCollectionError::TrophyNotFound)
    );
    assert_eq!(dated.writes(), 1);

    // a save that comes in: its items are new to the dated collection, whose novelties count
    let _eikar = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Eikar.d2s", EIKAR);
    facade.rescan_now();
    assert_eq!(dated.writes(), 2);
    let found = facade.dated_collection().expect("in progress").found;
    assert!(found > 0);
    assert_eq!(facade.collection_novelties(mode), found);

    // turned off: the scan made at once pauses it, the next ones record nothing in it, and
    // the badge counts the global collection
    facade
        .update_settings(&SettingsUpdate {
            dated_collections: Some(false),
            ..SettingsUpdate::default()
        })
        .unwrap();
    assert_eq!(dated.writes(), 3);
    let LoadedDatedCollection::Kept(paused) = dated.load_dated(mode) else {
        panic!("no dated collection");
    };
    assert!(paused.paused());
    let _stash = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\ModernSharedStashSoftCoreV2.d2i", STASH);
    facade.rescan_now();
    assert_eq!(dated.writes(), 3);
    assert_eq!(
        facade.collection_novelties(mode),
        facade.collection().novelties
    );
    assert_eq!(
        facade.delete_dated_collection(),
        Err(DatedCollectionError::TurnedOff)
    );

    // turned on again: the scan made at once resumes it, the stash found in the pause counts
    // for nothing
    facade
        .update_settings(&SettingsUpdate {
            dated_collections: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();
    assert_eq!(dated.writes(), 4);
    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Change));
    assert_eq!(facade.dated_collection().map(|view| view.found), Ok(found));
    // the next scan records the finds of the Chronicle of the stash dated after the pause
    // (the clock of the test stays at the start); an unchanged setting scans nothing more
    facade.rescan_now();
    assert_eq!(dated.writes(), 5);
    facade
        .update_settings(&SettingsUpdate {
            dated_collections: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();
    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Manual));
    assert_eq!(dated.writes(), 5);

    // deleted, after it is set aside in the data folder
    let deleted = facade.delete_dated_collection().expect("deleted");
    assert!(deleted.found.is_some_and(|lost| lost > found));
    assert!(
        deleted
            .set_aside
            .is_some_and(|path| path.starts_with("C:\\data\\set-aside\\")),
    );
    assert_eq!(dated.load_dated(mode), LoadedDatedCollection::Absent);
}

#[tag(integration)]
#[test]
fn the_inbound_port_serves_the_dated_collections_of_the_mode_shown() {
    let mut fixture = with_lydia("en");
    let mode = GameMode::default();
    let trophy = Trophy::restore(
        Timestamp::from_millis(T0 - 10),
        Timestamp::from_millis(T0 - 5),
        BTreeMap::new(),
    );
    fixture.dated_collections = FakeDatedCollectionStore::default().with_trophy(mode, trophy);
    let facade = fixture.facade();
    let commands: &dyn CollectionCommands = &facade;
    // the first scan, made before, logs its own lines
    commands.collection();
    let (started, logged) = captured(|| commands.start_dated());
    assert_eq!(
        started,
        Ok(DatedCollectionStarted {
            started_at: Timestamp::from_millis(T0)
        })
    );
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Dated collection of Reign of the Warlock, softcore started: 40 items in its snapshot"
                .to_owned()
        )]
    );
    let (refused, logged) = captured(|| commands.start_dated());
    assert_eq!(refused, Err(DatedCollectionError::InProgress));
    assert_eq!(
        logged,
        [(
            Level::INFO,
            "Start of a dated collection of Reign of the Warlock, softcore refused: a dated \
             collection is in progress"
                .to_owned()
        )]
    );
    let overview = commands.dated_overview();
    assert_eq!(
        (overview.enabled, overview.total, overview.dated.state),
        (true, 676, DatedCollectionState::InProgress)
    );
    assert_eq!(
        overview.trophies,
        [TrophyEntry {
            started_at: Timestamp::from_millis(T0 - 10),
            ended_at: Timestamp::from_millis(T0 - 5),
            found: 0,
        }]
    );
    assert_eq!(
        commands.dated_view().map(|view| view.started_at),
        Ok(Some(Timestamp::from_millis(T0)))
    );
    assert_eq!(
        commands
            .trophy_view(Timestamp::from_millis(T0 - 10))
            .map(|view| view.started_at),
        Ok(Some(Timestamp::from_millis(T0 - 10)))
    );
    let (deleted, logged) = captured(|| commands.delete_dated());
    let deleted = deleted.expect("deleted");
    assert_eq!(deleted.found, Some(0));
    assert_eq!(logged.len(), 1, "{logged:?}");
    assert!(
        logged[0].1.starts_with(
            "Dated collection of Reign of the Warlock, softcore deleted: 0 finds lost; set aside \
             in C:\\data\\set-aside\\"
        ),
        "{logged:?}"
    );
    assert!(
        deleted
            .set_aside
            .is_some_and(|path| path.starts_with("C:\\data\\set-aside\\")),
    );
    assert_eq!(
        commands.dated_overview().dated.state,
        DatedCollectionState::None
    );
}
