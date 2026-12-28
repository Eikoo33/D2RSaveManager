//! The log file of the backend, rolled by size: `<name>.log`, then `<name>.1.log` (the most
//! recent) up to `<name>.<kept>.log` (the naming of the former Windows service, WinSW
//! `roll-by-size`).

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// A log file that rolls once it would exceed its size.
#[derive(Debug)]
pub struct RollingFile {
    folder: PathBuf,
    name: String,
    max_bytes: u64,
    kept: usize,
    file: File,
    size: u64,
}

impl RollingFile {
    /// The file `<name>.log` of `folder` (created if missing), appended to; once a write
    /// would take it beyond `max_bytes`, it is renamed `<name>.1.log`, the older ones shifted
    /// up to `<name>.<kept>.log`, and a new file is started.
    pub fn open(folder: &Path, name: &str, max_bytes: u64, kept: usize) -> io::Result<Self> {
        fs::create_dir_all(folder)?;
        let path = folder.join(format!("{name}.log"));
        let (file, size) = append_to(&path)?;
        Ok(RollingFile {
            folder: folder.to_path_buf(),
            name: name.to_owned(),
            max_bytes,
            kept,
            file,
            size,
        })
    }

    /// The file `number` of the log (see [`numbered`]).
    fn path(&self, number: usize) -> PathBuf {
        numbered(&self.folder, &self.name, number)
    }

    /// Shifts the rolled files by one (the oldest one replaced), the file becoming the most
    /// recent of them, and starts a new file.
    fn roll(&mut self) -> io::Result<()> {
        for number in (1..self.kept).rev() {
            // a rolled file still missing: nothing to shift
            let _ = fs::rename(self.path(number), self.path(number + 1));
        }
        fs::rename(self.path(0), self.path(1))?;
        (self.file, self.size) = append_to(&self.path(0))?;
        Ok(())
    }
}

/// The file `<name>.log` of `folder` (`number` 0) or its rolled file `<name>.<number>.log`.
pub(crate) fn numbered(folder: &Path, name: &str, number: usize) -> PathBuf {
    match number {
        0 => folder.join(format!("{name}.log")),
        _ => folder.join(format!("{name}.{number}.log")),
    }
}

/// The file at `path` opened for appending, created if missing, and its size.
fn append_to(path: &Path) -> io::Result<(File, u64)> {
    let file = File::options().create(true).append(true).open(path)?;
    let size = file.metadata()?.len();
    Ok((file, size))
}

impl Write for RollingFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.size > 0 && self.size + buf.len() as u64 > self.max_bytes {
            self.roll()?;
        }
        let written = self.file.write(buf)?;
        self.size += written as u64;
        Ok(written)
    }

    /// Nothing to flush: each write goes straight to the file, without a buffer (`File`
    /// keeps none).
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use super::RollingFile;
    use d2r_test_tag::tag;
    use tempfile::TempDir;

    #[tag(unit)]
    #[test]
    fn the_lines_are_appended_to_the_file_of_the_folder_created_if_missing() {
        let dir = TempDir::new().expect("temporary folder");
        let folder = dir.path().join("logs");
        let mut file = RollingFile::open(&folder, "app", 13, 2).unwrap();
        file.write_all(b"first\n").unwrap();
        drop(file);
        let mut file = RollingFile::open(&folder, "app", 13, 2).unwrap();
        // up to the size exactly: the file does not roll
        file.write_all(b"second\n").unwrap();

        assert_eq!(
            fs::read_to_string(folder.join("app.log")).unwrap(),
            "first\nsecond\n"
        );
        assert!(!folder.join("app.1.log").exists());
    }

    #[tag(unit)]
    #[test]
    fn a_line_is_in_the_file_as_soon_as_written_without_a_flush() {
        let dir = TempDir::new().expect("temporary folder");
        let mut file = RollingFile::open(dir.path(), "app", 100, 1).unwrap();
        file.write_all(b"line\n").unwrap();

        let read = || fs::read_to_string(dir.path().join("app.log")).unwrap();
        assert_eq!(read(), "line\n");
        file.flush().unwrap();
        assert_eq!(read(), "line\n");
    }

    #[tag(unit)]
    #[test]
    fn a_write_beyond_the_size_rolls_the_file_and_keeps_the_most_recent_ones() {
        let dir = TempDir::new().expect("temporary folder");
        let mut file = RollingFile::open(dir.path(), "app", 10, 2).unwrap();
        for line in ["a", "b", "c", "d"] {
            file.write_all(line.repeat(6).as_bytes()).unwrap();
        }
        let read = |name: &str| fs::read_to_string(dir.path().join(name)).ok();

        assert_eq!(read("app.log").as_deref(), Some("dddddd"));
        assert_eq!(read("app.1.log").as_deref(), Some("cccccc"));
        assert_eq!(read("app.2.log").as_deref(), Some("bbbbbb"));
        assert_eq!(read("app.3.log"), None);
    }

    #[tag(unit)]
    #[test]
    fn a_line_longer_than_the_size_is_written_whole_in_a_new_file() {
        let dir = TempDir::new().expect("temporary folder");
        let mut file = RollingFile::open(dir.path(), "app", 4, 1).unwrap();
        file.write_all(b"long line\n").unwrap();
        // an empty file does not roll
        assert!(!dir.path().join("app.1.log").exists());
        file.write_all(b"next\n").unwrap();

        assert_eq!(
            fs::read_to_string(dir.path().join("app.1.log")).unwrap(),
            "long line\n"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("app.log")).unwrap(),
            "next\n"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_that_cannot_be_created_refuses_the_file() {
        let dir = TempDir::new().expect("temporary folder");
        let taken = dir.path().join("logs");
        fs::write(&taken, "a file").unwrap();

        assert!(RollingFile::open(&taken, "app", 10, 1).is_err());
    }
}
