//! The save files on the file system (`SaveStore` and `SaveWriter` ports).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::save_store::{FileMetadata, SaveStore, SaveStoreError, SaveWriter};

use crate::system_clock::timestamp_of;

/// Save files read and written with `std::fs`.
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
                    modified: timestamp_of(modified),
                    size: metadata.len(),
                })
            })
            .map_err(|error| unreadable(path, &error))
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
        fs::read(path).map_err(|error| unreadable(path, &error))
    }
}

impl SaveWriter for FsSaveStore {
    /// `fs::rename` replaces an existing file: the target is checked first (on a disk that
    /// ignores case, a name differing only by case is the entry itself, and is refused too).
    fn move_entry(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        if fs::symlink_metadata(to).is_ok() {
            return Err(unwritable(from, &io::ErrorKind::AlreadyExists.into()));
        }
        fs::rename(from, to).map_err(|error| unwritable(from, &error))
    }

    fn create_folder(&self, folder: &Path) -> Result<(), SaveStoreError> {
        fs::create_dir(folder).map_err(|error| unwritable(folder, &error))
    }

    fn delete_folder(&self, folder: &Path) -> Result<(), SaveStoreError> {
        fs::remove_dir(folder).map_err(|error| unwritable(folder, &error))
    }
}

/// `path` could not be moved, created or deleted, for `error`.
fn unwritable(path: &Path, error: &io::Error) -> SaveStoreError {
    SaveStoreError::Unwritable {
        path: path.to_path_buf(),
        reason: error.to_string(),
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

    use d2r_app::save_store::{FileMetadata, SaveStore, SaveStoreError, SaveWriter};
    use d2r_app::time::timestamp::Timestamp;

    use super::FsSaveStore;
    use tempfile::TempDir;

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
        let dir = TempDir::new().expect("temporary folder");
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
        let dir = TempDir::new().expect("temporary folder");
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
        let dir = TempDir::new().expect("temporary folder");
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
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s");
        for (content, modified) in [(&b"save"[..], 1_767_225_600_123), (b"", -1500)] {
            write(&file, content, modified);
            assert_eq!(
                FsSaveStore.metadata(&file),
                Ok(FileMetadata {
                    modified: Timestamp::from_millis(modified),
                    size: content.len() as u64
                })
            );
        }
    }

    #[test]
    fn an_absent_file_has_no_metadata_and_cannot_be_read() {
        let dir = TempDir::new().expect("temporary folder");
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
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("Azula.d2s");
        write(&file, b"\x55\xAA\x55\xAA", 0);
        assert_eq!(FsSaveStore.read(&file), Ok(vec![0x55, 0xAA, 0x55, 0xAA]));
    }

    /// Names of the entries of `folder`, sorted.
    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .expect("listed")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    /// The store could not write `path`, for the reason of the system for `action`.
    fn unwritable<T>(path: &Path, action: io::Result<T>) -> SaveStoreError {
        SaveStoreError::Unwritable {
            path: path.to_path_buf(),
            reason: reason(action),
        }
    }

    #[test]
    fn a_file_or_a_folder_is_moved_with_its_content() {
        let dir = TempDir::new().expect("temporary folder");
        write(&dir.path().join("Azula.d2s"), b"save", 0);
        fs::create_dir_all(dir.path().join("Old/Inner")).expect("folders");
        fs::create_dir(dir.path().join("Mules")).expect("folder");
        FsSaveStore
            .move_entry(
                &dir.path().join("Azula.d2s"),
                &dir.path().join("Mules/Azula.d2s"),
            )
            .expect("file moved");
        FsSaveStore
            .move_entry(&dir.path().join("Old"), &dir.path().join("Runes"))
            .expect("folder moved");
        assert_eq!(names(dir.path()), ["Mules", "Runes"]);
        assert_eq!(
            fs::read(dir.path().join("Mules/Azula.d2s")).expect("read"),
            b"save"
        );
        assert_eq!(names(&dir.path().join("Runes")), ["Inner"]);
    }

    #[test]
    fn a_move_onto_an_existing_entry_is_refused_and_changes_nothing() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Azula.d2s");
        let to = dir.path().join("Mules/Azula.d2s");
        write(&from, b"new", 0);
        fs::create_dir(dir.path().join("Mules")).expect("folder");
        write(&to, b"old", 0);
        let already_there = io::Result::<()>::Err(io::ErrorKind::AlreadyExists.into());
        assert_eq!(
            FsSaveStore.move_entry(&from, &to),
            Err(unwritable(&from, already_there))
        );
        assert_eq!(fs::read(&from).expect("read"), b"new");
        assert_eq!(fs::read(&to).expect("read"), b"old");
    }

    #[test]
    fn a_folder_cannot_be_moved_to_its_own_name_in_another_case() {
        // Windows file names ignore case: `RUNES` is the folder `Runes` itself
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Runes");
        fs::create_dir(&from).expect("folder");
        let already_there = io::Result::<()>::Err(io::ErrorKind::AlreadyExists.into());
        assert_eq!(
            FsSaveStore.move_entry(&from, &dir.path().join("RUNES")),
            Err(unwritable(&from, already_there))
        );
        assert_eq!(names(dir.path()), ["Runes"]);
    }

    #[test]
    fn an_absent_entry_cannot_be_moved() {
        let dir = TempDir::new().expect("temporary folder");
        let from = dir.path().join("Absent.d2s");
        let to = dir.path().join("Azula.d2s");
        assert_eq!(
            FsSaveStore.move_entry(&from, &to),
            Err(unwritable(&from, fs::rename(&from, &to)))
        );
    }

    #[test]
    fn a_folder_is_created_once() {
        let dir = TempDir::new().expect("temporary folder");
        let folder = dir.path().join("Mules");
        FsSaveStore.create_folder(&folder).expect("created");
        assert!(folder.is_dir());
        assert_eq!(
            FsSaveStore.create_folder(&folder),
            Err(unwritable(&folder, fs::create_dir(&folder)))
        );
    }

    #[test]
    fn only_an_existing_empty_folder_is_deleted() {
        let dir = TempDir::new().expect("temporary folder");
        let full = dir.path().join("Full");
        fs::create_dir(&full).expect("folder");
        write(&full.join("Azula.d2s"), b"", 0);
        let empty = dir.path().join("Empty");
        fs::create_dir(&empty).expect("folder");
        let absent = dir.path().join("Absent");
        assert_eq!(
            FsSaveStore.delete_folder(&full),
            Err(unwritable(&full, fs::remove_dir(&full)))
        );
        assert_eq!(
            FsSaveStore.delete_folder(&absent),
            Err(unwritable(&absent, fs::remove_dir(&absent)))
        );
        FsSaveStore.delete_folder(&empty).expect("deleted");
        assert_eq!(names(dir.path()), ["Full"]);
        assert_eq!(names(&full), ["Azula.d2s"]);
    }
}
