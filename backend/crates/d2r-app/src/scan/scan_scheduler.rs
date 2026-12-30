//! Schedule of the scans: a scan at startup, then every
//! `scanIntervalMinutes` minutes (0 = disabled), and, while the game runs, a check of the saves
//! every `liveScanSeconds` seconds (0 = disabled) that only scans if one of them changed. Both
//! intervals can be changed while the application runs.
//!
//! The scheduler only decides: the timers that call [`ScanScheduler::scan_if_due`] and
//! [`ScanScheduler::live_check_if_due`] at the times given by [`ScanScheduler::next_run`] and
//! [`ScanScheduler::next_live_check`] are those of the executable, on two threads: the live
//! check is not held up behind a periodic scan.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::game_process::GameProbe;
use crate::history::history_store::HistoryStore;
use crate::save_store::SaveStore;
use crate::scan::library::{ScanSettings, ScanTrigger};
use crate::scan::recorded_scans::RecordedScans;
use crate::scan::scan_history::ScanHistoryData;
use crate::settings::settings_store::SettingsStore;
use crate::settings::{AppSettings, Settings, SettingsError, SettingsUpdate, VersionedSettings};
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

/// The scans the scheduler starts.
pub trait Scans {
    /// Scans now, with the trigger `trigger`.
    fn refresh(&self, trigger: ScanTrigger);

    /// Scans with the trigger `trigger` only if a save changed since the last scan; whether a
    /// scan took place.
    fn refresh_if_changed(&self, trigger: ScanTrigger) -> bool;
}

/// The scans of the library, recorded in their history, with the current settings.
pub struct LibraryScans<S, C, H, T> {
    /// The library of the saves and the history of its scans.
    pub scans: Arc<RecordedScans<S, C, H>>,
    /// The settings: folder of the saves and languages.
    pub settings: Arc<AppSettings<T>>,
}

impl<S: SaveStore, C: Clock, H: HistoryStore<ScanHistoryData>, T: SettingsStore> Scans
    for LibraryScans<S, C, H, T>
{
    fn refresh(&self, trigger: ScanTrigger) {
        self.scans.refresh(&self.scan_settings(), trigger);
    }

    fn refresh_if_changed(&self, trigger: ScanTrigger) -> bool {
        self.scans
            .refresh_if_changed(&self.scan_settings(), trigger)
    }
}

impl<S, C, H, T: SettingsStore> LibraryScans<S, C, H, T> {
    /// Folder of the saves and languages of the current settings.
    fn scan_settings(&self) -> ScanSettings {
        ScanSettings::of(&self.settings.current())
    }
}

/// Changes the settings given by `update` (`PUT /api/settings`), then schedules again
/// the periodic scan and the live check of `scheduler` if their interval changed; the settings
/// after the change, with their version.
pub fn update_settings<S: SettingsStore, T: Scans, G: GameProbe, C: Clock>(
    settings: &AppSettings<S>,
    scheduler: &ScanScheduler<T, G, C>,
    update: &SettingsUpdate,
) -> Result<VersionedSettings, SettingsError> {
    let previous = settings.current();
    settings.update(update)?;
    let versioned = settings.versioned();
    follow_settings(scheduler, &previous, &versioned.settings);
    Ok(versioned)
}

/// Schedules the scans of `scheduler` again when the settings changed from `previous` to
/// `current`: their interval, the delay of the live check.
pub fn follow_settings<T: Scans, G: GameProbe, C: Clock>(
    scheduler: &ScanScheduler<T, G, C>,
    previous: &Settings,
    current: &Settings,
) {
    if current.scan_interval_minutes != previous.scan_interval_minutes {
        scheduler.reschedule(current.scan_interval_minutes);
    }
    if current.live_scan_seconds != previous.live_scan_seconds {
        scheduler.reschedule_live(current.live_scan_seconds);
    }
}

/// The periodic scan.
#[derive(Default)]
struct Periodic {
    /// Interval, none if disabled.
    interval: Option<Duration>,
    /// Time of the next scan, none if disabled.
    next_run: Option<Timestamp>,
}

/// The live check.
#[derive(Default)]
struct Live {
    /// Delay between two checks, zero if disabled.
    delay: Duration,
    /// Time of the next check, none if disabled.
    next_check: Option<Timestamp>,
    /// The game was running at the last check.
    live: bool,
}

