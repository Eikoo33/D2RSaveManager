//! Schedule of the copies of the saves, following the
//! settings: at the start of the backend (`backupOnStartup`); while the game runs
//! (`backupGameIntervalMinutes` > 0): when it starts, every N minutes, then when it stops; and
//! every day at `backupDailyTime` (local time), whether the game runs or not. Nothing is done
//! while the copy is disabled or has no target folder.
//!
//! The scheduler only decides: the timer that calls [`BackupScheduler::game_check_if_due`] and
//! [`BackupScheduler::daily_if_due`] at the times given by
//! [`BackupScheduler::next_game_check`] and [`BackupScheduler::next_daily_at`] is that of the
//! executable.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::backup::{BackupError, BackupRun, BackupTrigger};
use crate::error_chain::ErrorChain;
use crate::game_process::GameProbe;
use crate::settings::settings_store::SettingsStore;
use crate::settings::{AppSettings, TimeOfDay};
use crate::time::clock::Clock;
use crate::time::local_time::DAY_MILLIS;
use crate::time::timestamp::Timestamp;

/// Delay between two checks of the game.
const GAME_CHECK: Duration = Duration::from_secs(15);

/// The copies the scheduler starts.
pub trait Backups {
    /// Copies the saves now, with the trigger `trigger`.
    fn run(&self, trigger: BackupTrigger) -> Result<BackupRun, BackupError>;
}

/// Copies shared between several services copy like the copies.
impl<T: Backups + ?Sized> Backups for Arc<T> {
    fn run(&self, trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
        (**self).run(trigger)
    }
}

/// What is scheduled.
#[derive(Default)]
struct State {
    /// Time of the next daily copy, none if there is none.
    next_daily_at: Option<Timestamp>,
    /// Time of the next check of the game, none before the start.
    next_game_check: Option<Timestamp>,
    /// Time of the last copy started by the game (launch or interval), none if the game did
    /// not run at the last check.
    last_game_backup: Option<Timestamp>,
}

/// Schedule of the copies of `backups`, following `settings`, while the game seen by `game`
/// runs, by the clock `clock`.
pub struct BackupScheduler<B, G, C, S> {
    backups: B,
    game: G,
    clock: C,
    settings: Arc<AppSettings<S>>,
    state: Mutex<State>,
}

impl<B: Backups, G: GameProbe, C: Clock, S: SettingsStore> BackupScheduler<B, G, C, S> {
    /// A scheduler with nothing scheduled.
    pub fn new(settings: Arc<AppSettings<S>>, backups: B, game: G, clock: C) -> Self {
        BackupScheduler {
            backups,
            game,
            clock,
            settings,
            state: Mutex::default(),
        }
    }

    /// Schedules the daily copy and the checks of the game (the first one in 15 seconds),
    /// then copies at once (`Startup`) if the copy is active and asked at startup.
    pub fn start(&self) {
        self.reschedule_daily();
        self.state().next_game_check = Some(self.clock.now() + GAME_CHECK);
        let backup = self.settings.current().backup;
        if backup.active() && backup.on_startup {
            self.run(BackupTrigger::Startup);
        }
    }

    /// Schedules the daily copy following the current settings, replacing the previous
    /// schedule; none if the copy is not active or has no time.
    pub fn reschedule_daily(&self) {
        if let Some(time) = self.schedule_daily() {
            tracing::info!(
                "Daily backup of the saves at {:02}:{:02}",
                time.hour,
                time.minute
            );
        }
    }

    /// Time of the next daily copy; none if there is none.
    pub fn next_daily_at(&self) -> Option<Timestamp> {
        self.state().next_daily_at
    }

    /// Copies (`Daily`) if the time of the daily copy has come, then schedules the next one
    /// from the end of this one.
    pub fn daily_if_due(&self) {
        let now = self.clock.now();
        if !self.state().next_daily_at.is_some_and(|at| now >= at) {
            return;
        }
        // without the lock: the schedule may change during the copy
        self.run(BackupTrigger::Daily);
        self.schedule_daily();
    }

    /// Time of the next check of the game; none before the start.
    pub fn next_game_check(&self) -> Option<Timestamp> {
        self.state().next_game_check
    }

