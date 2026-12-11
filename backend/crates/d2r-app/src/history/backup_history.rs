//! History of the copies of the saves, kept in a file of the data folder.

use std::sync::mpsc::Receiver;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use crate::backup::BackupRun;
use crate::history::history_store::{HistoryStore, RunPage, page_of};

/// Number of the most recent copies kept.
const HISTORY: u64 = 500;

/// A copy, as kept in the history.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRecord {
    /// Number of the copy, from 1, never reused.
    pub id: u64,
    /// What the copy did.
    pub run: BackupRun,
}

/// The content of the file of the history of the copies.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupHistoryData {
    /// The copies, from the oldest.
    pub runs: Vec<BackupRecord>,
}

/// The history of the copies, kept through `store`, of the copies received from `runs`.
pub struct BackupHistory<H> {
    store: H,
    state: Mutex<State>,
}

/// The history and the copies not yet recorded.
struct State {
    data: BackupHistoryData,
    runs: Receiver<BackupRun>,
}

impl<H: HistoryStore> BackupHistory<H> {
    /// The history read from `store`, of the copies received from `runs` (those of the
    /// backup service); an unreadable history is logged and starts empty.
    pub fn new(store: H, runs: Receiver<BackupRun>) -> Self {
        let data = store.load_backups().unwrap_or_else(|reason| {
            tracing::warn!("The history of the copies cannot be read, it starts empty: {reason}");
            None
        });
        BackupHistory {
            store,
            state: Mutex::new(State {
                data: data.unwrap_or_default(),
                runs,
            }),
        }
    }

    /// Records the copies received and not yet recorded, in the order of the copies, writing
    /// the history after each one; a failed write is logged. Each reading of the history
    /// records them first.
    pub fn record_received(&self) {
        drop(self.state());
    }

    /// Records the copies received and not yet recorded, then the copy `run`, writing the
    /// history after each one; a failed write is logged and the copy stays in memory.
    pub fn record(&self, run: &BackupRun) {
        let mut state = self.state();
        self.record_in(&mut state.data, run.clone());
    }

    /// Records the copy `run` in `data` and writes the history; a failed write is logged.
    fn record_in(&self, data: &mut BackupHistoryData, run: BackupRun) {
        let id = data.runs.last().map_or(1, |last| last.id + 1);
        data.runs.push(BackupRecord { id, run });
        // the 500 most recent: ids above `id - HISTORY`, without going below 0
        data.runs.retain(|record| record.id + HISTORY > id);
        if let Err(error) = self.store.save_backups(data) {
            tracing::warn!("Cannot write the history of the copies: {error}");
        }
    }

    /// The page `page` of `size` copies, the most recent first (`GET /api/backup/runs`).
    pub fn page(&self, page: i32, size: i32) -> RunPage<BackupRecord> {
        page_of(&self.state().data.runs, page, size)
    }

    /// The last copy recorded, none before the first one (`lastRun` of `GET /api/backup`).
    pub fn last(&self) -> Option<BackupRecord> {
        self.state().data.runs.last().cloned()
    }

    /// The state, locked, once the copies received are recorded; a thread that panicked
    /// while holding it left it whole, as a record is only added once complete.
    fn state(&self) -> MutexGuard<'_, State> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let State { data, runs } = &mut *state;
        for run in runs.try_iter() {
            self.record_in(data, run);
        }
        state
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Deref;
    use std::sync::mpsc::{self, Sender};
    use std::time::Duration;

    use tracing::Level;

    use super::{BackupHistory, BackupHistoryData, BackupRecord};
    use crate::backup::{BackupRun, BackupTrigger};
    use crate::testing::history_store::FakeHistoryStore;
    use crate::testing::log_capture::captured;
    use crate::time::timestamp::Timestamp;

    /// A copy started at `started_at` that copied nothing.
    fn run(started_at: i64) -> BackupRun {
        BackupRun {
            started_at: Timestamp::from_millis(started_at),
            duration: Duration::from_millis(250),
            trigger: BackupTrigger::Daily,
            source_dir: "C:\\D2R\\saves".to_owned(),
            target_dir: "C:\\copies\\20261210".to_owned(),
            created_folder: false,
            copied_files: 0,
            unchanged_files: 3,
            copied_bytes: 0,
            failed_files: 0,
            copied_names: None,
            error: None,
            git: None,
        }
    }

    /// A history and the sending end of its copies.
    struct Recorded {
        history: BackupHistory<FakeHistoryStore>,
        runs: Sender<BackupRun>,
    }

    impl Deref for Recorded {
        type Target = BackupHistory<FakeHistoryStore>;

        fn deref(&self) -> &Self::Target {
            &self.history
        }
    }

    impl Recorded {
        /// Sends the copy `run` to the history.
        fn send(&self, run: BackupRun) {
            self.runs.send(run).expect("history alive");
        }
    }

    /// The history read from `store`, with the sending end of its copies.
    fn history_of(store: FakeHistoryStore) -> Recorded {
        let (runs, received) = mpsc::channel();
        Recorded {
            history: BackupHistory::new(store, received),
            runs,
        }
    }

