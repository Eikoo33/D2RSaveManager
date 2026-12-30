//! The scans recorded in their history: the use case that takes the snapshot of the library
//! and, when it scanned, records the scan in the history of the scans, then runs the step
//! after the scans (the refresh of the favourite lists), before it returns. The library knows
//! neither the history nor that step; this use case sequences them.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::history::history_store::{HistoryPageSize, HistoryStore, RunPage};
use crate::save_store::SaveStore;
use crate::scan::library::{SaveLibrary, ScanRun, ScanSettings, ScanTrigger};
use crate::scan::scan_history::{ScanFilter, ScanHistory, ScanHistoryData, ScanRecord};
use crate::scan::snapshot::Snapshot;
use crate::time::clock::Clock;

/// A step run after each scan, given its snapshot.
type AfterScan = Box<dyn Fn(&Snapshot) + Send + Sync>;

/// The library of the saves and the history of its scans, kept through a history store.
///
/// `recording`, held from the start of a scan to the end of its step after the scans, keeps
/// the records and the steps in the order of the scans. It is taken before the lock of the
/// library's scans.
pub struct RecordedScans<S, C, H> {
    library: Arc<SaveLibrary<S, C>>,
    history: ScanHistory<H>,
    after_scan: AfterScan,
    recording: Mutex<()>,
}

impl<S: SaveStore, C: Clock, H: HistoryStore<ScanHistoryData>> RecordedScans<S, C, H> {
    /// The scans of `library`, recorded in the history read from `store`.
    pub fn new(library: Arc<SaveLibrary<S, C>>, store: H) -> Self {
        RecordedScans {
            library,
            history: ScanHistory::new(store),
            after_scan: Box::new(|_| {}),
            recording: Mutex::default(),
        }
    }

    /// The current snapshot (see [`SaveLibrary::current`]); the scan it took, if any, is
    /// recorded. A fresh snapshot is given at once, even while a scan runs.
    pub fn snapshot(&self, settings: &ScanSettings) -> Arc<Snapshot> {
        // a fresh snapshot is given without waiting for a scan in progress
        if let Some(snapshot) = self.library.fresh(settings) {
            return snapshot;
        }
        let _recording = self.recording();
        let (snapshot, run) = self.library.current_run(settings);
        if let Some(run) = run {
            self.recorded(&run);
        }
        snapshot
    }

    /// These scans, each followed by `step`, given its snapshot once it is recorded.
    pub fn after_each_scan(self, step: impl Fn(&Snapshot) + Send + Sync + 'static) -> Self {
        RecordedScans {
            after_scan: Box::new(step),
            ..self
        }
    }

    /// Scans now with the trigger `trigger` (see [`SaveLibrary::refresh`]) and records the
    /// scan.
    pub fn refresh(&self, settings: &ScanSettings, trigger: ScanTrigger) {
        let _recording = self.recording();
        self.recorded(&self.library.refresh(settings, trigger));
    }

    /// Scans with the trigger `trigger` only if the saves changed (see
    /// [`SaveLibrary::refresh_if_changed`]) and records the scan; whether a scan took place.
    pub fn refresh_if_changed(&self, settings: &ScanSettings, trigger: ScanTrigger) -> bool {
        let _recording = self.recording();
        let run = self.library.refresh_if_changed(settings, trigger);
        if let Some(run) = &run {
            self.recorded(run);
        }
        run.is_some()
    }

    /// What `work` returns, run while no scan runs nor records (no scan starts before it
    /// ends), then the history of the scans read again from its store, which `work` may have
    /// replaced (an import of the data).
    pub fn replacing_history<T>(&self, work: impl FnOnce() -> T) -> T {
        let _recording = self.recording();
        let done = work();
        self.history.reload();
        done
    }

    /// The page `page` of `size` scans of the history among those `filter` shows, the most
    /// recent first.
    pub fn page(
        &self,
        filter: ScanFilter,
        page: u32,
        size: HistoryPageSize,
    ) -> RunPage<ScanRecord> {
        self.history.page(filter, page, size)
    }

    /// Records `run` in the history, then runs the step after the scans on its snapshot.
    fn recorded(&self, run: &ScanRun) {
        self.history.record(run);
        (self.after_scan)(&run.snapshot);
    }

    /// The lock of the records; a thread that panicked while holding it left nothing half
    /// done, as it guards no data.
    fn recording(&self) -> MutexGuard<'_, ()> {
        self.recording
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::{Arc, Mutex, mpsc};
    use std::thread;
    use std::time::Duration;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::language::Language;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::RecordedScans;
    use crate::history::history_store::HistoryPageSize;
    use crate::save_store::SaveStore;
    use crate::scan::library::{SaveLibrary, ScanSettings, ScanTrigger};
    use crate::scan::scan_history::{ScanFilter, ScanHistoryData};
    use crate::scan::{Languages, MiscItems};
    use crate::testing::clock::FakeClock;
    use crate::testing::history_store::FakeHistoryStore;
    use crate::testing::log_capture::captured;
    use crate::testing::save_store::{FakeStore, GatedStore, SAVES, WAIT};

