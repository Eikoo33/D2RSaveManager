//! History of the copies of the saves, kept in a file of the data folder.

use serde::{Deserialize, Serialize};

use crate::backup::BackupRun;
use crate::history::guarded::Guarded;
use crate::history::history_store::{HistoryPageSize, HistoryStore, RunPage, page_of};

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

/// The history of the copies given to [`BackupHistory::record`], kept through `store`.
pub struct BackupHistory<H> {
    store: H,
    data: Guarded<BackupHistoryData>,
}

impl<H: HistoryStore<BackupHistoryData>> BackupHistory<H> {
    /// The history read from `store`; an unreadable history is logged and starts empty.
    pub fn new(store: H) -> Self {
        let data = Guarded::loaded(store.load(), "backups");
        BackupHistory { store, data }
    }

    /// Records the copy `run` and writes the history; a failed write is logged and the copy
    /// stays in memory.
    pub fn record(&self, run: &BackupRun) {
        let mut data = self.data.lock();
        let id = data.runs.last().map_or(1, |last| last.id + 1);
        data.runs.push(BackupRecord {
            id,
            run: run.clone(),
        });
        // the 500 most recent: ids above `id - HISTORY`, without going below 0
        data.runs.retain(|record| record.id + HISTORY > id);
        if let Err(error) = self.store.save(&data) {
            tracing::warn!("Cannot write the history of the backups: {error}");
        }
    }

    /// Reads the history from the store again, replacing the one in memory (after an import
    /// of the data); an unreadable history is logged and starts empty.
    pub fn reload(&self) {
        self.data.reload(self.store.load(), "backups");
    }

    /// The page `page` of `size` copies, the most recent first (`GET /api/backup/runs`).
    pub fn page(&self, page: u32, size: HistoryPageSize) -> RunPage<BackupRecord> {
        page_of(&self.data.lock().runs, page, size)
    }

    /// The last copy recorded, none before the first one (`lastRun` of `GET /api/backup`).
    pub fn last(&self) -> Option<BackupRecord> {
        self.data.lock().runs.last().cloned()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{BackupHistory, BackupHistoryData, BackupRecord};
    use crate::backup::{BackupRun, BackupTrigger};
    use crate::history::history_store::HistoryPageSize;
    use crate::testing::history_store::FakeHistoryStore;
    use crate::testing::log_capture::{captured, captured_with_targets};
    use crate::time::timestamp::Timestamp;

    /// A copy started at `started_at` that copied nothing.
    fn run(started_at: i64) -> BackupRun {
        BackupRun {
            started_at: Timestamp::from_millis(started_at),
            duration: Duration::from_millis(250),
            trigger: BackupTrigger::Daily,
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

    /// The history read from `store`.
    fn history_of(store: FakeHistoryStore) -> BackupHistory<FakeHistoryStore> {
        BackupHistory::new(store)
    }

    fn record(id: u64) -> BackupRecord {
        BackupRecord {
            id,
            run: run(id as i64),
        }
    }

    #[tag(unit)]
    #[test]
    fn each_copy_is_numbered_and_written_to_the_store() {
        let store = FakeHistoryStore::default();
        let history = history_of(store.clone());
        assert_eq!(history.last(), None);
        history.record(&run(10));
        history.record(&run(20));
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
            history
                .page(0, HistoryPageSize::new(20).expect("a page size"))
                .items,
            [expected[1].clone(), expected[0].clone()]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_numbers_follow_those_of_the_history_read() {
        let older = BackupHistoryData {
            runs: vec![record(6), record(7)],
        };
        let history = history_of(FakeHistoryStore::default().with_backups(older));
        assert_eq!(history.last(), Some(record(7)));
        history.record(&run(99));
        assert_eq!(history.last().map(|r| r.id), Some(8));
        assert_eq!(
            history
                .page(0, HistoryPageSize::new(20).expect("a page size"))
                .total,
            3
        );
    }

    #[tag(unit)]
    #[test]
    fn the_history_read_again_replaces_the_one_in_memory() {
        let store = FakeHistoryStore::default().with_backups(BackupHistoryData {
            runs: vec![record(6), record(7)],
        });
        let history = history_of(store.clone());
        let _ = store.with_backups(BackupHistoryData {
            runs: vec![record(2)],
        });
        history.reload();
        assert_eq!(history.last(), Some(record(2)));
        history.record(&run(99));
        assert_eq!(history.last().map(|r| r.id), Some(3));
    }

    #[tag(unit)]
    #[test]
    fn only_the_last_500_copies_are_kept() {
        let store = FakeHistoryStore::default().with_backups(BackupHistoryData {
            runs: (1..=500).map(record).collect(),
        });
        let history = history_of(store.clone());
        history.record(&run(501));
        let runs = store.backups().expect("written").runs;
        assert_eq!((runs.len(), runs[0].id, runs[499].id), (500, 2, 501));
    }

    #[tag(unit)]
    #[test]
    fn a_copy_is_removed_500_numbers_after_its_own() {
        let store = FakeHistoryStore::default().with_backups(BackupHistoryData {
            runs: (1000..1500).map(record).collect(),
        });
        let history = history_of(store.clone());
        history.record(&run(1500));
        let runs = store.backups().expect("written").runs;
        assert_eq!((runs.len(), runs[0].id, runs[499].id), (500, 1001, 1500));
    }

    #[tag(unit)]
    #[test]
    fn the_first_500_copies_are_all_kept() {
        let store = FakeHistoryStore::default().with_backups(BackupHistoryData {
            runs: (1..=499).map(record).collect(),
        });
        let history = history_of(store.clone());
        history.record(&run(500));
        assert_eq!(store.backups().expect("written").runs.len(), 500);
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_history_is_logged_and_starts_empty() {
        let (history, logs) =
            captured(|| history_of(FakeHistoryStore::default().unreadable("invalid JSON")));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "The history of the backups cannot be read, it starts empty: invalid JSON"
                    .to_owned()
            )]
        );
        assert_eq!(history.last(), None);
    }

    #[tag(unit)]
    #[test]
    fn a_history_that_cannot_be_written_is_logged_and_kept_in_memory() {
        let history = history_of(FakeHistoryStore::default().unwritable());
        let ((), logs) = captured(|| history.record(&run(10)));
        assert_eq!(
            logs,
            [(
                Level::WARN,
                "Cannot write the history of the backups: disk full".to_owned()
            )]
        );
        assert_eq!(history.last().map(|r| r.id), Some(1));
    }

    #[tag(unit)]
    #[test]
    fn a_history_that_cannot_be_written_is_logged_under_the_target_of_its_module() {
        let history = history_of(FakeHistoryStore::default().unwritable());
        let ((), logs) = captured_with_targets(|| history.record(&run(10)));
        let targets: Vec<_> = logs.iter().map(|(_, target, _)| *target).collect();
        assert_eq!(targets, ["d2r_app::backup::backup_history"]);
    }

    #[tag(unit)]
    #[test]
    fn each_copy_is_written_as_soon_as_it_is_recorded() {
        let store = FakeHistoryStore::default();
        let history = history_of(store.clone());
        let written = |store: &FakeHistoryStore| -> Vec<_> {
            store
                .backups()
                .expect("written")
                .runs
                .iter()
                .map(|r| (r.id, r.run.started_at.as_millis()))
                .collect()
        };
        history.record(&run(10));
        assert_eq!(written(&store), [(1, 10)]);
        history.record(&run(20));
        assert_eq!(written(&store), [(1, 10), (2, 20)]);
    }

    #[tag(unit)]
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