/// Schedule of the scans of `scans`, while the game seen by `game` runs, by the clock `clock`.
pub struct ScanScheduler<T, G, C> {
    scans: T,
    game: G,
    clock: C,
    periodic: Mutex<Periodic>,
    live: Mutex<Live>,
}

impl<T: Scans, G: GameProbe, C: Clock> ScanScheduler<T, G, C> {
    /// A scheduler with nothing scheduled.
    pub fn new(scans: T, game: G, clock: C) -> Self {
        ScanScheduler {
            scans,
            game,
            clock,
            periodic: Mutex::default(),
            live: Mutex::default(),
        }
    }

    /// Schedules the periodic scan every `scan_interval_minutes` minutes and the live check
    /// every `live_scan_seconds` seconds, then scans at once (`Startup`).
    pub fn start(&self, scan_interval_minutes: i32, live_scan_seconds: i32) {
        self.reschedule(scan_interval_minutes);
        self.reschedule_live(live_scan_seconds);
        self.scans.refresh(ScanTrigger::Startup);
    }

    /// Schedules the periodic scan every `minutes` minutes from now, replacing the previous
    /// schedule; 0 (or less) disables it.
    pub fn reschedule(&self, minutes: i32) {
        let mut periodic = self.periodic();
        if minutes <= 0 {
            *periodic = Periodic::default();
            tracing::info!("Automatic scan disabled");
            return;
        }
        let interval = Duration::from_mins(u64::from(minutes.unsigned_abs()));
        periodic.interval = Some(interval);
        periodic.next_run = Some(self.clock.now() + interval);
        tracing::info!("Automatic scan every {minutes} min");
    }

    /// Schedules the live check every `seconds` seconds from now, replacing the previous
    /// schedule; 0 (or less) disables it, and the game is no longer seen as running.
    pub fn reschedule_live(&self, seconds: i32) {
        let mut live = self.live();
        if seconds <= 0 {
            *live = Live::default();
            tracing::info!("Live scan disabled");
            return;
        }
        live.delay = Duration::from_secs(u64::from(seconds.unsigned_abs()));
        live.next_check = Some(self.clock.now() + live.delay);
    }

    /// Time of the next periodic scan; none if it is disabled.
    pub fn next_run(&self) -> Option<Timestamp> {
        self.periodic().next_run
    }

    /// Time of the next live check; none if it is disabled.
    pub fn next_live_check(&self) -> Option<Timestamp> {
        self.live().next_check
    }

    /// Whether the game was running at the last live check (live scan active).
    pub fn is_live(&self) -> bool {
        self.live().live
    }

    /// Scans (`Scheduled`) if the time of the periodic scan has come, then schedules the next
    /// one an interval after the end of this one.
    pub fn scan_if_due(&self) {
        let now = self.clock.now();
        if !self.periodic().next_run.is_some_and(|at| now >= at) {
            return;
        }
        // without the lock: the schedule may change during the scan
        self.scans.refresh(ScanTrigger::Scheduled);
        let mut periodic = self.periodic();
        if let Some(interval) = periodic.interval {
            periodic.next_run = Some(self.clock.now() + interval);
        }
    }

    /// If the time of the live check has come: asks whether the game runs (a change is
    /// logged), scans (`Live`) if it runs and if a save changed, then schedules the next check
    /// a delay after the end of this one.
    pub fn live_check_if_due(&self) {
        let now = self.clock.now();
        let running = {
            let mut live = self.live();
            if !live.next_check.is_some_and(|at| now >= at) {
                return;
            }
            let running = self.game.is_running();
            if running != live.live {
                live.live = running;
                if running {
                    tracing::info!(
                        "Game started: live scan of the saves (every {} s)",
                        live.delay.as_secs()
                    );
                } else {
                    tracing::info!("Game closed: back to the periodic scan");
                }
            }
            running
        };
        if running {
            // without the lock: the schedule may change during the scan
            self.scans.refresh_if_changed(ScanTrigger::Live);
        }
        let mut live = self.live();
        if !live.delay.is_zero() {
            live.next_check = Some(self.clock.now() + live.delay);
        }
    }

    fn periodic(&self) -> MutexGuard<'_, Periodic> {
        self.periodic.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn live(&self) -> MutexGuard<'_, Live> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use d2r_test_tag::tag;
    use tracing::Level;

