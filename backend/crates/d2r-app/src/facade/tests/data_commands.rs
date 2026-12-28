//! The import of the data through the facade: its inspection, the reload of what the
//! application keeps in memory, its refusals while a backup, another import or a restore of a
//! copy of the collection runs, and what is refused while it writes.

use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use d2r_test_tag::tag;
use tracing::Level;

use super::{Fixture, LYDIA, MINUTE, SAVES, T0, zip};
use std::path::PathBuf;

use crate::backup::backup_history::{BackupHistoryData, BackupRecord};
use crate::backup::restore_error::RestoreError;
use crate::backup::{BackupRun, BackupTrigger};
use crate::collection::backup_copies::CollectionCopyError;
use crate::collection::collection_dto::CollectionState;
use crate::collection::mode_collection::Collection;
use crate::data::data_dto::DataImportResult;
use crate::data::data_folder::{CheckedContent, DataFile};
use crate::data::data_import::DataImportError;
use crate::history::history_store::HistoryPageSize;
use crate::inbound::{
    Application, BackupCommands, CollectionCommands, DataCommands, Job, Jobs, RestoreCommands,
};
use crate::scan::library::ScanTrigger;
use crate::scan::scan_history::{ScanFilter, ScanHistoryData};
use crate::settings::settings_store::StoredSettings;
use crate::testing::bounded_wait::received;
use crate::testing::data_folder::FakeDataFolder;
use crate::testing::log_capture::captured;
use crate::time::timestamp::Timestamp;

/// The collection of the zip, started an hour before [`T0`].
fn imported_collection() -> Collection {
    Collection::start(Timestamp::from_millis(T0 - 60 * MINUTE))
}

/// A record of the history of the copies, numbered `id`.
fn copy_record(id: u64) -> BackupRecord {
    BackupRecord {
        id,
        run: BackupRun {
            started_at: Timestamp::from_millis(T0),
            duration: std::time::Duration::from_millis(1),
            trigger: BackupTrigger::Daily,
            source_dir: SAVES.to_owned(),
            target_dirs: Vec::new(),
            created_folder: false,
            copied_files: 0,
            unchanged_files: 0,
            copied_bytes: 0,
            failed_files: 0,
            copied_names: None,
            error: None,
            failures: Vec::new(),
            git: None,
        },
    }
}

/// `fixture`, whose data folder checks the collection of the zip as one and passes each file
/// written to the store that reads it.
fn importing(mut fixture: Fixture) -> Fixture {
    let (settings, histories, collections) = (
        fixture.settings.clone(),
        fixture.histories.clone(),
        fixture.collections.clone(),
    );
    fixture.data = FakeDataFolder::default()
        .with_file(DataFile::ScanHistory, b"old")
        .checking(
            b"collection",
            Ok(CheckedContent::Collection(imported_collection())),
        )
        .after_write(move |file, _| match file {
            DataFile::Settings => settings.replace(StoredSettings {
                scan_interval_minutes: Some(30),
                backup_daily_time: Some("23:30".to_owned()),
                ..StoredSettings::default()
            }),
            DataFile::Collection(mode) => {
                let _ = collections
                    .clone()
                    .with_collection(*mode, imported_collection());
            }
            DataFile::ScanHistory => {
                let _ = histories.clone().with_scans(ScanHistoryData::default());
            }
            DataFile::BackupHistory => {
                let _ = histories.clone().with_backups(BackupHistoryData {
                    runs: vec![copy_record(41)],
                });
            }
            DataFile::FavouriteList { .. }
            | DataFile::DatedCollection(_)
            | DataFile::Trophies(_)
            | DataFile::OverlayLog(_) => {}
        });
    fixture
}

/// Every kind of file, the collection of the mode shown included.
fn every_file() -> Vec<u8> {
    zip(&[
        ("settings.json", "{}"),
        ("collection/rotw.json", "collection"),
        ("favourites/rotw/Runes.json", "{}"),
        ("history/scans.json", "{}"),
        ("history/backups.json", "{}"),
        ("logs/d2r-overlay.log", "left out"),
    ])
}