    const ENGLISH: Languages = Languages {
        ui: Language::En,
        items: Language::En,
    };

    fn settings() -> ScanSettings {
        ScanSettings {
            saves_dir: Path::new(SAVES).to_path_buf(),
            languages: ENGLISH,
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        }
    }

    /// The library of the save `Azula.d2s`, the clock starting at 1000 and advancing by 25 ms.
    fn library() -> Arc<SaveLibrary<FakeStore, FakeClock>> {
        Arc::new(SaveLibrary::new(
            FakeStore::new(&["Azula.d2s"], &[]),
            FakeClock::new(1000, 25),
        ))
    }

    /// The scans of `library`, recorded through `store`.
    fn recorded(
        library: &Arc<SaveLibrary<FakeStore, FakeClock>>,
        store: &FakeHistoryStore,
    ) -> RecordedScans<FakeStore, FakeClock, FakeHistoryStore> {
        RecordedScans::new(Arc::clone(library), store.clone())
    }

    /// Trigger, start and files read again and from the cache of the scans of the history,
    /// the oldest first, as read by `page()`.
    fn recorded_runs<S: SaveStore>(
        scans: &RecordedScans<S, FakeClock, FakeHistoryStore>,
    ) -> Vec<(ScanTrigger, i64, usize, usize)> {
        let mut runs: Vec<_> = scans
            .page(
                ScanFilter::All,
                0,
                HistoryPageSize::new(100).expect("a page size"),
            )
            .items
            .iter()
            .map(|r| {
                (
                    r.trigger,
                    r.started_at.as_millis(),
                    r.reparsed_files,
                    r.cached_files,
                )
            })
            .collect();
        runs.reverse();
        runs
    }

    /// Number of scans in the history last written to `store`.
    fn written(store: &FakeHistoryStore) -> usize {
        store.scans().map_or(0, |data| data.runs.len())
    }

    #[tag(unit)]
    #[test]
    fn each_scan_is_in_the_history_when_the_call_that_took_it_returns() {
        let library = library();
        let store = FakeHistoryStore::default();
        let scans = recorded(&library, &store);
        let first = scans.snapshot(&settings());
        assert_eq!(
            (recorded_runs(&scans), written(&store)),
            (vec![(ScanTrigger::Startup, 1000, 1, 0)], 1)
        );
        // a fresh snapshot is not scanned again
        assert!(Arc::ptr_eq(&first, &scans.snapshot(&settings())));
        scans.refresh(&settings(), ScanTrigger::Manual);
        assert!(!scans.refresh_if_changed(&settings(), ScanTrigger::Live));
        assert_eq!(written(&store), 2);
        library.invalidate();
        scans.snapshot(&settings());
        library.invalidate();
        assert!(scans.refresh_if_changed(&settings(), ScanTrigger::Live));
        assert_eq!(
            recorded_runs(&scans),
            [
                (ScanTrigger::Startup, 1000, 1, 0),
                (ScanTrigger::Manual, 1125, 0, 1),
                (ScanTrigger::Change, 1200, 0, 1),
                (ScanTrigger::Live, 1275, 0, 1),
            ]
        );
        assert_eq!(written(&store), 4);
    }

    #[tag(unit)]
    #[test]
    fn each_scan_is_followed_by_the_step_after_the_scans_once_recorded() {
        let library = library();
        let store = FakeHistoryStore::default();
        let steps = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&steps);
        let history = store.clone();
        let scans = recorded(&library, &store).after_each_scan(move |snapshot| {
            // the scan is already in the history
            seen.lock()
                .expect("steps")
                .push((snapshot.scanned_at.as_millis(), written(&history)));
        });
        let first = scans.snapshot(&settings());
        scans.snapshot(&settings());
        scans.refresh(&settings(), ScanTrigger::Manual);
        let manual = library.current(&settings());
        assert!(!scans.refresh_if_changed(&settings(), ScanTrigger::Live));
        library.invalidate();
        assert!(scans.refresh_if_changed(&settings(), ScanTrigger::Live));
        let live = library.current(&settings());

