//! Ports to the save files: reading (folder listing, kind, date and size of an entry, content
//! of a file) and writing (move of an entry, creation and deletion of a folder, copy of a
//! file to a new one); the file
//! system adapter lives in `d2r-infra`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::time::timestamp::Timestamp;

/// Error of the save files port. Its `Display` is an English text for the logs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Error)]
pub enum SaveStoreError {
    /// A folder could not be listed (absent, not a folder, access denied…).
    #[error("cannot list the folder {}: {reason}", folder.display())]
    Unlistable {
        /// Folder that was to be listed.
        folder: PathBuf,
        /// Reason given by the system, for the logs.
        reason: String,
    },
    /// A file could not be read (absent, access denied…).
    #[error("cannot read the file {}: {reason}", file.display())]
    Unreadable {
        /// File that was to be read.
        file: PathBuf,
        /// Reason given by the system.
        reason: String,
    },
    /// An entry could not be moved, or a folder created or deleted (target already there,
    /// folder not empty, access denied…).
    #[error("cannot write {}: {reason}", path.display())]
    Unwritable {
        /// Entry that was to be moved, created or deleted.
        path: PathBuf,
        /// Reason given by the system.
        reason: String,
    },
}

impl SaveStoreError {
    /// Reason given by the system.
    pub fn reason(&self) -> &str {
        match self {
            SaveStoreError::Unlistable { reason, .. }
            | SaveStoreError::Unreadable { reason, .. }
            | SaveStoreError::Unwritable { reason, .. } => reason,
        }
    }
}

/// Date and size of a file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileMetadata {
    /// Date of the last modification.
    pub modified: Timestamp,
    /// Size, in bytes.
    pub size: u64,
}

/// Kind of an entry of a folder, following symbolic links.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    /// A regular file.
    File,
    /// A folder.
    Folder,
    /// Neither (a dangling link, an entry that vanished after the listing…).
    Other,
}

/// An entry of a folder and its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedEntry {
    /// Path of the entry.
    pub path: PathBuf,
    /// Its kind, following symbolic links.
    pub kind: EntryKind,
}

/// Read access to the save files.
pub trait SaveStore {
    /// Entries (files and folders) directly in `folder`, in no particular order.
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError>;

    /// Entries directly in `folder`, in no particular order, each with its kind: what
    /// [`list`](Self::list) then [`is_regular_file`](Self::is_regular_file) and
    /// [`is_directory`](Self::is_directory) of each entry tell, which this default asks. A
    /// store that learns the kinds with the listing itself answers in a single query.
    fn list_with_kinds(&self, folder: &Path) -> Result<Vec<ListedEntry>, SaveStoreError> {
        Ok(self
            .list(folder)?
            .into_iter()
            .map(|path| {
                let kind = if self.is_regular_file(&path) {
                    EntryKind::File
                } else if self.is_directory(&path) {
                    EntryKind::Folder
                } else {
                    EntryKind::Other
                };
                ListedEntry { path, kind }
            })
            .collect())
    }

    /// Whether `path` is a regular file, following symbolic links; `false` if it is absent.
    fn is_regular_file(&self, path: &Path) -> bool;

    /// Whether `path` is a folder, following symbolic links; `false` if it is absent.
    fn is_directory(&self, path: &Path) -> bool;

    /// Date and size of the file `path`, following symbolic links.
    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError>;

    /// Whole content of the file `path`.
    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError>;
}

/// Write access to the save files, never overwriting anything.
pub trait SaveWriter: SaveStore {
    /// Moves the file or folder `from` to `to`; refused if `to` already exists.
    fn move_entry(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError>;

    /// Creates the folder `folder`, whose parent exists; refused if `folder` already exists.
    fn create_folder(&self, folder: &Path) -> Result<(), SaveStoreError>;

    /// Deletes the folder `folder`; refused if it is not empty.
    fn delete_folder(&self, folder: &Path) -> Result<(), SaveStoreError>;

    /// Copies the whole file `from` to `to`, keeping its modification date; refused if `to`
    /// already exists, and then nothing is changed. The copy is written to `<to>.tmp`, then
    /// renamed, and that temporary file is removed after a failure.
    fn copy_new_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError>;
}

/// Rewrite of the content of the save files, which, unlike [`SaveWriter`], replaces files:
/// the safety copies, the temporary files and the saves themselves.
pub trait SaveRewriter {
    /// Copies the file `from` to `to`, replacing `to` if it exists.
    fn copy_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError>;