#[tag(unit)]
#[test]
fn an_import_is_inspected_against_the_data_folder_without_writing() {
    let fixture = importing(Fixture::new());
    let facade = fixture.facade();
    let inspection = facade
        .inspect_data_import(&every_file())
        .expect("an export");
    assert!(inspection.settings);
    assert_eq!(
        inspection.collections[0].current.state,
        CollectionState::NotStarted
    );
    assert!(inspection.histories[0].exists);
    assert_eq!(fixture.data.written(), []);
}

#[tag(unit)]
#[test]
fn an_import_replaces_the_files_then_the_settings_the_histories_and_the_collections_are_read_again()
{
    let fixture = importing(Fixture::new().with_copies(false));
    let facade = fixture.facade();
    facade.start_scans();
    facade.start_backups();
    let _ = facade.collection();
    let version = facade.versioned_settings().version;
    let next_daily = facade.next_at(Job::DailyBackup);
    assert_eq!(facade.collection().state, CollectionState::NotStarted);

    let imported = facade.import_data(&every_file(), None);

    assert_eq!(
        imported,
        Ok(DataImportResult {
            settings: true,
            collections: 1,
            favourite_lists: 1,
            histories: 2,
            dated_collections: vec![],
            trophies: vec![],
        })
    );
    assert_eq!(fixture.data.written().len(), 5);
    // the settings, their version up and the scans and copies scheduled again
    let settings = facade.versioned_settings();
    assert_eq!(settings.version, version + 1);
    assert_eq!(settings.settings.scan_interval_minutes, 30);
    assert_eq!(settings.settings.saves_dir, std::path::PathBuf::from(SAVES));
    assert_eq!(
        facade.next_at(Job::Scan),
        Some(Timestamp::from_millis(T0 + 30 * MINUTE))
    );
    assert_ne!(facade.next_at(Job::DailyBackup), next_daily);
    // the histories: the one of the scans imported empty, then the scan after the import
    let size = HistoryPageSize::new(20).expect("a page size");
    assert_eq!(facade.scan_page(ScanFilter::All, 0, size).total, 1);
    assert_eq!(facade.last_backup().map(|record| record.id), Some(41));
    // the collection of the mode shown
    let collection = facade.collection();
    assert_eq!(
        (collection.state, collection.started_at),
        (
            CollectionState::Started,
            Some(Timestamp::from_millis(T0 - 60 * MINUTE))
        )
    );
}

#[tag(unit)]
#[test]
fn an_import_without_settings_leaves_them_and_their_version() {
    let fixture = importing(Fixture::new());
    let facade = fixture.facade();
    let version = facade.versioned_settings().version;
    let imported = facade.import_data(&zip(&[("favourites/rotw/Runes.json", "{}")]), None);
    assert_eq!(imported.map(|result| result.favourite_lists), Ok(1));
    assert_eq!(facade.versioned_settings().version, version);
}

#[tag(unit)]
#[test]
fn every_import_scans_the_saves_once_the_files_are_read_again() {
    let fixture = importing(Fixture::new());
    let facade = fixture.facade();
    let size = HistoryPageSize::new(20).expect("a page size");
    let before = facade.scan_page(ScanFilter::All, 0, size).total;

    let imported = facade.import_data(&zip(&[("favourites/rotw/Runes.json", "{}")]), None);

    assert!(imported.is_ok(), "{imported:?}");
    let scans = facade.scan_page(ScanFilter::All, 0, size);
    assert_eq!(scans.total, before + 1);
    assert_eq!(scans.items[0].trigger, ScanTrigger::Change);
}

#[tag(unit)]
#[test]
fn a_write_that_fails_midway_reloads_what_was_written() {
    let mut fixture = importing(Fixture::new());
    fixture.data = fixture
        .data
        .clone()
        .failing_write("history/backups.json", "disk full");
    let facade = fixture.facade();
    let version = facade.versioned_settings().version;

    let (imported, logs) = captured(|| facade.import_data(&every_file(), None));

    assert_eq!(
        imported,
        Err(DataImportError::WriteFailed {
            path: "history/backups.json".to_owned(),
            reason: "disk full".to_owned(),
            written: [
                "settings.json",
                "collection/rotw.json",
                "favourites/rotw/Runes.json",
                "history/scans.json"
            ]
            .map(str::to_owned)
            .to_vec(),
            deleted_dated: vec![],
        })
    );
    assert!(
        logs.iter().any(|(level, _)| *level == Level::ERROR),
        "{logs:?}"
    );
    assert_eq!(facade.versioned_settings().version, version + 1);
    // the scans imported, then the scan after the import, started even so
    let size = HistoryPageSize::new(20).expect("a page size");
    let scans = facade.scan_page(ScanFilter::All, 0, size);
    assert_eq!(scans.total, 1);
    assert_eq!(scans.items[0].trigger, ScanTrigger::Change);
    assert_eq!(facade.collection().state, CollectionState::Started);
}

