//! The reads of the application through the facade: where the saves are looked for, the histories of the scans and of the backups, the game, git, the clock and the export of the inventory.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use d2r_test_tag::tag;

use crate::backup::BackupTrigger;
use crate::export::format::ExportFormat;
use crate::export::inventory::ExportContent;
use crate::history::history_store::HistoryPageSize;
use crate::inbound::{
    Application, ArchiveCommands, BackupCommands, Jobs, SettingsCommands, TrayFacade,
};
use crate::scan::library::ScanTrigger;
use crate::scan::scan_history::ScanFilter;
use crate::time::timestamp::Timestamp;

use super::{Fixture, LYDIA, SAVES, T0, scan_settings, with_backups, with_lydia};

#[tag(unit)]
#[test]
fn without_a_folder_of_the_saves_it_is_looked_for_in_the_windows_profile() {
    let mut fixture = Fixture::new();
    let saves = "C:\\Users\\Hero\\Saved Games\\Diablo II Resurrected";
    fixture.disk = fixture.disk.clone().with_folder(saves);
    fixture.configured.saves_dir = String::new();
    fixture.user_profile = Some(PathBuf::from("C:\\Users\\Hero"));
    assert_eq!(fixture.facade().settings().saves_dir, PathBuf::from(saves));
}

#[tag(unit)]
#[test]
fn the_first_snapshot_scans_and_is_recorded_in_the_history_of_the_scans() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    assert_eq!(facade.last_scan_trigger(), None);
    assert_eq!(
        facade
            .scan_page(
                ScanFilter::All,
                0,
                HistoryPageSize::new(10).expect("a page size")
            )
            .total,
        0
    );

    let snapshot = facade.snapshot(&scan_settings(&facade));

    assert!(snapshot.root_exists);
    assert_eq!(snapshot.root, PathBuf::from(SAVES));
    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Startup));
    let page = facade.scan_page(
        ScanFilter::All,
        0,
        HistoryPageSize::new(10).expect("a page size"),
    );
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].trigger, ScanTrigger::Startup);
    assert_eq!(fixture.written_scans(), [ScanTrigger::Startup]);
}

#[tag(unit)]
#[test]
fn each_scan_is_written_to_the_history_before_its_call_returns() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    facade.snapshot(&scan_settings(&facade));
    assert_eq!(fixture.written_scans(), [ScanTrigger::Startup]);
    facade.rescan(&scan_settings(&facade));
    facade.rescan_now();
    assert_eq!(fixture.written_scans().len(), 3);
    // a snapshot taken after a change
    facade.create_folder(Path::new(SAVES), Some("New")).unwrap();
    facade.snapshot(&scan_settings(&facade));
    assert_eq!(
        fixture.written_scans(),
        [
            ScanTrigger::Startup,
            ScanTrigger::Manual,
            ScanTrigger::Manual,
            ScanTrigger::Change
        ]
    );

    let fixture = Fixture::new();
    fixture.facade().start_scans();
    assert_eq!(fixture.written_scans(), [ScanTrigger::Startup]);
}

#[tag(unit)]
#[test]
fn each_copy_is_written_to_the_history_before_its_call_returns() {
    let fixture = Fixture::new().with_copies(true);
    let facade = fixture.facade();
    facade.start_backups();
    assert_eq!(fixture.written_copies(), [BackupTrigger::Startup]);
    facade.run_backup(BackupTrigger::Manual).unwrap();
    facade.backup_now().unwrap();
    assert_eq!(
        fixture.written_copies(),
        [
            BackupTrigger::Startup,
            BackupTrigger::Manual,
            BackupTrigger::Manual
        ]
    );
}

#[tag(integration)]
#[test]
fn a_copy_is_seen_running_until_it_is_in_the_history() {
    let fixture = Fixture::new().with_copies(false);
    // a save, so that a dated folder is filled
    let _ = fixture
        .disk
        .clone()
        .with_file(&format!("{SAVES}\\Lydia.d2s"), LYDIA);
    let facade = Arc::new(fixture.facade());
    assert!(!facade.is_backup_running());
    assert_eq!(facade.last_backup(), None);
    // seen during the copy, then while its record is written
    let seen: Arc<Mutex<Vec<bool>>> = Arc::default();
    let (during, running) = (Arc::clone(&facade), Arc::clone(&seen));
    fixture.target.during_next_copy(move || {
        running
            .lock()
            .expect("seen")
            .push(during.is_backup_running());
    });
    let (recording, running) = (Arc::clone(&facade), Arc::clone(&seen));
    fixture.histories.before_next_backup_save(move || {
        running
            .lock()
            .expect("seen")
            .push(recording.is_backup_running());
    });

    facade.run_backup(BackupTrigger::Manual).unwrap();

    assert_eq!(*seen.lock().expect("seen"), [true, true]);
    assert!(!facade.is_backup_running());
    let last = facade.last_backup().unwrap();
    assert_eq!(last.run.trigger, BackupTrigger::Manual);
    assert_eq!(
        facade
            .backup_page(0, HistoryPageSize::new(10).expect("a page size"))
            .total,
        1
    );
    assert_eq!(fixture.written_copies(), [BackupTrigger::Manual]);
}

#[tag(unit)]
#[test]
fn the_game_is_the_one_of_the_probe() {
    let fixture = Fixture::new();
    fixture.game.set_running(true);
    let facade = fixture.facade();
    assert!(facade.is_game_running());
    assert!(facade.game_running());
    let facade = Fixture::new().facade();
    assert!(!facade.is_game_running());
    assert!(!facade.game_running());
}

#[tag(unit)]
#[test]
fn git_is_the_client_of_the_ports() {
    let repo = Fixture::new().facade().git_repo(Path::new(SAVES));
    assert!(!repo.git_found);
}

#[tag(unit)]
#[test]
fn the_time_is_the_one_of_the_clock() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    fixture.clock.set(T0 + 5);
    assert_eq!(Application::now(&facade), Timestamp::from_millis(T0 + 5));
    assert_eq!(Jobs::now(&facade), Timestamp::from_millis(T0 + 5));
}

#[tag(unit)]
#[test]
fn the_inventory_is_exported_by_the_writer_of_its_format() {
    let facade = Fixture::new().facade();
    let snapshot = facade.snapshot(&scan_settings(&facade));
    let content = |format| facade.export_inventory(&snapshot, format).unwrap().content;
    assert_eq!(
        content(ExportFormat::Csv),
        ExportContent::Bytes(b"csv".to_vec())
    );
    assert_eq!(
        content(ExportFormat::Xlsx),
        ExportContent::Bytes(b"xlsx".to_vec())
    );
}

#[tag(integration)]
#[test]
fn the_folder_of_the_copies_exists_when_it_is_set_and_found() {
    let found = with_backups().facade();
    let missing = with_lydia("en").with_copies(false).facade();
    let mut unset = with_backups();
    unset.configured.backup_dir = " ".to_owned();
    let unset = unset.facade();
    assert_eq!(
        [found, missing, unset].map(|facade| facade.backup_dir_exists(&facade.settings())),
        [true, false, false]
    );
}
