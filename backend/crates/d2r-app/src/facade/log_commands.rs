//! The log commands of the facade: the recent lines of the logs of the backend or of the
//! overlay, and their folder opened.

use crate::folder_opener::FolderOpener;
use crate::inbound::LogCommands;
use crate::logs::logs_dto::RecentLogs;
use crate::logs::recent_logs::{LogQuery, LogSource, recent_logs};

use super::{AppFacade, Ports};

impl<P: Ports> LogCommands for AppFacade<P> {
    fn recent_logs(&self, query: &LogQuery) -> RecentLogs {
        let files = match query.source {
            LogSource::Application => &self.log_files,
            LogSource::Overlay => &self.overlay_log_files,
        };
        recent_logs(files, query)
    }

    fn open_logs_folder(&self) {
        self.folders.open(&self.logs_folder);
    }
}