#[tag(integration)]
#[test]
fn an_import_is_refused_while_a_backup_runs() {
    let fixture = importing(Fixture::new().with_copies(false));
    let _ = fixture
        .disk
        .clone()
        .with_file(&format!("{SAVES}\\Lydia.d2s"), LYDIA);
    let facade = Arc::new(fixture.facade());
    let (refused, refused_rx) = mpsc::channel();
    let during = facade.clone();
    fixture.target.during_next_copy(move || {
        let answer = captured(|| during.import_data(&every_file(), None));
        refused.send(answer).expect("test waiting");
    });

    facade.run_backup(BackupTrigger::Manual).expect("copied");

    let (answer, logs) = received(
        &refused_rx,
        "the answer asked during the copy of the backup",
    );
    assert_eq!(answer, Err(DataImportError::BackupRunning));
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "The data import is refused: a backup is running".to_owned()
        )]
    );
    assert_eq!(fixture.data.written(), []);
}

#[tag(unit)]
#[test]
fn an_import_is_refused_while_another_one_runs() {
    let fixture = importing(Fixture::new());
    let facade: Arc<Mutex<Option<Arc<super::Facade>>>> = Arc::default();
    let answers = Arc::new(Mutex::new(Vec::new()));
    let (during, seen) = (facade.clone(), answers.clone());
    let data = fixture.data.clone().after_write(move |_, _| {
        let facade = during.lock().expect("facade").clone();
        if let Some(facade) = facade {
            seen.lock()
                .expect("answers")
                .push(captured(|| facade.import_data(&zip(&[]), None)));
        }
    });
    let mut fixture = fixture;
    fixture.data = data;
    let built = Arc::new(fixture.facade());
    *facade.lock().expect("facade") = Some(built.clone());

    let imported = built.import_data(&zip(&[("settings.json", "{}")]), None);

    *facade.lock().expect("facade") = None;
    assert!(imported.is_ok(), "{imported:?}");
    // once it is over
    assert!(built.import_data(&zip(&[]), None).is_ok());
    assert_eq!(
        *answers.lock().expect("answers"),
        [(
            Err(DataImportError::ImportRunning),
            vec![(
                Level::INFO,
                "The data import is refused: another import of the data is running".to_owned()
            )]
        )]
    );
}

#[tag(unit)]
#[test]
fn a_refused_zip_is_refused_before_any_lock() {
    let fixture = importing(Fixture::new());
    let facade = fixture.facade();
    assert_eq!(
        facade.import_data(b"not a zip", None),
        Err(DataImportError::NotAnExport {
            reason: "invalid Zip archive".to_owned()
        })
    );
    assert_eq!(
        facade.inspect_data_import(b"not a zip").map(|_| ()),
        Err(DataImportError::NotAnExport {
            reason: "invalid Zip archive".to_owned()
        })
    );
}

#[tag(unit)]
#[test]
fn a_restore_of_a_copy_of_the_collection_is_refused_while_an_import_writes() {
    // the import and the restore both run while no backup runs, under the same lock: neither
    // crosses the other
    let fixture = importing(Fixture::new());
    let facade: Arc<Mutex<Option<Arc<super::Facade>>>> = Arc::default();
    let answers = Arc::new(Mutex::new(Vec::new()));
    let (during, seen) = (facade.clone(), answers.clone());
    let data = fixture.data.clone().after_write(move |_, _| {
        let facade = during.lock().expect("facade").clone();
        if let Some(facade) = facade {
            seen.lock().expect("answers").push(captured(|| {
                facade.restore_collection("20260101-ROTW", None)
            }));
        }
    });
    let mut fixture = fixture;
    fixture.data = data;
    let built = Arc::new(fixture.facade());
    // the snapshot of the mode shown taken before, as a running application has it
    assert!(built.restore_collection("20260101-ROTW", None).is_err());
    *facade.lock().expect("facade") = Some(built.clone());

    let imported = built.import_data(&zip(&[("collection/rotw.json", "collection")]), None);

    *facade.lock().expect("facade") = None;
    assert!(imported.is_ok(), "{imported:?}");
    assert_eq!(
        *answers.lock().expect("answers"),
        [(
            Err(CollectionCopyError::DataImportRunning),
            vec![(
                Level::INFO,
                "Restore of the collection of Reign of the Warlock, softcore from the backup \
                 20260101-ROTW refused: an import of the data is running"
                    .to_owned()
            )]
        )]
    );
}

