//! The logs of the backend as the interface reads them: the format of a line, written and read
//! back ([`log_line`]), the last entries of the log files ([`recent_logs`], over the
//! [`log_files::LogFiles`] port) and the folder of the logs (opened in the file explorer through
//! the [`crate::folder_opener::FolderOpener`] port). The API DTOs of the entries are in
//! [`logs_dto`].

use std::path::{Path, PathBuf};

pub mod log_files;
pub mod log_line;
pub mod logs_dto;
pub mod recent_logs;

/// The folder of the logs in the data folder `data_dir`: `logs`.
pub fn logs_folder(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use d2r_test_tag::tag;

    use super::logs_folder;

    #[tag(unit)]
    #[test]
    fn the_logs_are_in_the_logs_folder_of_the_data_folder() {
        assert_eq!(
            logs_folder(Path::new(r"C:\data")),
            Path::new(r"C:\data\logs")
        );
    }
}
