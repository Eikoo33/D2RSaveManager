//! The scheduled jobs through the facade: the scans and the backups started, then run once due.

use d2r_test_tag::tag;

use crate::backup::BackupTrigger;
use crate::inbound::{Application, Job, Jobs};
use crate::scan::library::ScanTrigger;
use crate::time::timestamp::Timestamp;

use super::{Fixture, MINUTE, SECOND, T0, at};

#[tag(unit)]
#[test]
fn nothing_is_scheduled_before_the_start() {
    let facade = Fixture::new().with_copies(false).facade();
    assert_eq!(facade.next_scan_at(), None);
    assert!(!facade.is_live_scan());
    assert_eq!(facade.next_daily_backup_at(), None);
    assert_eq!(facade.next_game_backup_at(), None);
    for job in Job::ALL {
        assert_eq!(facade.next_at(job), None);
    }
}

#[tag(unit)]
#[test]
fn a_copy_while_the_game_runs_gives_the_next_one() {
    let fixture = Fixture::new().with_copies(false);
    fixture.game.set_running(true);
    let facade = fixture.facade();
    facade.start_backups();
    assert_eq!(facade.next_at(Job::GameBackup), at(T0 + 15 * SECOND));
    fixture.clock.set(T0 + 15 * SECOND);

    facade.run_if_due(Job::GameBackup);

    assert_eq!(fixture.written_copies(), [BackupTrigger::GameStart]);
    assert_eq!(
        facade.next_game_backup_at(),
        at(T0 + 15 * SECOND + 30 * MINUTE)
    );
    assert_eq!(facade.next_at(Job::GameBackup), at(T0 + 30 * SECOND));
}

#[tag(unit)]
#[test]
fn the_start_of_the_scans_scans_and_schedules_the_next_one() {
    let facade = Fixture::new().facade();

    facade.start_scans();

    assert_eq!(facade.last_scan_trigger(), Some(ScanTrigger::Startup));
    assert_eq!(facade.next_scan_at(), at(T0 + 10 * MINUTE));
    assert_eq!(facade.next_at(Job::Scan), at(T0 + 10 * MINUTE));
    assert_eq!(facade.next_at(Job::LiveScan), None);
}

#[tag(unit)]
#[test]
fn the_periodic_scan_runs_once_due_and_is_recorded() {
    let fixture = Fixture::new();
    let facade = fixture.facade();
    facade.start_scans();

    facade.run_if_due(Job::Scan);
    assert_eq!(fixture.written_scans(), [ScanTrigger::Startup]);

    fixture.clock.set(T0 + 10 * MINUTE);
    facade.run_if_due(Job::Scan);

    assert_eq!(
        fixture.written_scans(),
        [ScanTrigger::Startup, ScanTrigger::Scheduled]
    );
    assert_eq!(facade.next_at(Job::Scan), at(T0 + 20 * MINUTE));
}

#[tag(unit)]
#[test]
fn the_live_check_sees_the_game_once_due_and_scans_a_changed_save() {
    let mut fixture = Fixture::new();
    fixture.configured.live_scan_seconds = 1;
    fixture.game.set_running(true);
    let facade = fixture.facade();
    facade.start_scans();
    assert_eq!(facade.next_at(Job::LiveScan), at(T0 + SECOND));
    facade.run_if_due(Job::LiveScan);
    assert!(!facade.is_live_scan());

    let _ = fixture
        .disk
        .clone()
        .with_file("C:\\D2R\\saves\\Hero.d2s", "save");
    fixture.clock.set(T0 + SECOND);
    facade.run_if_due(Job::LiveScan);

    assert!(facade.is_live_scan());
    assert_eq!(facade.next_at(Job::LiveScan), at(T0 + 2 * SECOND));
    assert_eq!(
        fixture.written_scans(),
        [ScanTrigger::Startup, ScanTrigger::Live]
    );
}

#[tag(unit)]
#[test]
fn the_start_of_the_copies_copies_and_schedules_them() {
    let fixture = Fixture::new().with_copies(true);
    let facade = fixture.facade();

    facade.start_backups();

    assert_eq!(
        facade.last_backup().unwrap().run.trigger,
        BackupTrigger::Startup
    );
    let daily = facade.next_daily_backup_at().unwrap();
    assert!(daily > Timestamp::from_millis(T0));
    assert_eq!(facade.next_at(Job::DailyBackup), Some(daily));
    assert_eq!(facade.next_at(Job::GameBackup), at(T0 + 15 * SECOND));
}

#[tag(unit)]
#[test]
fn the_daily_copy_runs_once_due_and_is_recorded() {
    let fixture = Fixture::new().with_copies(false);
    let facade = fixture.facade();
    facade.start_backups();

    facade.run_if_due(Job::DailyBackup);
    facade.run_if_due(Job::GameBackup);
    assert_eq!(facade.last_backup(), None);

    let daily = facade.next_daily_backup_at().unwrap();
    fixture.clock.set(daily.as_millis());
    facade.run_if_due(Job::DailyBackup);

    assert_eq!(fixture.written_copies(), [BackupTrigger::Daily]);
    assert!(facade.next_daily_backup_at().unwrap() > daily);
}
