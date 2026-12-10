//! Ports to the save files: reading (folder listing, kind, date and size of an entry, content
//! of a file) and writing (move of an entry, creation and deletion of a folder); the file
//! system adapter lives in `d2r-infra`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::time::timestamp::Timestamp;

/// Error of the save files port.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SaveStoreError {
    /// A folder could not be listed (absent, not a folder, access denied…).
    Unlistable {
        /// Folder that was to be listed.
        folder: PathBuf,
        /// Reason given by the system, for the logs.
        reason: String,
    },
    /// A file could not be read (absent, access denied…).
    Unreadable {
        /// File that was to be read.
        file: PathBuf,
        /// Reason given by the system.
        reason: String,
    },
    /// An entry could not be moved, or a folder created or deleted (target already there,
    /// folder not empty, access denied…).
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

/// Read access to the save files.
pub trait SaveStore {
    /// Entries (files and folders) directly in `folder`, in no particular order.
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError>;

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
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::SaveStoreError;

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
    fn an_error_is_written_in_json_with_its_path_and_reason_and_read_back() {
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
        for error in errors {
            let json = serde_json::to_string(&error).expect("written");
            assert_eq!(
                serde_json::from_str::<SaveStoreError>(&json).expect("read"),
                error
            );
        }
        assert_eq!(
            serde_json::to_string(&SaveStoreError::Unreadable {
                file: PathBuf::from("saves\\Azula.d2s"),
                reason: "locked".to_owned(),
            })
            .expect("written"),
            r#"{"Unreadable":{"file":"saves\\Azula.d2s","reason":"locked"}}"#
        );
    }
}
