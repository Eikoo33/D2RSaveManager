//! The logs of the fake application: the queries received, the folder openings counted, and
//! its answer set by the tests.

use std::sync::Mutex;

use d2r_app::inbound::LogCommands;
use d2r_app::logs::logs_dto::RecentLogs;
use d2r_app::logs::recent_logs::LogQuery;

use super::FakeApp;

/// The answer of the logs, and the commands received.
pub(crate) struct FakeLogs {
    /// The last entries answered.
    pub recent: RecentLogs,
    /// Queries received, in their order.
    pub asked: Mutex<Vec<LogQuery>>,
    /// Number of openings of the folder of the logs.
    pub opened: Mutex<usize>,
}

impl Default for FakeLogs {
    /// No entry, the categories `app` and `scan`.
    fn default() -> Self {
        FakeLogs {
            recent: RecentLogs {
                entries: Vec::new(),
                categories: vec!["app", "scan"],
            },
            asked: Mutex::default(),
            opened: Mutex::default(),
        }
    }
}

impl LogCommands for FakeApp {
    fn recent_logs(&self, query: &LogQuery) -> RecentLogs {
        self.logs.asked.lock().unwrap().push(query.clone());
        self.logs.recent.clone()
    }

    fn open_logs_folder(&self) {
        *self.logs.opened.lock().unwrap() += 1;
    }
}