        // one step per scan, none for a fresh snapshot nor for unchanged saves
        assert_eq!(
            steps.lock().expect("steps").clone(),
            [
                (first.scanned_at.as_millis(), 1),
                (manual.scanned_at.as_millis(), 2),
                (live.scanned_at.as_millis(), 3),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_history_that_cannot_be_written_does_not_fail_the_scan() {
        let library = library();
        let scans = recorded(&library, &FakeHistoryStore::default().unwritable());
        let (snapshot, logged) = captured(|| scans.snapshot(&settings()));
        assert!(Arc::ptr_eq(&snapshot, &library.current(&settings())));
        // the scan logged, then the failed write of its record
        assert_eq!(
            logged[logged.len() - 2..],
            [
                (
                    Level::INFO,
                    "Scan (STARTUP): 1 characters, 0 items in 100 ms (1 files read again, 0 taken from the cache)"
                        .to_owned()
                ),
                (
                    Level::WARN,
                    "Cannot write the history of the scans: disk full".to_owned()
                ),
            ]
        );
        assert_eq!(recorded_runs(&scans), [(ScanTrigger::Startup, 1000, 1, 0)]);
    }

    #[tag(unit)]
    #[test]
    fn scans_started_from_several_threads_are_recorded_in_the_order_they_took_place() {
        let library = library();
        let store = FakeHistoryStore::default();
        let scans = recorded(&library, &store);
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    for _ in 0..20 {
                        scans.refresh(&settings(), ScanTrigger::Manual);
                    }
                });
            }
        });
        let runs = store.scans().expect("written").runs;
        let starts: Vec<i64> = runs.iter().map(|r| r.started_at.as_millis()).collect();
        let mut in_scan_order = starts.clone();
        in_scan_order.sort_unstable();
        assert_eq!(runs.len(), 160);
        assert_eq!(starts, in_scan_order);
    }

    #[tag(unit)]
    #[test]
    fn a_history_replaced_waits_for_the_scan_in_progress_then_is_read_again() {
        let store = GatedStore::new(FakeStore::new(&["Azula.d2s"], &[]));
        let library = Arc::new(SaveLibrary::new(store.clone(), FakeClock::new(1000, 25)));
        let histories = FakeHistoryStore::default();
        let scans = RecordedScans::new(library, histories.clone());
        let _ = scans.snapshot(&settings());
        let (reached, release) = store.arm();
        let (scans, histories) = (&scans, &histories);
        let (during_scan, replaced) = thread::scope(|scope| {
            scope.spawn(|| scans.refresh(&settings(), ScanTrigger::Manual));
            reached.recv_timeout(WAIT).expect("scan started");
            let (ran, ran_rx) = mpsc::channel();
            let replacing = scope.spawn(move || {
                scans.replacing_history(|| {
                    let _ = ran.send(());
                    let _ = histories.clone().with_scans(ScanHistoryData::default());
                    "replaced"
                })
            });
            let during_scan = ran_rx.recv_timeout(Duration::from_millis(200));
            release.send(()).expect("scan waiting");
            ran_rx
                .recv_timeout(WAIT)
                .expect("run once the scan recorded");
            (during_scan, replacing.join().expect("replaced"))
        });
        assert!(during_scan.is_err(), "the work ran during the scan");
        assert_eq!(replaced, "replaced");
        // the two scans were written, then replaced by the work
        assert_eq!(
            scans
                .page(
                    ScanFilter::All,
                    0,
                    HistoryPageSize::new(20).expect("a page size")
                )
                .total,
            0
        );
    }

    #[tag(unit)]
    #[test]
    fn a_read_of_a_fresh_snapshot_does_not_wait_for_a_scan_in_progress() {
        let store = GatedStore::new(FakeStore::new(&["Azula.d2s"], &[]));
        let library = Arc::new(SaveLibrary::new(store.clone(), FakeClock::new(1000, 25)));
        let scans = RecordedScans::new(library, FakeHistoryStore::default());
        let first = scans.snapshot(&settings());
        let (reached, release) = store.arm();
        let scans = &scans;
        let seen = thread::scope(|scope| {
            scope.spawn(|| scans.refresh(&settings(), ScanTrigger::Manual));
            reached.recv_timeout(WAIT).expect("scan started");
            let (read, read_rx) = mpsc::channel();
            scope.spawn(move || {
                let _ = read.send(scans.snapshot(&settings()));
            });
            let seen = read_rx.recv_timeout(WAIT);
            release.send(()).expect("scan waiting");
            seen
        });
        let snapshot = seen.expect("the read waited for the scan");
        assert!(Arc::ptr_eq(&snapshot, &first));
        assert_eq!(
            scans
                .page(
                    ScanFilter::All,
                    0,
                    HistoryPageSize::new(20).expect("a page size")
                )
                .total,
            2
        );
    }

    #[tag(unit)]
    #[test]
    fn a_read_without_snapshot_shares_the_scan_in_progress_recorded_once() {
        let store = GatedStore::new(FakeStore::new(&["Azula.d2s"], &[]));
        let library = Arc::new(SaveLibrary::new(store.clone(), FakeClock::new(1000, 25)));
        let scans = RecordedScans::new(Arc::clone(&library), FakeHistoryStore::default());
        let (reached, release) = store.arm();
        let scans = &scans;
        let shared = thread::scope(|scope| {
            scope.spawn(|| scans.refresh(&settings(), ScanTrigger::Manual));
            reached.recv_timeout(WAIT).expect("scan started");
            let reader = scope.spawn(|| scans.snapshot(&settings()));
            // without snapshot, the read waits for the scan in progress
            thread::sleep(Duration::from_millis(200));
            assert!(!reader.is_finished());
            release.send(()).expect("scan waiting");
            reader.join().expect("reader thread")
        });
        assert!(Arc::ptr_eq(&shared, &library.current(&settings())));
        assert_eq!(recorded_runs(scans), [(ScanTrigger::Manual, 1000, 1, 0)]);
    }
}