#[tag(integration)]
#[test]
fn an_import_is_refused_while_a_copy_of_the_collection_is_restored() {
    let fixture = importing(super::with_collection_copies());
    let facade = Arc::new(fixture.facade());
    let (refused, refused_rx) = mpsc::channel();
    let during = facade.clone();
    fixture.collections.during_next_set_aside(move || {
        let answer = captured(|| during.import_data(&every_file(), None));
        refused.send(answer).expect("test waiting");
    });

    assert!(facade.restore_collection("20261216-ROTW", None).is_ok());

    let (answer, logs) = refused_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("asked during the restore");
    assert_eq!(answer, Err(DataImportError::CollectionRestoreRunning));
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "The data import is refused: a restore of the collection is running".to_owned()
        )]
    );
    assert_eq!(fixture.data.written(), []);
}

#[tag(integration)]
#[test]
fn an_import_is_refused_while_a_backup_is_deleted() {
    let fixture = importing(super::with_backups());
    let facade = Arc::new(fixture.facade());
    let (refused, refused_rx) = mpsc::channel();
    let during = facade.clone();
    fixture.trash.during_next_send(move || {
        let answer = captured(|| during.import_data(&every_file(), None));
        refused.send(answer).expect("test waiting");
    });

    assert_eq!(facade.delete_backup("20261215-ROTW"), Ok(()));

    let (answer, logs) = refused_rx.try_recv().expect("asked during the deletion");
    assert_eq!(answer, Err(DataImportError::BackupDeletionRunning));
    assert_eq!(
        logs,
        [(
            Level::INFO,
            "The data import is refused: a backup deletion is running".to_owned()
        )]
    );
    assert_eq!(fixture.data.written(), []);
}

#[tag(integration)]
#[test]
fn a_backup_is_not_deleted_while_an_import_writes() {
    let fixture = importing(super::with_backups());
    let facade: Arc<Mutex<Option<Arc<super::Facade>>>> = Arc::default();
    let answers = Arc::new(Mutex::new(Vec::new()));
    let (during, seen) = (facade.clone(), answers.clone());
    let data = fixture.data.clone().after_write(move |_, _| {
        let facade = during.lock().expect("facade").clone();
        if let Some(facade) = facade {
            seen.lock()
                .expect("answers")
                .push(captured(|| facade.delete_backup("20261215-ROTW")));
        }
    });
    let mut fixture = fixture;
    fixture.data = data;
    let built = Arc::new(fixture.facade());
    *facade.lock().expect("facade") = Some(built.clone());

    let imported = built.import_data(&zip(&[("favourites/rotw/Runes.json", "{}")]), None);

    *facade.lock().expect("facade") = None;
    assert!(imported.is_ok(), "{imported:?}");
    assert_eq!(
        *answers.lock().expect("answers"),
        [(
            Err(RestoreError::DataImportRunning),
            vec![(
                Level::INFO,
                "Deletion of the backup 20261215-ROTW refused: an import of the data is running"
                    .to_owned()
            )]
        )]
    );
    assert_eq!(fixture.trash.trashed(), Vec::<PathBuf>::new());
}

#[tag(unit)]
#[test]
fn the_data_are_exported_from_the_data_folder_dated_by_the_clock() {
    let mut fixture = Fixture::new();
    fixture.data = FakeDataFolder::default().with_file(DataFile::Settings, b"{}");

    let exported = fixture.facade().export_data().expect("exported");

    assert_eq!(exported.name, "d2r-save-manager-data-20260615-100000.zip");
    assert_eq!(
        String::from_utf8(exported.bytes).expect("text"),
        format!("manifest {} {T0}\nsettings.json", env!("CARGO_PKG_VERSION"))
    );
}
