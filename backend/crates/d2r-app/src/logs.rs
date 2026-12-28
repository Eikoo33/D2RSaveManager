//! The logs of the backend and of the overlay as the interface reads them: the format of a line,
//! written and read back ([`log_line`]), the last entries of the log files ([`recent_logs`], over
//! the [`log_files::LogFiles`] port), the names of the files and the folder of the logs (opened in the file explorer through
//! the [`crate::folder_opener::FolderOpener`] port). The API DTOs of the entries are in
//! [`logs_dto`].

use std::path::{Path, PathBuf};

pub mod log_files;
pub mod log_line;
pub mod logs_dto;
pub mod recent_logs;

/// Name of the log files of the overlay, `d2r-overlay.log` (then `.1.log`… once rolled): the
/// overlay, another process, writes them beside those of the backend.
pub const OVERLAY_LOG: &str = "d2r-overlay";

/// Name of the file `number` of the logs named `name`: `<name>.log` for the current one (0),
/// `<name>.<number>.log` for a rolled one.
pub fn log_file_name(name: &str, number: usize) -> String {
    match number {
        0 => format!("{name}.log"),
        _ => format!("{name}.{number}.log"),
    }
}

/// The folder of the logs in the data folder `data_dir`: `logs`.
pub fn logs_folder(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use d2r_test_tag::tag;

    use super::{log_file_name, logs_folder};

    #[tag(unit)]
    #[test]
    fn the_logs_are_in_the_logs_folder_of_the_data_folder() {
        assert_eq!(
            logs_folder(Path::new(r"C:\data")),
            Path::new(r"C:\data\logs")
        );
    }

    #[tag(unit)]
    #[test]
    fn the_rolled_files_of_a_log_are_numbered() {
        assert_eq!(log_file_name("app", 0), "app.log");
        assert_eq!(log_file_name("app", 1), "app.1.log");
        assert_eq!(log_file_name("app", 12), "app.12.log");
    }
}
