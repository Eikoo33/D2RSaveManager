//! The save files on the file system (`SaveStore` port).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::save_store::{FileMetadata, SaveStore, SaveStoreError};

use crate::system_clock::epoch_millis;

/// Save files read with `std::fs`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FsSaveStore;

impl SaveStore for FsSaveStore {
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError> {
        fs::read_dir(folder)
            .and_then(|entries| entries.map(|entry| entry.map(|e| e.path())).collect())
            .map_err(|error| SaveStoreError::Unlistable {
                folder: folder.to_path_buf(),
                reason: error.to_string(),
            })
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
    }

    fn is_directory(&self, path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|metadata| metadata.is_dir())
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
        fs::metadata(path)
            .and_then(|metadata| {
                metadata.modified().map(|modified| FileMetadata {
                    modified: epoch_millis(modified),
                    size: metadata.len(),
                })
            })
            .map_err(|error| unreadable(path, &error))
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
        fs::read(path).map_err(|error| unreadable(path, &error))
    }
}

/// `file` could not be read, for `error`.
fn unreadable(file: &Path, error: &io::Error) -> SaveStoreError {
    SaveStoreError::Unreadable {
        file: file.to_path_buf(),
        reason: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::io;
    use std::path::Path;
    use std::time::{Duration, UNIX_EPOCH};

    use d2r_app::save_store::{FileMetadata, SaveStore, SaveStoreError};

    use super::FsSaveStore;
    use crate::temp_dir::TempDir;

    /// Writes `content` to `file`, dated `modified` milliseconds after 1970 (before if
    /// negative).
    fn write(file: &Path, content: &[u8], modified: i64) {
        fs::write(file, content).expect("written");
        let offset = Duration::from_millis(modified.unsigned_abs());
        let time = if modified < 0 {
            UNIX_EPOCH - offset
        } else {
            UNIX_EPOCH + offset
        };
        File::options()
            .write(true)
            .open(file)
            .and_then(|file| file.set_modified(time))
            .expect("dated");
    }

    /// Reason of the system for the error of `action`.
    fn reason<T>(action: io::Result<T>) -> String {
        action.err().expect("an error").to_string()
    }

    #[test]
    fn a_folder_lists_its_files_and_folders() {
        let dir = TempDir::new();
        write(&dir.path().join("Azula.d2s"), b"", 0);
        fs::create_dir(dir.path().join("Mules")).expect("folder");
        let mut listed = FsSaveStore.list(dir.path()).expect("listed");
        listed.sort();
        assert_eq!(
            listed,
            [dir.path().join("Azula.d2s"), dir.path().join("Mules")]
        );
    }

    #[test]
    fn an_absent_folder_or_a_file_is_unlistable() {
        let dir = TempDir::new();
        let file = dir.path().join("Azula.d2s");
        write(&file, b"", 0);
        let absent = dir.path().join("Absent");
        for folder in [absent, file] {
            assert_eq!(
                FsSaveStore.list(&folder),
                Err(SaveStoreError::Unlistable {
                    reason: reason(fs::read_dir(&folder)),
                    folder,
                })
            );
        }
    }

    #[test]
    fn the_kind_of_an_entry_is_that_of_the_file_system_and_an_absent_one_has_none() {
        let dir = TempDir::new();
        let file = dir.path().join("Azula.d2s");
        write(&file, b"", 0);
        let absent = dir.path().join("Absent.d2s");
        let kinds = [dir.path(), &file, &absent].map(|path| {
            (
                FsSaveStore.is_regular_file(path),
                FsSaveStore.is_directory(path),
            )
        });
        assert_eq!(kinds, [(false, true), (true, false), (false, false)]);
    }

    #[test]
    fn a_file_has_its_date_in_milliseconds_and_its_size() {
        let dir = TempDir::new();
        let file = dir.path().join("Azula.d2s");
        for (content, modified) in [(&b"save"[..], 1_767_225_600_123), (b"", -1500)] {
            write(&file, content, modified);
            assert_eq!(
                FsSaveStore.metadata(&file),
                Ok(FileMetadata {
                    modified,
                    size: content.len() as u64
                })
            );
        }
    }

    #[test]
    fn an_absent_file_has_no_metadata_and_cannot_be_read() {
        let dir = TempDir::new();
        let file = dir.path().join("Absent.d2s");
        let unreadable = SaveStoreError::Unreadable {
            file: file.clone(),
            reason: reason(fs::read(&file)),
        };
        assert_eq!(
            (FsSaveStore.metadata(&file), FsSaveStore.read(&file)),
            (Err(unreadable.clone()), Err(unreadable))
        );
    }

    #[test]
    fn a_file_is_read_whole() {
        let dir = TempDir::new();
        let file = dir.path().join("Azula.d2s");
        write(&file, b"\x55\xAA\x55\xAA", 0);
        assert_eq!(FsSaveStore.read(&file), Ok(vec![0x55, 0xAA, 0x55, 0xAA]));
    }
}