    /// Writes `content` to the file `file`, replacing it if it exists.
    fn write_file(&self, file: &Path, content: &[u8]) -> Result<(), SaveStoreError>;

    /// Renames the file `from` to `to` in one step, replacing `to` if it exists.
    fn replace_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError>;

    /// Deletes the file `file`.
    fn delete_file(&self, file: &Path) -> Result<(), SaveStoreError>;
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{EntryKind, ListedEntry, SaveStore, SaveStoreError};
    use crate::testing::save_store::{FakeStore, SAVES, saves};

    #[test]
    fn every_error_has_an_english_text_for_the_logs() {
        let texts = [
            (
                SaveStoreError::Unlistable {
                    folder: PathBuf::from("saves"),
                    reason: "absent".to_owned(),
                },
                "cannot list the folder saves: absent",
            ),
            (
                SaveStoreError::Unreadable {
                    file: PathBuf::from("saves\\Azula.d2s"),
                    reason: "locked".to_owned(),
                },
                "cannot read the file saves\\Azula.d2s: locked",
            ),
            (
                SaveStoreError::Unwritable {
                    path: PathBuf::from("saves\\Mules"),
                    reason: "not empty".to_owned(),
                },
                "cannot write saves\\Mules: not empty",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
            assert!(std::error::Error::source(&error).is_none());
        }
    }

    #[test]
    fn the_reason_of_an_error_is_that_of_the_system() {
        let unlistable = SaveStoreError::Unlistable {
            folder: PathBuf::from("saves"),
            reason: "absent".to_owned(),
        };
        let unreadable = SaveStoreError::Unreadable {
            file: PathBuf::from("saves/Azula.d2s"),
            reason: "locked".to_owned(),
        };
        let unwritable = SaveStoreError::Unwritable {
            path: PathBuf::from("saves/Mules"),
            reason: "not empty".to_owned(),
        };
        assert_eq!(
            (
                unlistable.reason(),
                unreadable.reason(),
                unwritable.reason()
            ),
            ("absent", "locked", "not empty")
        );
    }

    #[test]
    fn every_error_is_written_in_json_with_its_path_and_reason_and_read_back() {
        let errors = [
            SaveStoreError::Unlistable {
                folder: PathBuf::from("saves"),
                reason: "absent".to_owned(),
            },
            SaveStoreError::Unreadable {
                file: PathBuf::from("saves\\Azula.d2s"),
                reason: "locked".to_owned(),
            },
            SaveStoreError::Unwritable {
                path: PathBuf::from("saves\\Mules"),
                reason: "denied".to_owned(),
            },
        ];
        let expected = [
            r#"{"Unlistable":{"folder":"saves","reason":"absent"}}"#,
            r#"{"Unreadable":{"file":"saves\\Azula.d2s","reason":"locked"}}"#,
            r#"{"Unwritable":{"path":"saves\\Mules","reason":"denied"}}"#,
        ];
        for (error, expected) in errors.into_iter().zip(expected) {
            let json = serde_json::to_string(&error).expect("written");
            assert_eq!(json, expected);
            assert_eq!(
                serde_json::from_str::<SaveStoreError>(&json).expect("read"),
                error
            );
        }
    }

    #[test]
    fn by_default_the_kind_of_each_listed_entry_is_asked_after_the_listing() {
        let store = FakeStore::new(&["Azula.d2s"], &["Mules"]).with_broken("Gone.d2s");
        let mut listed = store.list_with_kinds(Path::new(SAVES)).expect("listed");
        listed.sort_by(|a, b| a.path.cmp(&b.path));
        let entry = |relative: &str, kind| ListedEntry {
            path: saves(relative),
            kind,
        };
        assert_eq!(
            listed,
            [
                entry("Azula.d2s", EntryKind::File),
                entry("Gone.d2s", EntryKind::Other),
                entry("Mules", EntryKind::Folder),
            ]
        );
        assert_eq!(
            store.list_with_kinds(&saves("Absent")),
            Err(SaveStoreError::Unlistable {
                folder: saves("Absent"),
                reason: "absent".to_owned(),
            })
        );
    }
}
