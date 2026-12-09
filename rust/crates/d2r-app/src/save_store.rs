//! Port to the save files (folder listing, kind, date and size of an entry, content of a
//! file); the file system adapter lives in `d2r-infra`.

use std::path::{Path, PathBuf};

/// Error of the save files port.
#[derive(Clone, Debug, PartialEq)]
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
}

impl SaveStoreError {
    /// Reason given by the system.
    pub fn reason(&self) -> &str {
        match self {
            SaveStoreError::Unlistable { reason, .. }
            | SaveStoreError::Unreadable { reason, .. } => reason,
        }
    }
}

/// Date and size of a file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileMetadata {
    /// Date of the last modification, in milliseconds since 1970.
    pub modified: i64,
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
        assert_eq!(
            (unlistable.reason(), unreadable.reason()),
            ("absent", "locked")
        );
    }
}