    use std::path::PathBuf;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::language::Language;

    use super::{LibraryScans, ScanScheduler, Scans, update_settings};
    use crate::game_process::GameProbe;
    use crate::history::history_store::HistoryPageSize;
    use crate::scan::library::{SaveLibrary, ScanSettings, ScanTrigger};
    use crate::scan::recorded_scans::RecordedScans;
    use crate::scan::scan_history::ScanFilter;
    use crate::scan::{Languages, MiscItems};
    use crate::settings::{AppSettings, ConfiguredSettings, SettingsError, SettingsUpdate};
    use crate::testing::clock::FakeClock;
    use crate::testing::history_store::FakeHistoryStore;
    use crate::testing::log_capture::captured;
    use crate::testing::save_store::{FakeStore, SAVES, saves};
    use crate::testing::settings_store::FakeSettingsStore;
    use crate::time::timestamp::Timestamp;

    const T0: i64 = 1_781_517_600_000;
    const MINUTE: i64 = 60_000;

    /// What the fake scans were asked, and what they do during a scan.
    #[derive(Default)]
    struct ScansState {
        refreshed: Vec<ScanTrigger>,
        checked: Vec<ScanTrigger>,
        during_scan: Option<Box<dyn FnOnce() + Send>>,
    }

    /// Scans that note what they are asked; the clones share their state.
    #[derive(Clone, Default)]
    struct FakeScans(Arc<Mutex<ScansState>>);

    impl FakeScans {
        fn state(&self) -> std::sync::MutexGuard<'_, ScansState> {
            self.0.lock().expect("scans")
        }

        /// Runs `action` during the next scan.
        fn during_next_scan(&self, action: impl FnOnce() + Send + 'static) {
            self.state().during_scan = Some(Box::new(action));
        }

        fn scan(&self) {
            let action = self.state().during_scan.take();
            if let Some(action) = action {
                action();
            }
        }

        fn refreshed(&self) -> Vec<ScanTrigger> {
            self.state().refreshed.clone()
        }

