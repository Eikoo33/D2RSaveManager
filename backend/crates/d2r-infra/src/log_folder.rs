//! The log files of the folder of the logs, read back (`LogFiles` port): the files written by
//! [`RollingFile`](crate::rolling_file::RollingFile), `<name>.log` then `<name>.1.log`…

use std::fs;
use std::io;
use std::path::PathBuf;

use d2r_app::logs::log_files::LogFiles;

use crate::rolling_file::numbered;

/// The log files `<name>.log`, `<name>.1.log`… of a folder.
#[derive(Clone, Debug)]
pub struct LogFolder {
    folder: PathBuf,
    name: String,
}

impl LogFolder {
    /// The log files named `name` of `folder`.
    pub fn new(folder: PathBuf, name: &str) -> Self {
        LogFolder {
            folder,
            name: name.to_owned(),
        }
    }
}

impl LogFiles for LogFolder {
    /// The lines of the file, a byte sequence that is not UTF-8 replaced by `�`.
    fn lines(&self, number: usize) -> Option<Vec<String>> {
        match fs::read(numbered(&self.folder, &self.name, number)) {
            Ok(bytes) => Some(
                String::from_utf8_lossy(&bytes)
                    .lines()
                    .map(str::to_owned)
                    .collect(),
            ),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(_) => Some(Vec::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use d2r_app::logs::log_files::LogFiles;
    use d2r_test_tag::tag;
    use tempfile::TempDir;

    use super::LogFolder;
    use crate::rolling_file::RollingFile;

    #[tag(unit)]
    #[test]
    fn the_lines_of_the_current_file_then_of_the_rolled_ones_are_read() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(dir.path().join("app.log"), "current\r\n    further\n").unwrap();
        fs::write(dir.path().join("app.1.log"), b"rolled \xff\n").unwrap();
        fs::write(dir.path().join("app.2.log"), "").unwrap();
        let files = LogFolder::new(dir.path().to_path_buf(), "app");

        assert_eq!(
            files.lines(0),
            Some(vec!["current".to_owned(), "    further".to_owned()])
        );
        assert_eq!(files.lines(1), Some(vec!["rolled \u{fffd}".to_owned()]));
        assert_eq!(files.lines(2), Some(Vec::new()));
        assert_eq!(files.lines(3), None);
    }

    #[tag(unit)]
    #[test]
    fn the_files_are_read_while_their_process_writes_and_rolls_them() {
        let dir = TempDir::new().expect("temporary folder");
        let files = LogFolder::new(dir.path().to_path_buf(), "app");
        // held open for writing until the end, as the overlay holds its own
        let mut written = RollingFile::open(dir.path(), "app", 7, 1).unwrap();
        written.write_all(b"first\n").unwrap();
        assert_eq!(files.lines(0), Some(vec!["first".to_owned()]));

        // a read in progress does not keep the process from rolling its file
        let reading = fs::File::open(dir.path().join("app.log")).unwrap();
        written.write_all(b"second\n").unwrap();
        drop(reading);

        assert_eq!(files.lines(0), Some(vec!["second".to_owned()]));
        assert_eq!(files.lines(1), Some(vec!["first".to_owned()]));
    }

    #[tag(unit)]
    #[test]
    fn a_missing_folder_has_no_file() {
        let dir = TempDir::new().expect("temporary folder");
        let files = LogFolder::new(dir.path().join("logs"), "app");
        assert_eq!(files.lines(0), None);
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_file_has_no_line() {
        let dir = TempDir::new().expect("temporary folder");
        // a folder in place of the file: it exists, but cannot be read
        fs::create_dir(dir.path().join("app.log")).unwrap();
        let files = LogFolder::new(dir.path().to_path_buf(), "app");
        assert_eq!(files.lines(0), Some(Vec::new()));
    }
}
