//! The copies of the saves and their history: each copy that ran is in the history when the
//! call that started it returns, and is seen running until it is recorded.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};

use crate::backup::backup_history::{BackupHistory, BackupHistoryData, BackupRecord};
use crate::backup::backup_scheduler::Backups;
use crate::backup::{BackupError, BackupRun, BackupTrigger};
use crate::exclusive_work::ExclusiveWork;
use crate::history::history_store::{HistoryPageSize, HistoryStore, RunPage};

/// The copies of `backups`, each one recorded in the history kept through a [`HistoryStore`].
pub struct RecordedBackups<B, H> {
    backups: B,
    history: BackupHistory<H>,
    /// Held from the start of a copy to the end of its record: the copies are recorded in
    /// their order.
    recording: Mutex<()>,
    /// Set from the start of a copy to the end of its record: a copy no longer seen running
    /// is in the history.
    running: AtomicBool,
    /// The work that holds `recording`, none while a copy holds it or while it is free. Held
    /// while `recording` is tried, taken by a work and given back: a work refused reads what
    /// holds it.
    working: Mutex<Option<ExclusiveWork>>,
}

/// The hold of a work on the copies: given back, even by a work that panicked, while
/// `working` is held, so that no work refused meanwhile reads a work that ended.
struct Held<'a> {
    working: &'a Mutex<Option<ExclusiveWork>>,
    recording: Option<MutexGuard<'a, ()>>,
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        let mut working = self.working.lock().unwrap_or_else(PoisonError::into_inner);
        *working = None;
        self.recording = None;
    }
}

impl<B: Backups, H: HistoryStore<BackupHistoryData>> RecordedBackups<B, H> {
    /// The copies of `backups`, recorded in the history read from `store`.
    pub fn new(backups: B, store: H) -> Self {
        RecordedBackups {
            backups,
            history: BackupHistory::new(store),
            recording: Mutex::new(()),
            running: AtomicBool::new(false),
            working: Mutex::new(None),
        }
    }

    /// The page `page` of `size` copies, the most recent first (`GET /api/backup/runs`).
    pub fn page(&self, page: u32, size: HistoryPageSize) -> RunPage<BackupRecord> {
        self.history.page(page, size)
    }

    /// Whether a copy is running or being recorded: once it is no longer seen running, it is
    /// the last one of the history.
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// What `work`, of the kind `kind`, gives, done while no copy runs nor is being recorded
    /// and while no other work runs: a copy asked meanwhile waits for its end. Refused, `work`
    /// not done, with what runs: `None` for a copy, the kind of the other work otherwise.
    pub fn unless_running<T>(
        &self,
        kind: ExclusiveWork,
        work: impl FnOnce() -> T,
    ) -> Result<T, Option<ExclusiveWork>> {
        let held = {
            let mut working = self.working.lock().unwrap_or_else(PoisonError::into_inner);
            let recording = match self.recording.try_lock() {
                Ok(recording) => recording,
                // a copy or a work that panicked: none runs any more
                Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
                Err(TryLockError::WouldBlock) => return Err(*working),
            };
            *working = Some(kind);
            Held {
                working: &self.working,
                recording: Some(recording),
            }
        };
        let done = work();
        drop(held);
        Ok(done)
    }

    /// Whether no copy runs nor is being recorded and no work runs: refused with what runs
    /// otherwise, as [`RecordedBackups::unless_running`] refuses it. Nothing is held: a copy or
    /// a work may start right after.
    pub fn idle(&self) -> Result<(), Option<ExclusiveWork>> {
        let working = self.working.lock().unwrap_or_else(PoisonError::into_inner);
        match self.recording.try_lock() {
            Err(TryLockError::WouldBlock) => Err(*working),
            // a copy or a work that panicked: none runs any more
            Ok(_) | Err(TryLockError::Poisoned(_)) => Ok(()),
        }
    }

    /// Reads the history of the copies again from its store, which an import of the data
    /// replaced; called from a work of [`RecordedBackups::unless_running`], so that no copy is
    /// recorded meanwhile.
    pub fn reload_history(&self) {
        self.history.reload();
    }

    /// The last copy recorded, none before the first one (`lastRun` of `GET /api/backup`).
    pub fn last(&self) -> Option<BackupRecord> {
        self.history.last()
    }
}

impl<B: Backups, H: HistoryStore<BackupHistoryData>> Backups for RecordedBackups<B, H> {
    /// Copies the saves (`trigger`), then records the copy in the history; a refused copy is
    /// not recorded. The copy is seen running until it is recorded.
    fn run(&self, trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
        let _recording = self
            .recording
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.running.store(true, Ordering::SeqCst);
        let run = self.backups.run(trigger);
        if let Ok(run) = &run {
            self.history.record(run);
        }
        self.running.store(false, Ordering::SeqCst);
        run
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, MutexGuard};
    use std::thread::{self, JoinHandle};
    use std::time::Duration;