    /// Checks the game ([`BackupScheduler::game_check`]) if its time has come, then schedules
    /// the next check 15 seconds after the end of this one.
    pub fn game_check_if_due(&self) {
        let now = self.clock.now();
        if !self.state().next_game_check.is_some_and(|at| now >= at) {
            return;
        }
        self.game_check();
        self.state().next_game_check = Some(self.clock.now() + GAME_CHECK);
    }

    /// Copies linked to the game: at its launch (`GameStart`), every N minutes (`Game`), at
    /// its closing (`GameStop`). Without such copies, the game is not looked for.
    pub fn game_check(&self) {
        let backup = self.settings.current().backup;
        if !backup.active() || backup.game_interval_minutes <= 0 {
            // no copy linked to the game: no need to look for it
            self.state().last_game_backup = None;
            return;
        }
        let running = self.game.is_running();
        let now = self.clock.now();
        let interval = game_interval(backup.game_interval_minutes);
        let trigger = {
            let mut state = self.state();
            match (running, state.last_game_backup) {
                (true, None) => {
                    state.last_game_backup = Some(now);
                    BackupTrigger::GameStart
                }
                (true, Some(last)) if now >= last + interval => {
                    state.last_game_backup = Some(now);
                    BackupTrigger::Game
                }
                (false, Some(_)) => {
                    state.last_game_backup = None;
                    BackupTrigger::GameStop
                }
                _ => return,
            }
        };
        self.run(trigger);
    }

    /// Time of the next copy while the game runs, none if it does not run or if there is no
    /// such copy.
    pub fn next_game_at(&self) -> Option<Timestamp> {
        let backup = self.settings.current().backup;
        let last = self.state().last_game_backup?;
        (backup.active() && backup.game_interval_minutes > 0)
            .then(|| last + game_interval(backup.game_interval_minutes))
    }

    /// Computes the time of the next daily copy following the current settings; its time of
    /// the day, none if there is no daily copy.
    fn schedule_daily(&self) -> Option<TimeOfDay> {
        let backup = self.settings.current().backup;
        let time = backup.daily_time.filter(|_| backup.active());
        self.state().next_daily_at = time.map(|time| self.next_local(time));
        time
    }

    /// The first instant strictly after now at the local time `time`.
    fn next_local(&self, time: TimeOfDay) -> Timestamp {
        let now = self.clock.now().as_millis();
        let offset = |millis: i64| {
            i64::from(
                self.clock
                    .utc_offset_seconds(Timestamp::from_millis(millis)),
            ) * 1000
        };
        let local_now = now + offset(now);
        let mut local = local_now - local_now.rem_euclid(DAY_MILLIS)
            + (i64::from(time.hour) * 60 + i64::from(time.minute)) * 60_000;
        if local <= local_now {
            local += DAY_MILLIS;
        }
        // the offset of that day, which may differ from today's (summer time)
        Timestamp::from_millis(local - offset(local - offset(now)))
    }