        fn checked(&self) -> Vec<ScanTrigger> {
            self.state().checked.clone()
        }
    }

    impl Scans for FakeScans {
        fn refresh(&self, trigger: ScanTrigger) {
            self.scan();
            self.state().refreshed.push(trigger);
        }

        fn refresh_if_changed(&self, trigger: ScanTrigger) -> bool {
            self.scan();
            self.state().checked.push(trigger);
            true
        }
    }

    /// Game whose state is set by the test; the clones share it.
    #[derive(Clone, Default)]
    struct FakeGame(Arc<(AtomicBool, AtomicUsize)>);

    impl FakeGame {
        fn set_running(&self, running: bool) {
            self.0.0.store(running, Ordering::SeqCst);
        }

        fn asked(&self) -> usize {
            self.0.1.load(Ordering::SeqCst)
        }
    }

    impl GameProbe for FakeGame {
        fn is_running(&self) -> bool {
            self.0.1.fetch_add(1, Ordering::SeqCst);
            self.0.0.load(Ordering::SeqCst)
        }
    }

    type Scheduler = ScanScheduler<FakeScans, FakeGame, FakeClock>;

    /// A scheduler, its scans, its game and its clock, which stays at `T0` until the test
    /// sets it.
    fn scheduler() -> (Arc<Scheduler>, FakeScans, FakeGame, FakeClock) {
        let (scans, game, clock) = (
            FakeScans::default(),
            FakeGame::default(),
            FakeClock::new(T0, 0),
        );
        let scheduler = ScanScheduler::new(scans.clone(), game.clone(), clock.clone());
        (Arc::new(scheduler), scans, game, clock)
    }

    fn info(message: &str) -> (Level, String) {
        (Level::INFO, message.to_owned())
    }

    #[tag(unit)]
    #[test]
    fn nothing_is_scheduled_before_the_start() {
        let (scheduler, scans, game, clock) = scheduler();
        clock.set(T0 + 1000 * MINUTE);
        scheduler.scan_if_due();
        scheduler.live_check_if_due();
        assert_eq!(
            (
                scheduler.next_run().map(Timestamp::as_millis),
                scheduler.next_live_check().map(Timestamp::as_millis)
            ),
            (None, None)
        );
        assert!(!scheduler.is_live());
        assert_eq!(
            (scans.refreshed(), scans.checked(), game.asked()),
            (vec![], vec![], 0)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_start_schedules_the_scans_then_scans_at_once() {
        let (scheduler, scans, _, _) = scheduler();
        let ((), logged) = captured(|| scheduler.start(10, 2));
        assert_eq!(scans.refreshed(), [ScanTrigger::Startup]);
        assert_eq!(
            scheduler.next_run().map(Timestamp::as_millis),
            Some(T0 + 10 * MINUTE)
        );
        assert_eq!(
            scheduler.next_live_check().map(Timestamp::as_millis),
            Some(T0 + 2000)
        );
        assert_eq!(logged, [info("Automatic scan every 10 min")]);
    }

    #[tag(unit)]
    #[test]
    fn the_periodic_scan_runs_when_due_and_the_next_one_an_interval_after_its_end() {
        let (scheduler, scans, _, clock) = scheduler();
        scheduler.reschedule(1);
        clock.set(T0 + MINUTE - 1);
        scheduler.scan_if_due();
        assert_eq!(scans.refreshed(), []);
        clock.set(T0 + MINUTE);
        let ending = clock.clone();
        scans.during_next_scan(move || ending.set(T0 + MINUTE + 500));
        scheduler.scan_if_due();
        assert_eq!(scans.refreshed(), [ScanTrigger::Scheduled]);
        assert_eq!(
            scheduler.next_run().map(Timestamp::as_millis),
            Some(T0 + 2 * MINUTE + 500)
        );
        scheduler.scan_if_due();
        assert_eq!(scans.refreshed(), [ScanTrigger::Scheduled]);
    }

    #[tag(unit)]
    #[test]
    fn a_new_interval_replaces_the_previous_schedule() {
        let (scheduler, scans, _, clock) = scheduler();
        scheduler.reschedule(10);
        clock.set(T0 + MINUTE);
        let ((), logged) = captured(|| scheduler.reschedule(5));
        assert_eq!(
            scheduler.next_run().map(Timestamp::as_millis),
            Some(T0 + 6 * MINUTE)
        );
        assert_eq!(logged, [info("Automatic scan every 5 min")]);
        clock.set(T0 + 6 * MINUTE);
        scheduler.scan_if_due();
        assert_eq!(scans.refreshed(), [ScanTrigger::Scheduled]);
    }

    #[tag(unit)]
    #[test]
    fn the_periodic_scan_is_disabled_at_zero() {
        let (scheduler, scans, _, clock) = scheduler();
        scheduler.reschedule(1);
        let ((), logged) = captured(|| scheduler.reschedule(0));
        assert_eq!(scheduler.next_run().map(Timestamp::as_millis), None);
        assert_eq!(logged, [info("Automatic scan disabled")]);
        clock.set(T0 + 1000 * MINUTE);
        scheduler.scan_if_due();
        assert_eq!(scans.refreshed(), []);
    }

    #[tag(unit)]
    #[test]
    fn the_periodic_scan_disabled_during_a_scan_is_not_scheduled_again() {
        let (scheduler, scans, _, clock) = scheduler();
        scheduler.reschedule(1);
        clock.set(T0 + MINUTE);
        let settings = Arc::clone(&scheduler);
        scans.during_next_scan(move || settings.reschedule(0));
        scheduler.scan_if_due();
        assert_eq!(scans.refreshed(), [ScanTrigger::Scheduled]);
        assert_eq!(scheduler.next_run().map(Timestamp::as_millis), None);
    }

    #[tag(unit)]
    #[test]
    fn the_live_check_does_nothing_while_the_game_does_not_run() {
        let (scheduler, scans, game, clock) = scheduler();
        scheduler.reschedule_live(2);
        clock.set(T0 + 2000);
        let ((), logged) = captured(|| scheduler.live_check_if_due());
        assert_eq!(game.asked(), 1);
        assert!(!scheduler.is_live());
        assert_eq!((scans.checked(), logged), (vec![], vec![]));
    }

    #[tag(unit)]
    #[test]
    fn the_live_check_scans_while_the_game_runs_and_logs_its_start_and_its_end() {
        let (scheduler, scans, game, clock) = scheduler();
        scheduler.reschedule_live(2);
        game.set_running(true);
        let mut logs = Vec::new();
        for check in 1..=3 {
            if check == 3 {
                game.set_running(false);
            }
            clock.set(T0 + 2000 * check);
            let ((), logged) = captured(|| scheduler.live_check_if_due());
            logs.extend(logged);
            assert_eq!(scheduler.is_live(), check < 3);
        }
        assert_eq!(scans.checked(), [ScanTrigger::Live, ScanTrigger::Live]);
        assert_eq!(
            logs,
            [
                info("Game started: live scan of the saves (every 2 s)"),
                info("Game closed: back to the periodic scan")
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_live_check_runs_when_due_and_the_next_one_a_delay_after_its_end() {
        let (scheduler, scans, game, clock) = scheduler();
        scheduler.reschedule_live(3);
        game.set_running(true);
        clock.set(T0 + 2999);
        scheduler.live_check_if_due();
        assert_eq!(game.asked(), 0);
        clock.set(T0 + 3000);
        let ending = clock.clone();
        scans.during_next_scan(move || ending.set(T0 + 3400));
        scheduler.live_check_if_due();
        assert_eq!(scans.checked(), [ScanTrigger::Live]);
        assert_eq!(
            scheduler.next_live_check().map(Timestamp::as_millis),
            Some(T0 + 6400)
        );
        scheduler.live_check_if_due();
        assert_eq!(game.asked(), 1);
    }

    #[tag(unit)]
    #[test]
    fn the_live_check_disabled_at_zero_is_no_longer_live() {
        let (scheduler, scans, game, clock) = scheduler();
        scheduler.reschedule_live(2);
        game.set_running(true);
        clock.set(T0 + 2000);
        scheduler.live_check_if_due();
        assert!(scheduler.is_live());
        let ((), logged) = captured(|| scheduler.reschedule_live(0));
        assert!(!scheduler.is_live());
        assert_eq!(scheduler.next_live_check().map(Timestamp::as_millis), None);
        assert_eq!(logged, [info("Live scan disabled")]);
        clock.set(T0 + 1000 * MINUTE);
        scheduler.live_check_if_due();
        assert_eq!((game.asked(), scans.checked().len()), (1, 1));
    }

    #[tag(unit)]
    #[test]
    fn a_new_delay_replaces_the_previous_live_schedule_without_log() {
        let (scheduler, _, game, clock) = scheduler();
        scheduler.reschedule_live(2);
        clock.set(T0 + 1000);
        let ((), logged) = captured(|| scheduler.reschedule_live(5));
        assert_eq!(
            scheduler.next_live_check().map(Timestamp::as_millis),
            Some(T0 + 6000)
        );
        assert_eq!(logged, []);
        clock.set(T0 + 5999);
        scheduler.live_check_if_due();
        assert_eq!(game.asked(), 0);
    }

    #[tag(unit)]
    #[test]
    fn the_live_check_disabled_during_a_scan_is_not_scheduled_again() {
        let (scheduler, scans, game, clock) = scheduler();
        scheduler.reschedule_live(2);
        game.set_running(true);
        clock.set(T0 + 2000);
        let settings = Arc::clone(&scheduler);
        scans.during_next_scan(move || settings.reschedule_live(0));
        scheduler.live_check_if_due();
        assert_eq!(scans.checked(), [ScanTrigger::Live]);
        assert_eq!(scheduler.next_live_check().map(Timestamp::as_millis), None);
        assert!(!scheduler.is_live());
    }

    /// Settings of the folder `saves`, scan every 10 minutes and live check every 2 seconds,
    /// interface in French and items in English.
    fn app_settings() -> AppSettings<FakeSettingsStore> {
        AppSettings::new(
            &ConfiguredSettings {
                language: "fr".to_owned(),
                ..ConfiguredSettings::default()
            },
            FakeSettingsStore::empty(),
            || PathBuf::from(SAVES),
        )
    }

    #[tag(unit)]
    #[test]
    fn a_new_interval_or_delay_reschedules_only_what_changed() {
        let (scheduler, _, _, clock) = scheduler();
        let settings = app_settings();
        scheduler.start(10, 2);
        clock.set(T0 + 1000);
        let interval = SettingsUpdate {
            scan_interval_minutes: Some(5),
            live_scan_seconds: Some(2),
            ..SettingsUpdate::default()
        };
        let (updated, logged) = captured(|| update_settings(&settings, &scheduler, &interval));
        // the settings after the change, with their version
        let updated = updated.map(|s| (s.settings.scan_interval_minutes, s.version));
        assert_eq!(updated, Ok((5, 2)));
        assert_eq!(logged, [info("Automatic scan every 5 min")]);
        assert_eq!(
            scheduler.next_run().map(Timestamp::as_millis),
            Some(T0 + 1000 + 5 * MINUTE)
        );
        assert_eq!(
            scheduler.next_live_check().map(Timestamp::as_millis),
            Some(T0 + 2000)
        );
        let live = SettingsUpdate {
            scan_interval_minutes: Some(5),
            live_scan_seconds: Some(4),
            ..SettingsUpdate::default()
        };
        clock.set(T0 + 1500);
        let (updated, logged) = captured(|| update_settings(&settings, &scheduler, &live));
        let updated = updated.map(|s| (s.settings.live_scan_seconds, s.version));
        assert_eq!(updated, Ok((4, 3)));
        assert_eq!(logged, []);
        assert_eq!(
            scheduler.next_run().map(Timestamp::as_millis),
            Some(T0 + 1000 + 5 * MINUTE)
        );
        assert_eq!(
            scheduler.next_live_check().map(Timestamp::as_millis),
            Some(T0 + 5500)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_refused_update_reschedules_nothing() {
        let (scheduler, _, _, clock) = scheduler();
        let settings = app_settings();
        scheduler.start(10, 2);
        clock.set(T0 + 1000);
        let refused = SettingsUpdate {
            scan_interval_minutes: Some(5),
            live_scan_seconds: Some(-1),
            ..SettingsUpdate::default()
        };
        assert_eq!(
            update_settings(&settings, &scheduler, &refused),
            Err(SettingsError::LiveScanOutOfRange { max: 3600 })
        );
        assert_eq!(
            scheduler.next_run().map(Timestamp::as_millis),
            Some(T0 + 10 * MINUTE)
        );
        assert_eq!(
            scheduler.next_live_check().map(Timestamp::as_millis),
            Some(T0 + 2000)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_library_is_scanned_with_the_current_settings_and_each_scan_recorded() {
        let library = Arc::new(SaveLibrary::new(
            FakeStore::new(&["Azula.d2s", "Mules/Toto.d2s"], &["Mules"]),
            FakeClock::new(1000, 25),
        ));
        let settings = Arc::new(app_settings());
        let recorded = Arc::new(RecordedScans::new(
            Arc::clone(&library),
            FakeHistoryStore::default(),
        ));
        let scans = LibraryScans {
            scans: Arc::clone(&recorded),
            settings: Arc::clone(&settings),
        };
        scans.refresh(ScanTrigger::Manual);
        let english = ScanSettings {
            saves_dir: PathBuf::from(SAVES),
            languages: Languages {
                ui: Language::Fr,
                items: Language::En,
            },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        };
        // the root and its archive folder
        assert_eq!(library.current(&english).characters.len(), 2);
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Manual));
        assert!(!scans.refresh_if_changed(ScanTrigger::Live));
        let mules = SettingsUpdate {
            saves_dir: Some(saves("Mules").to_string_lossy().into_owned()),
            item_language: Some(Language::Fr),
            ..SettingsUpdate::default()
        };
        settings.update(&mules).expect("settings");
        assert!(scans.refresh_if_changed(ScanTrigger::Live));
        let snapshot = library.current(&ScanSettings {
            saves_dir: saves("Mules"),
            languages: Languages {
                ui: Language::Fr,
                items: Language::Fr,
            },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        });
        assert_eq!(
            snapshot
                .characters
                .iter()
                .map(|c| c.name.as_str())
                .collect::<Vec<_>>(),
            ["Toto"]
        );
        assert_eq!(library.last_trigger(), Some(ScanTrigger::Live));
        let triggers: Vec<ScanTrigger> = recorded
            .page(
                ScanFilter::All,
                0,
                HistoryPageSize::new(10).expect("a page size"),
            )
            .items
            .iter()
            .map(|r| r.trigger)
            .collect();
        assert_eq!(triggers, [ScanTrigger::Live, ScanTrigger::Manual]);
    }
}