    use d2r_test_tag::tag;
    use tracing::Level;

    use super::RecordedBackups;
    use crate::backup::backup_history::{BackupHistoryData, BackupRecord};
    use crate::backup::backup_scheduler::Backups;
    use crate::backup::{BackupError, BackupRun, BackupTrigger};
    use crate::exclusive_work::ExclusiveWork;
    use crate::history::history_store::HistoryPageSize;
    use crate::testing::bounded_wait::received;
    use crate::testing::history_store::FakeHistoryStore;
    use crate::testing::log_capture::captured;
    use crate::time::timestamp::Timestamp;

    /// A copy numbered `n` (its start), started by `trigger`, that copied nothing.
    fn run(n: i64, trigger: BackupTrigger) -> BackupRun {
        BackupRun {
            started_at: Timestamp::from_millis(n),
            duration: Duration::from_millis(250),
            trigger,
            source_dir: "C:\\D2R\\saves".to_owned(),
            target_dirs: vec!["C:\\copies\\20261210".to_owned()],
            created_folder: false,
            copied_files: 0,
            unchanged_files: 3,
            copied_bytes: 0,
            failed_files: 0,
            copied_names: None,
            error: None,
            failures: Vec::new(),
            git: None,
        }
    }

    /// What the fake copies did and do.
    #[derive(Default)]
    struct State {
        /// Copies that ran.
        runs: i64,
        /// Every copy is refused.
        refused: bool,
        /// Done during the next copy, once it is numbered.
        during_run: Option<Box<dyn FnOnce() + Send>>,
    }

    /// Copies numbered from 1 in the order they start; its clones share them.
    #[derive(Clone, Default)]
    struct FakeBackups(Arc<Mutex<State>>);

    impl FakeBackups {
        fn refusing() -> Self {
            let backups = FakeBackups::default();
            backups.state().refused = true;
            backups
        }