    /// Copies with the trigger `trigger` if the copy is still active; a refusal is logged.
    fn run(&self, trigger: BackupTrigger) {
        if !self.settings.current().backup.active() {
            return;
        }
        if let Err(error) = self.backups.run(trigger) {
            tracing::error!(
                "Backup of the saves failed ({}): {}",
                trigger.name(),
                ErrorChain(&error)
            );
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The interval of the copies while the game runs, of `minutes` (more than 0).
fn game_interval(minutes: i32) -> Duration {
    Duration::from_mins(u64::from(minutes.unsigned_abs()))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{BackupScheduler, Backups};
    use crate::backup::{BackupError, BackupRun, BackupTrigger};
    use crate::game_process::GameProbe;
    use crate::settings::{AppSettings, BackupUpdate, ConfiguredSettings};
    use crate::testing::clock::FakeClock;
    use crate::testing::log_capture::captured;
    use crate::testing::settings_store::FakeSettingsStore;
    use crate::time::timestamp::Timestamp;

    use BackupTrigger::{Daily, Game, GameStart, GameStop, Startup};

    /// 2026-06-15 10:00 at UTC+2.
    const T0: i64 = 1_781_510_400_000;
    const MINUTE: i64 = 60_000;
    const HOUR: i64 = 60 * MINUTE;

    /// UTC+2.
    fn summer(_: i64) -> i32 {
        7200
    }

    /// What the fake copies were asked, and what they do during a copy.
    #[derive(Default)]
    struct BackupsState {
        triggers: Vec<BackupTrigger>,
        during_run: Option<Box<dyn FnOnce() + Send>>,
        refused: bool,
    }

    /// Copies that note their triggers; the clones share their state.
    #[derive(Clone, Default)]
    struct FakeBackups(Arc<Mutex<BackupsState>>);

    impl FakeBackups {
        fn state(&self) -> std::sync::MutexGuard<'_, BackupsState> {
            self.0.lock().expect("backups")
        }

        fn triggers(&self) -> Vec<BackupTrigger> {
            self.state().triggers.clone()
        }

        fn during_next_run(&self, action: impl FnOnce() + Send + 'static) {
            self.state().during_run = Some(Box::new(action));
        }
    }

    impl Backups for FakeBackups {
        fn run(&self, trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
            let action = self.state().during_run.take();
            if let Some(action) = action {
                action();
            }
            let mut state = self.state();
            state.triggers.push(trigger);
            if state.refused {
                return Err(BackupError::NoBackupFolder);
            }
            Ok(BackupRun {
                started_at: Timestamp::from_millis(0),
                duration: Duration::ZERO,
                trigger,
                source_dir: String::new(),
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
            })
        }
    }

    /// What the fake game does at each probe.
    type ProbeAction = Box<dyn Fn() + Send>;

    /// Game whose state is set by the test, with an action at each probe; the clones share
    /// it.
    #[derive(Clone, Default)]
    struct FakeGame {
        running: Arc<AtomicBool>,
        probes: Arc<AtomicUsize>,
        on_probe: Arc<Mutex<Option<ProbeAction>>>,
    }

    impl FakeGame {
        fn set_running(&self, running: bool) {
            self.running.store(running, Ordering::SeqCst);
        }

        fn probes(&self) -> usize {
            self.probes.load(Ordering::SeqCst)
        }
    }

    impl GameProbe for FakeGame {
        fn is_running(&self) -> bool {
            self.probes.fetch_add(1, Ordering::SeqCst);
            if let Some(action) = &*self.on_probe.lock().expect("probe") {
                action();
            }
            self.running.load(Ordering::SeqCst)
        }
    }

    type Scheduler = BackupScheduler<FakeBackups, FakeGame, FakeClock, FakeSettingsStore>;

    /// A scheduler and what it works with.
    struct Fixture {
        scheduler: Scheduler,
        settings: Arc<AppSettings<FakeSettingsStore>>,
        backups: FakeBackups,
        game: FakeGame,
        clock: FakeClock,
    }

    impl Fixture {
        fn update(&self, update: BackupUpdate) {
            self.settings.update_backup(&update).expect("valid update");
        }
    }

    /// A scheduler of copies enabled or not, at startup or not, every `interval` minutes
    /// while the game runs and daily at `daily`; the clock is still, at [`T0`], at UTC+2.
    fn fixture(enabled: bool, on_startup: bool, interval: i32, daily: &str) -> Fixture {
        let configured = ConfiguredSettings {
            saves_dir: "C:\\D2R\\saves".to_owned(),
            backup_enabled: enabled,
            backup_dir: "C:\\copies".to_owned(),
            backup_on_startup: on_startup,
            backup_game_interval_minutes: interval,
            backup_daily_time: daily.to_owned(),
            ..ConfiguredSettings::default()
        };
        let settings = Arc::new(AppSettings::new(
            &configured,
            FakeSettingsStore::empty(),
            Default::default,
        ));
        let (backups, game) = (FakeBackups::default(), FakeGame::default());
        let clock = FakeClock::new(T0, 0).in_zone(summer);
        let scheduler = BackupScheduler::new(
            Arc::clone(&settings),
            backups.clone(),
            game.clone(),
            clock.clone(),
        );
        Fixture {
            scheduler,
            settings,
            backups,
            game,
            clock,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_start_copies_and_schedules_the_daily_copy_and_the_checks_of_the_game() {
        let f = fixture(true, true, 30, "22:00");
        let ((), logs) = captured(|| f.scheduler.start());
        assert_eq!(f.backups.triggers(), [Startup]);
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(T0 + 12 * HOUR)
        );
        assert_eq!(
            f.scheduler.next_game_check().map(Timestamp::as_millis),
            Some(T0 + 15_000)
        );
        assert_eq!(
            logs,
            [(Level::INFO, "Daily backup of the saves at 22:00".to_owned())]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_start_does_not_copy_when_the_option_is_off() {
        let f = fixture(true, false, 30, "22:00");
        f.scheduler.start();
        assert_eq!(f.backups.triggers(), []);
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(T0 + 12 * HOUR)
        );
    }

    #[tag(unit)]
    #[test]
    fn nothing_is_copied_nor_scheduled_daily_while_the_copy_is_not_active() {
        let f = fixture(false, true, 30, "22:00");
        f.scheduler.start();
        assert_eq!(f.backups.triggers(), []);
        assert_eq!(f.scheduler.next_daily_at().map(Timestamp::as_millis), None);
        assert_eq!(
            f.scheduler.next_game_check().map(Timestamp::as_millis),
            Some(T0 + 15_000)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_next_daily_copy_is_today_or_tomorrow() {
        let f = fixture(true, false, 30, "22:00");
        f.scheduler.reschedule_daily();
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(T0 + 12 * HOUR)
        );
        // at 22:00 exactly, the next one is tomorrow
        f.clock.set(T0 + 12 * HOUR);
        f.scheduler.reschedule_daily();
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(T0 + 36 * HOUR)
        );
        f.clock.set(T0 + 13 * HOUR);
        f.scheduler.reschedule_daily();
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(T0 + 36 * HOUR)
        );
        // just before midnight, local time
        f.clock.set(T0 + 13 * HOUR + 59 * MINUTE + 59_900);
        f.update(BackupUpdate {
            daily_time: Some("0:00".to_owned()),
            ..BackupUpdate::default()
        });
        f.scheduler.reschedule_daily();
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(T0 + 14 * HOUR)
        );
    }

    #[tag(unit)]
    #[test]
    fn there_is_no_daily_copy_without_time_or_when_the_copy_is_disabled() {
        let f = fixture(true, false, 30, "");
        let ((), logs) = captured(|| f.scheduler.reschedule_daily());
        assert_eq!(f.scheduler.next_daily_at().map(Timestamp::as_millis), None);
        assert_eq!(logs, []);
        f.update(BackupUpdate {
            daily_time: Some("22:00".to_owned()),
            ..BackupUpdate::default()
        });
        f.scheduler.reschedule_daily();
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(T0 + 12 * HOUR)
        );
        f.update(BackupUpdate {
            enabled: Some(false),
            ..BackupUpdate::default()
        });
        f.scheduler.reschedule_daily();
        assert_eq!(f.scheduler.next_daily_at().map(Timestamp::as_millis), None);
    }

    #[tag(unit)]
    #[test]
    fn the_daily_copy_runs_at_its_time_and_the_next_one_is_computed_after_it() {
        let f = fixture(true, false, 30, "00:00");
        f.clock.set(T0 + 13 * HOUR + 59 * MINUTE + 59_900);
        f.scheduler.reschedule_daily();
        let midnight = T0 + 14 * HOUR;
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(midnight)
        );
        f.scheduler.daily_if_due();
        assert_eq!(f.backups.triggers(), []);
        f.clock.set(midnight);
        // the copy lasts: the clock has passed midnight when it ends
        let clock = f.clock.clone();
        f.backups
            .during_next_run(move || clock.set(midnight + 1000));
        let ((), logs) = captured(|| f.scheduler.daily_if_due());
        assert_eq!(f.backups.triggers(), [Daily]);
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(midnight + 24 * HOUR)
        );
        assert_eq!(logs, []);
    }

    #[tag(unit)]
    #[test]
    fn a_daily_copy_disabled_during_the_copy_is_not_scheduled_again() {
        let f = fixture(true, false, 30, "22:00");
        f.scheduler.reschedule_daily();
        f.clock.set(T0 + 12 * HOUR);
        let settings = Arc::clone(&f.settings);
        f.backups.during_next_run(move || {
            settings
                .update_backup(&BackupUpdate {
                    daily_time: Some(String::new()),
                    ..BackupUpdate::default()
                })
                .expect("valid");
        });
        f.scheduler.daily_if_due();
        assert_eq!(f.scheduler.next_daily_at().map(Timestamp::as_millis), None);
        // nothing scheduled: nothing due
        f.clock.set(T0 + 48 * HOUR);
        f.scheduler.daily_if_due();
        assert_eq!(f.backups.triggers(), [Daily]);
    }

    #[tag(unit)]
    #[test]
    fn scheduling_again_replaces_the_previous_daily_copy() {
        let f = fixture(true, false, 30, "00:00");
        f.clock.set(T0 + 13 * HOUR + 59 * MINUTE + 59_900);
        f.scheduler.reschedule_daily();
        f.update(BackupUpdate {
            daily_time: Some("12:00".to_owned()),
            ..BackupUpdate::default()
        });
        f.scheduler.reschedule_daily();
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(T0 + 26 * HOUR)
        );
        f.clock.set(T0 + 14 * HOUR);
        f.scheduler.daily_if_due();
        assert_eq!(f.backups.triggers(), []);
    }

    #[tag(unit)]
    #[test]
    fn the_daily_copy_follows_the_offset_of_its_own_day() {
        // 2026-03-29 01:00 UTC: Paris goes from UTC+1 to UTC+2
        fn paris(millis: i64) -> i32 {
            if millis < 1_774_746_000_000 {
                3600
            } else {
                7200
            }
        }
        let f = fixture(true, false, 30, "22:00");
        let clock = FakeClock::new(1_774_746_000_000 - 12 * HOUR, 0).in_zone(paris);
        let scheduler = BackupScheduler::new(
            Arc::clone(&f.settings),
            f.backups.clone(),
            f.game.clone(),
            clock,
        );
        scheduler.reschedule_daily();
        // 2026-03-28 14:00 local (UTC+1): 22:00 local is 21:00 UTC, the same day
        assert_eq!(
            scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(1_774_746_000_000 - 4 * HOUR)
        );
        let after = FakeClock::new(1_774_746_000_000 - 2 * HOUR, 0).in_zone(paris);
        let scheduler = BackupScheduler::new(
            Arc::clone(&f.settings),
            f.backups.clone(),
            f.game.clone(),
            after,
        );
        scheduler.reschedule_daily();
        // 2026-03-29 22:00 local is at UTC+2: 20:00 UTC
        assert_eq!(
            scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(1_774_746_000_000 + 19 * HOUR)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_minutes_of_the_daily_time_count() {
        let f = fixture(true, false, 30, "7:05");
        f.scheduler.reschedule_daily();
        // tomorrow 07:05 local, 21 h 05 after 10:00
        assert_eq!(
            f.scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(T0 + 21 * HOUR + 5 * MINUTE)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_daily_time_just_before_the_change_of_offset_keeps_the_offset_of_that_time() {
        // 2026-03-29 01:00 UTC: Paris goes from UTC+1 to UTC+2
        const SWITCH: i64 = 1_774_746_000_000;
        fn paris(millis: i64) -> i32 {
            3600 + 3600 * i32::from(millis >= SWITCH)
        }
        let f = fixture(true, false, 30, "1:30");
        // 2026-03-29 00:00 local (UTC+1)
        let clock = FakeClock::new(SWITCH - 2 * HOUR, 0).in_zone(paris);
        let scheduler = BackupScheduler::new(
            Arc::clone(&f.settings),
            f.backups.clone(),
            f.game.clone(),
            clock,
        );
        scheduler.reschedule_daily();
        // 01:30 local is still at UTC+1: 00:30 UTC
        assert_eq!(
            scheduler.next_daily_at().map(Timestamp::as_millis),
            Some(SWITCH - 30 * MINUTE)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_game_is_copied_at_its_launch_every_interval_and_at_its_closing() {
        let f = fixture(true, false, 30, "22:00");
        assert_eq!(f.scheduler.next_game_at().map(Timestamp::as_millis), None);
        f.game.set_running(true);
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers(), [GameStart]);
        assert_eq!(
            f.scheduler.next_game_at().map(Timestamp::as_millis),
            Some(T0 + 30 * MINUTE)
        );
        f.clock.set(T0 + 30 * MINUTE - 1);
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers(), [GameStart]);
        f.clock.set(T0 + 30 * MINUTE);
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers(), [GameStart, Game]);
        assert_eq!(
            f.scheduler.next_game_at().map(Timestamp::as_millis),
            Some(T0 + 60 * MINUTE)
        );
        f.game.set_running(false);
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers(), [GameStart, Game, GameStop]);
        assert_eq!(f.scheduler.next_game_at().map(Timestamp::as_millis), None);
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers().len(), 3);
    }

    #[tag(unit)]
    #[test]
    fn without_interval_or_active_copy_the_game_is_not_looked_for_and_its_state_reset() {
        let f = fixture(true, false, 30, "22:00");
        f.game.set_running(true);
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers(), [GameStart]);
        // no interval: no next copy, the game is not looked for
        f.update(BackupUpdate {
            game_interval_minutes: Some(0),
            ..BackupUpdate::default()
        });
        assert_eq!(f.scheduler.next_game_at().map(Timestamp::as_millis), None);
        let probes = f.game.probes();
        f.scheduler.game_check();
        assert_eq!(f.game.probes(), probes);
        assert_eq!(f.backups.triggers(), [GameStart]);
        // the state was reset: the game, still running, is seen as launched again
        f.update(BackupUpdate {
            game_interval_minutes: Some(30),
            ..BackupUpdate::default()
        });
        assert_eq!(f.scheduler.next_game_at().map(Timestamp::as_millis), None);
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers(), [GameStart, GameStart]);
        f.update(BackupUpdate {
            enabled: Some(false),
            ..BackupUpdate::default()
        });
        assert_eq!(f.scheduler.next_game_at().map(Timestamp::as_millis), None);
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers().len(), 2);
        f.update(BackupUpdate {
            enabled: Some(true),
            ..BackupUpdate::default()
        });
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers(), [GameStart, GameStart, GameStart]);
    }

    #[tag(unit)]
    #[test]
    fn a_copy_disabled_while_the_game_is_looked_for_does_not_run() {
        let f = fixture(true, false, 30, "22:00");
        f.game.set_running(true);
        let settings = Arc::clone(&f.settings);
        *f.game.on_probe.lock().expect("probe") = Some(Box::new(move || {
            settings
                .update_backup(&BackupUpdate {
                    enabled: Some(false),
                    ..BackupUpdate::default()
                })
                .expect("valid");
        }));
        f.scheduler.game_check();
        assert_eq!(f.backups.triggers(), []);
    }

    #[tag(unit)]
    #[test]
    fn a_refused_copy_is_logged_and_the_schedule_goes_on() {
        let f = fixture(true, false, 30, "22:00");
        f.backups.state().refused = true;
        f.game.set_running(true);
        let ((), logs) = captured(|| f.scheduler.game_check());
        assert_eq!(
            logs,
            [(
                Level::ERROR,
                "Backup of the saves failed (GAME_START): no backup folder configured".to_owned()
            )]
        );
        assert_eq!(
            f.scheduler.next_game_at().map(Timestamp::as_millis),
            Some(T0 + 30 * MINUTE)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_game_is_checked_every_15_seconds_after_the_end_of_the_previous_check() {
        let f = fixture(true, false, 30, "22:00");
        f.game.set_running(true);
        assert_eq!(
            f.scheduler.next_game_check().map(Timestamp::as_millis),
            None
        );
        f.scheduler.game_check_if_due();
        assert_eq!(f.game.probes(), 0);
        f.scheduler.start();
        f.clock.set(T0 + 14_999);
        f.scheduler.game_check_if_due();
        assert_eq!(f.game.probes(), 0);
        f.clock.set(T0 + 15_000);
        let clock = f.clock.clone();
        f.backups.during_next_run(move || clock.set(T0 + 20_000));
        f.scheduler.game_check_if_due();
        assert_eq!(f.backups.triggers(), [GameStart]);
        assert_eq!(
            f.scheduler.next_game_check().map(Timestamp::as_millis),
            Some(T0 + 35_000)
        );
    }

    /// Copies through the port `backups`.
    fn copy<B: Backups>(backups: &B, trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
        backups.run(trigger)
    }

    #[tag(unit)]
    #[test]
    fn shared_copies_copy_like_the_copies() {
        let backups = FakeBackups::default();
        let shared = Arc::new(backups.clone());
        assert_eq!(copy(&shared, Daily).map(|run| run.trigger), Ok(Daily));
        backups.state().refused = true;
        assert_eq!(copy(&shared, Startup), Err(BackupError::NoBackupFolder));
        assert_eq!(backups.triggers(), [Daily, Startup]);
    }
}
