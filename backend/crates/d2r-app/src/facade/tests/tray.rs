//! The menu of the notification area through the facade.

use std::path::PathBuf;

use d2r_game_data::language::Language;
use d2r_test_tag::tag;

use crate::backup::{BackupError, BackupTrigger};
use crate::inbound::{Application, LastCopy, SettingsCommands, TrayFacade};
use crate::scan::Languages;
use crate::scan::library::ScanTrigger;
use crate::settings::SettingsUpdate;
use crate::testing::disk::FakeDisk;
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

use super::{Fixture, SAVES, T0, scan_settings};

#[tag(unit)]
#[test]
fn the_menu_of_the_tray_reads_the_last_copy() {
    let fixture = Fixture::new().with_copies(false);
    let facade = fixture.facade();
    assert_eq!(facade.last_copy(), None);

    facade.backup_now().unwrap();

    assert_eq!(
        facade.last_backup().unwrap().run.trigger,
        BackupTrigger::Manual
    );
    assert_eq!(
        facade.last_copy(),
        Some(LastCopy {
            at: fixture.clock.local_date_time(Timestamp::from_millis(T0)),
            failed: false,
        })
    );
}

#[tag(unit)]
#[test]
fn the_menu_of_the_tray_cannot_back_up_without_a_folder() {
    let facade = Fixture::new().facade();
    assert_eq!(facade.backup_now(), Err(BackupError::NoBackupFolder));
    assert_eq!(facade.last_copy(), None);
}

#[tag(unit)]
#[test]
fn the_menu_of_the_tray_speaks_the_language_of_the_interface() {
    let mut fixture = Fixture::new();
    fixture.configured.language = "fr".to_owned();
    assert_eq!(fixture.facade().interface_language(), Language::Fr);
    fixture.configured.language = "en".to_owned();
    assert_eq!(fixture.facade().interface_language(), Language::En);
}

#[tag(unit)]
#[test]
fn the_icon_reads_whether_the_overlay_starts_with_the_game() {
    let facade = Fixture::new().facade();
    assert!(facade.overlay_starts_with_game());
    facade
        .update_settings(&SettingsUpdate {
            overlay_start_with_game: Some(false),
            ..SettingsUpdate::default()
        })
        .unwrap();
    assert!(!facade.overlay_starts_with_game());
}

#[tag(unit)]
#[test]
fn the_menu_of_the_tray_sees_a_failed_copy() {
    let mut fixture = Fixture::new().with_copies(false);
    // the folder of the saves, missing for the copy
    fixture.disk = FakeDisk::default();
    let facade = fixture.facade();

    facade.backup_now().unwrap();

    assert!(facade.last_backup().unwrap().run.error.is_some());
    assert!(facade.last_copy().unwrap().failed);
}

#[tag(unit)]
#[test]
fn the_menu_of_the_tray_rescans_with_the_settings() {
    let mut fixture = Fixture::new();
    fixture.configured.language = "en".to_owned();
    fixture.configured.item_language = "fr".to_owned();
    let facade = fixture.facade();

    facade.rescan_now();

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Manual));
    assert_eq!(fixture.written_scans(), [ScanTrigger::Manual]);
    // the snapshot of the settings is the one scanned
    let snapshot = facade.snapshot(&scan_settings(&facade));
    assert_eq!(snapshot.root, PathBuf::from(SAVES));
    assert_eq!(
        snapshot.languages,
        Languages {
            ui: Language::En,
            items: Language::Fr,
        }
    );
    assert_eq!(fixture.written_scans(), [ScanTrigger::Manual]);
}