        fn state(&self) -> MutexGuard<'_, State> {
            self.0.lock().expect("backups")
        }
    }

    impl Backups for FakeBackups {
        fn run(&self, trigger: BackupTrigger) -> Result<BackupRun, BackupError> {
            let (n, action) = {
                let mut state = self.state();
                if state.refused {
                    return Err(BackupError::NoBackupFolder);
                }
                state.runs += 1;
                (state.runs, state.during_run.take())
            };
            if let Some(action) = action {
                action();
            }
            Ok(run(n, trigger))
        }
    }

    type Recorded = RecordedBackups<FakeBackups, FakeHistoryStore>;

    /// The answer to a work of the tests: what it gives, or what runs.
    type Answer = Result<u8, Option<ExclusiveWork>>;

    /// Numbers and starts of the copies written to `store`.
    fn written(store: &FakeHistoryStore) -> Vec<(u64, i64)> {
        store
            .backups()
            .expect("written")
            .runs
            .iter()
            .map(|r| (r.id, r.run.started_at.as_millis()))
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn a_copy_is_in_the_history_and_written_when_its_call_returns() {
        let store = FakeHistoryStore::default();
        let recorded = RecordedBackups::new(FakeBackups::default(), store.clone());
        assert_eq!(
            recorded.run(BackupTrigger::Manual),
            Ok(run(1, BackupTrigger::Manual))
        );
        let expected = BackupRecord {
            id: 1,
            run: run(1, BackupTrigger::Manual),
        };
        assert_eq!(
            recorded
                .page(0, HistoryPageSize::new(20).expect("a page size"))
                .items,
            std::slice::from_ref(&expected)
        );
        assert_eq!(
            store.backups(),
            Some(BackupHistoryData {
                runs: vec![expected]
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_copies_follow_those_of_the_history_read() {
        let older = BackupHistoryData {
            runs: vec![BackupRecord {
                id: 7,
                run: run(70, BackupTrigger::Daily),
            }],
        };
        let store = FakeHistoryStore::default().with_backups(older);
        let recorded = RecordedBackups::new(FakeBackups::default(), store.clone());
        recorded.run(BackupTrigger::Game).expect("copied");
        assert_eq!(written(&store), [(7, 70), (8, 1)]);
        assert_eq!(
            recorded
                .page(0, HistoryPageSize::new(20).expect("a page size"))
                .total,
            2
        );
    }

    #[tag(unit)]
    #[test]
    fn a_history_that_cannot_be_written_does_not_fail_the_copy() {
        let recorded = RecordedBackups::new(
            FakeBackups::default(),
            FakeHistoryStore::default().unwritable(),
        );
        let (result, logs) = captured(|| recorded.run(BackupTrigger::Daily));
        assert_eq!(result, Ok(run(1, BackupTrigger::Daily)));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Cannot write the history of the backups: disk full".to_owned()
            )]
        );
        assert_eq!(
            recorded
                .page(0, HistoryPageSize::new(20).expect("a page size"))
                .total,
            1
        );
    }

    #[tag(unit)]
    #[test]
    fn a_refused_copy_is_refused_and_not_recorded() {
        let store = FakeHistoryStore::default();
        let recorded = RecordedBackups::new(FakeBackups::refusing(), store.clone());
        assert_eq!(
            recorded.run(BackupTrigger::Manual),
            Err(BackupError::NoBackupFolder)
        );
        assert_eq!(
            recorded
                .page(0, HistoryPageSize::new(20).expect("a page size"))
                .total,
            0
        );
        assert_eq!(store.backups(), None);
        assert!(!recorded.is_running());
    }

    #[tag(unit)]
    #[test]
    fn a_copy_is_running_until_it_is_recorded_then_it_is_the_last_one() {
        let store = FakeHistoryStore::default();
        let backups = FakeBackups::default();
        let recorded: Arc<Recorded> =
            Arc::new(RecordedBackups::new(backups.clone(), store.clone()));
        assert!(!recorded.is_running());
        assert_eq!(recorded.last(), None);
        // seen during the copy, then while its record is written
        let seen: Arc<Mutex<Vec<bool>>> = Arc::default();
        let (during, running) = (recorded.clone(), seen.clone());
        backups.state().during_run = Some(Box::new(move || {
            running.lock().expect("seen").push(during.is_running());
        }));
        let (saving, running) = (recorded.clone(), seen.clone());
        store.before_next_backup_save(move || {
            running.lock().expect("seen").push(saving.is_running());
        });
        recorded.run(BackupTrigger::Manual).expect("copied");
        assert_eq!(*seen.lock().expect("seen"), [true, true]);
        assert!(!recorded.is_running());
        assert_eq!(
            recorded.last(),
            Some(BackupRecord {
                id: 1,
                run: run(1, BackupTrigger::Manual),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_work_runs_while_no_copy_runs_and_a_copy_asked_meanwhile_waits_for_it() {
        let backups = FakeBackups::default();
        let recorded: Arc<Recorded> = Arc::new(RecordedBackups::new(
            backups.clone(),
            FakeHistoryStore::default(),
        ));
        let other = recorded.clone();
        let (copied_during_the_work, copy) = recorded
            .unless_running(ExclusiveWork::DataImport, || {
                let copy = thread::spawn(move || {
                    other.run(BackupTrigger::Manual).expect("copied");
                });
                thread::sleep(Duration::from_millis(200));
                (backups.state().runs, copy)
            })
            .expect("no copy running");
        copy.join().expect("copy");
        assert_eq!((copied_during_the_work, backups.state().runs), (0, 1));
    }

    /// The work of the tests of `unless_running`: one function, so that one instantiation of
    /// the generic `unless_running` goes through all its paths (its coverage keeps the best one).
    fn seven() -> u8 {
        7
    }

    #[tag(unit)]
    #[test]
    fn the_history_read_again_replaces_the_one_in_memory() {
        let store = FakeHistoryStore::default();
        let recorded = RecordedBackups::new(FakeBackups::default(), store.clone());
        recorded.run(BackupTrigger::Manual).expect("copied");
        let _ = store.with_backups(BackupHistoryData {
            runs: vec![BackupRecord {
                id: 41,
                run: run(5, BackupTrigger::Daily),
            }],
        });
        let _ = recorded.unless_running(ExclusiveWork::DataImport, || recorded.reload_history());
        assert_eq!(recorded.last().map(|record| record.id), Some(41));
    }

    #[tag(unit)]
    #[test]
    fn a_work_asked_during_a_copy_is_not_done() {
        let backups = FakeBackups::default();
        let recorded: Arc<Recorded> = Arc::new(RecordedBackups::new(
            backups.clone(),
            FakeHistoryStore::default(),
        ));
        let done: Arc<Mutex<Vec<Answer>>> = Arc::default();
        let (during, answers) = (recorded.clone(), done.clone());
        backups.state().during_run = Some(Box::new(move || {
            let answer = during.unless_running(ExclusiveWork::DataImport, seven);
            answers.lock().expect("done").push(answer);
        }));
        recorded.run(BackupTrigger::Manual).expect("copied");
        // no work runs: the copy does
        assert_eq!(*done.lock().expect("done"), [Err(None)]);
        assert_eq!(
            recorded.unless_running(ExclusiveWork::DataImport, seven),
            Ok(7)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_work_asked_during_another_work_is_not_done_and_names_it() {
        let recorded = RecordedBackups::new(FakeBackups::default(), FakeHistoryStore::default());
        let answer = recorded.unless_running(ExclusiveWork::CollectionRestore, || {
            recorded.unless_running(ExclusiveWork::DataImport, seven)
        });
        assert_eq!(answer, Ok(Err(Some(ExclusiveWork::CollectionRestore))));
    }

    /// The answer to a work asked during the next copy of `backups`, once a work, ended or
    /// panicked, left `recorded`.
    fn asked_during_a_copy(recorded: &Arc<Recorded>, backups: &FakeBackups) -> Answer {
        let (answer, answer_rx) = std::sync::mpsc::channel();
        let during = recorded.clone();
        backups.state().during_run = Some(Box::new(move || {
            let refused = during.unless_running(ExclusiveWork::BackupDeletion, seven);
            answer.send(refused).expect("test waiting");
        }));
        recorded.run(BackupTrigger::Manual).expect("copied");
        received(&answer_rx, "the answer asked during the copy of the backup")
    }

    #[tag(unit)]
    #[test]
    fn a_work_ended_no_longer_holds_the_copies() {
        let backups = FakeBackups::default();
        let recorded: Arc<Recorded> = Arc::new(RecordedBackups::new(
            backups.clone(),
            FakeHistoryStore::default(),
        ));
        assert_eq!(
            recorded.unless_running(ExclusiveWork::CollectionRestore, seven),
            Ok(7)
        );
        assert_eq!(asked_during_a_copy(&recorded, &backups), Err(None));
    }

    #[tag(unit)]
    #[test]
    fn a_work_that_panicked_no_longer_holds_the_copies() {
        let backups = FakeBackups::default();
        let recorded: Arc<Recorded> = Arc::new(RecordedBackups::new(
            backups.clone(),
            FakeHistoryStore::default(),
        ));
        let panicking = recorded.clone();
        let work = thread::spawn(move || {
            panicking.unless_running(ExclusiveWork::DataImport, || panic!("the work panics"))
        });
        assert!(work.join().is_err());
        assert_eq!(asked_during_a_copy(&recorded, &backups), Err(None));
        assert_eq!(
            recorded.unless_running(ExclusiveWork::DataImport, seven),
            Ok(7)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_work_still_runs_after_a_copy_that_panicked() {
        let backups = FakeBackups::default();
        let recorded: Arc<Recorded> = Arc::new(RecordedBackups::new(
            backups.clone(),
            FakeHistoryStore::default(),
        ));
        backups.state().during_run = Some(Box::new(|| panic!("the copy panics")));
        let panicking = recorded.clone();
        let copy = thread::spawn(move || panicking.run(BackupTrigger::Manual));
        assert!(copy.join().is_err());
        assert_eq!(
            recorded.unless_running(ExclusiveWork::DataImport, seven),
            Ok(7)
        );
        assert_eq!(recorded.idle(), Ok(()));
    }

    #[tag(unit)]
    #[test]
    fn idle_names_the_copy_or_the_work_that_runs() {
        let backups = FakeBackups::default();
        let recorded: Arc<Recorded> = Arc::new(RecordedBackups::new(
            backups.clone(),
            FakeHistoryStore::default(),
        ));
        assert_eq!(recorded.idle(), Ok(()));
        let during_work = recorded.unless_running(ExclusiveWork::DataImport, || recorded.idle());
        assert_eq!(during_work, Ok(Err(Some(ExclusiveWork::DataImport))));
        let (answer, answer_rx) = std::sync::mpsc::channel();
        let during = recorded.clone();
        backups.state().during_run = Some(Box::new(move || {
            answer.send(during.idle()).expect("test waiting");
        }));
        recorded.run(BackupTrigger::Manual).expect("copied");
        assert_eq!(
            received(&answer_rx, "the answer asked during the copy of the backup"),
            Err(None)
        );
        assert_eq!(recorded.idle(), Ok(()));
    }

    #[tag(unit)]
    #[test]
    fn the_copies_are_recorded_in_their_order() {
        let store = FakeHistoryStore::default();
        let backups = FakeBackups::default();
        let recorded: Arc<Recorded> =
            Arc::new(RecordedBackups::new(backups.clone(), store.clone()));
        // during the first copy, a second one is asked from another thread; it must wait for
        // the first one to be recorded
        let second: Arc<Mutex<Option<JoinHandle<()>>>> = Arc::default();
        let (other, handle) = (recorded.clone(), second.clone());
        backups.state().during_run = Some(Box::new(move || {
            let thread = thread::spawn(move || {
                other.run(BackupTrigger::Manual).expect("copied");
            });
            *handle.lock().expect("handle") = Some(thread);
            thread::sleep(Duration::from_millis(200));
        }));
        recorded.run(BackupTrigger::Daily).expect("copied");
        let thread = second.lock().expect("handle").take().expect("started");
        thread.join().expect("second copy");
        assert_eq!(written(&store), [(1, 1), (2, 2)]);
    }
}
