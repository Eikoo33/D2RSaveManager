//! The commands of the backups through the facade: their settings, their schedule and a backup asked.

use d2r_test_tag::tag;

use crate::backup::{BackupError, BackupTrigger};
use crate::inbound::{Application, BackupCommands};
use crate::settings::{BackupUpdate, SettingsError};
use crate::time::timestamp::Timestamp;

use super::{COPIES, Fixture, T0};

#[tag(unit)]
#[test]
fn a_daily_copy_set_then_rescheduled_is_scheduled() {
    let facade = Fixture::new().facade();
    facade
        .update_backup(&BackupUpdate {
            enabled: Some(true),
            dir: Some(COPIES.to_owned()),
            ..BackupUpdate::default()
        })
        .unwrap();
    assert!(facade.settings().backup.active());
    assert_eq!(facade.next_daily_backup_at(), None);

    facade.reschedule_daily_backup();

    assert!(facade.next_daily_backup_at().unwrap() > Timestamp::from_millis(T0));
}

#[tag(unit)]
#[test]
fn a_refused_copy_setting_changes_nothing() {
    let facade = Fixture::new().facade();
    let refused = facade.update_backup(&BackupUpdate {
        enabled: Some(true),
        ..BackupUpdate::default()
    });
    assert_eq!(refused, Err(SettingsError::MissingBackupDir));
    assert!(!facade.settings().backup.enabled);
}

#[tag(unit)]
#[test]
fn a_copy_asked_runs_even_disabled_but_needs_a_folder() {
    let mut fixture = Fixture::new();
    assert_eq!(
        fixture.facade().run_backup(BackupTrigger::Manual),
        Err(BackupError::NoBackupFolder)
    );
    assert_eq!(fixture.written_copies(), []);
    fixture.configured.backup_dir = COPIES.to_owned();
    let facade = fixture.facade();

    facade.run_backup(BackupTrigger::Manual).unwrap();

    assert_eq!(
        facade.last_backup().unwrap().run.trigger,
        BackupTrigger::Manual
    );
}
