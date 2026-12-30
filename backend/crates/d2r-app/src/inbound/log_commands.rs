//! The commands of the logs: `GET /api/logs` and `POST /api/logs/open-folder`.

use crate::logs::logs_dto::RecentLogs;
use crate::logs::recent_logs::LogQuery;

/// The commands of the logs, as the routes send them.
pub trait LogCommands {
    /// The last entries of the log files of the process asked by `query`, and every category of the logs
    /// (`recent_logs` of `d2r_app::logs::recent_logs`).
    fn recent_logs(&self, query: &LogQuery) -> RecentLogs;

    /// Opens the folder of the logs of the data folder in the file explorer, created first if
    /// it is missing.
    fn open_logs_folder(&self);
}