    fn record(id: u64) -> BackupRecord {
        BackupRecord {
            id,
            run: run(id as i64),
        }
    }

    #[test]
    fn each_copy_is_numbered_and_written_to_the_store() {
        let store = FakeHistoryStore::default();
        let history = history_of(store.clone());
        assert_eq!(history.last(), None);
        history.send(run(10));
        history.send(run(20));
        history.record_received();
        let expected = [
            BackupRecord {
                id: 1,
                run: run(10),
            },
            BackupRecord {
                id: 2,
                run: run(20),
            },
        ];
        assert_eq!(
            store.backups(),
            Some(BackupHistoryData {
                runs: expected.to_vec()
            })
        );
        assert_eq!(history.last(), Some(expected[1].clone()));
        assert_eq!(
            history.page(0, 20).items,
            [expected[1].clone(), expected[0].clone()]
        );
    }

    #[test]
    fn the_numbers_follow_those_of_the_history_read() {
        let older = BackupHistoryData {
            runs: vec![record(6), record(7)],
        };
        let history = history_of(FakeHistoryStore::default().with_backups(older));
        assert_eq!(history.last(), Some(record(7)));
        history.send(run(99));
        assert_eq!(history.last().map(|r| r.id), Some(8));
        assert_eq!(history.page(0, 20).total, 3);
    }

    #[test]
    fn only_the_last_500_copies_are_kept() {
        let store = FakeHistoryStore::default().with_backups(BackupHistoryData {
            runs: (1..=500).map(record).collect(),
        });
        let history = history_of(store.clone());
        history.send(run(501));
        history.record_received();
        let runs = store.backups().expect("written").runs;
        assert_eq!((runs.len(), runs[0].id, runs[499].id), (500, 2, 501));
    }

    #[test]
    fn a_copy_is_removed_500_numbers_after_its_own() {
        let store = FakeHistoryStore::default().with_backups(BackupHistoryData {
            runs: (1000..1500).map(record).collect(),
        });
        let history = history_of(store.clone());
        history.send(run(1500));
        history.record_received();
        let runs = store.backups().expect("written").runs;
        assert_eq!((runs.len(), runs[0].id, runs[499].id), (500, 1001, 1500));
    }

    #[test]
    fn the_first_500_copies_are_all_kept() {
        let store = FakeHistoryStore::default().with_backups(BackupHistoryData {
            runs: (1..=499).map(record).collect(),
        });
        let history = history_of(store.clone());
        history.send(run(500));
        history.record_received();
        assert_eq!(store.backups().expect("written").runs.len(), 500);
    }

    #[test]
    fn an_unreadable_history_is_logged_and_starts_empty() {
        let (history, logs) =
            captured(|| history_of(FakeHistoryStore::default().unreadable("invalid JSON")));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The history of the copies cannot be read, it starts empty: invalid JSON"
                    .to_owned()
            )]
        );
        assert_eq!(history.last(), None);
    }

    #[test]
    fn a_history_that_cannot_be_written_is_logged_and_kept_in_memory() {
        let history = history_of(FakeHistoryStore::default().unwritable());
        history.send(run(10));
        let ((), logs) = captured(|| history.record_received());
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Cannot write the history of the copies: disk full".to_owned()
            )]
        );
        assert_eq!(history.last().map(|r| r.id), Some(1));
    }

    #[test]
    fn the_copies_received_are_recorded_in_their_order_and_written_without_a_reading() {
        let store = FakeHistoryStore::default();
        let history = history_of(store.clone());
        history.record_received();
        assert_eq!(store.backups(), None);
        history.send(run(10));
        history.send(run(20));
        history.record_received();
        let written: Vec<_> = store
            .backups()
            .expect("written")
            .runs
            .iter()
            .map(|r| (r.id, r.run.started_at.as_millis()))
            .collect();
        assert_eq!(written, [(1, 10), (2, 20)]);
    }

    #[test]
    fn a_copy_recorded_by_its_caller_follows_the_copies_received_and_is_written() {
        let store = FakeHistoryStore::default();
        let history = history_of(store.clone());
        history.send(run(10));
        history.record(&run(20));
        let written: Vec<_> = store
            .backups()
            .expect("written")
            .runs
            .iter()
            .map(|r| (r.id, r.run.started_at.as_millis()))
            .collect();
        assert_eq!(written, [(1, 10), (2, 20)]);
        assert_eq!(
            history.last(),
            Some(BackupRecord {
                id: 2,
                run: run(20)
            })
        );
    }

    #[test]
    fn a_record_is_written_in_json_with_its_number_and_its_run() {
        let json = serde_json::to_string(&BackupHistoryData {
            runs: vec![record(1)],
        })
        .expect("written");
        assert!(json.starts_with(r#"{"runs":[{"id":1,"run":{"startedAt":1,"#));
        assert_eq!(
            serde_json::from_str::<BackupHistoryData>(&json).expect("read"),
            BackupHistoryData {
                runs: vec![record(1)]
            }
        );
    }
}
