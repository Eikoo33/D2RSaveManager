//! Port to the save files (folder listing and kind of an entry); the file system adapter
//! lives in `d2r-infra`.

use std::path::{Path, PathBuf};

/// Error of the save files port.
#[derive(Debug, PartialEq)]
pub enum SaveStoreError {
    /// A folder could not be listed (absent, not a folder, access denied…).
    Unlistable {
        /// Folder that was to be listed.
        folder: PathBuf,
        /// Reason given by the system, for the logs.
        reason: String,
    },
}

/// Read access to the save files.
pub trait SaveStore {
    /// Entries (files and folders) directly in `folder`, in no particular order.
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError>;

    /// Whether `path` is a regular file, following symbolic links; `false` if it is absent.
    fn is_regular_file(&self, path: &Path) -> bool;

    /// Whether `path` is a folder, following symbolic links; `false` if it is absent.
    fn is_directory(&self, path: &Path) -> bool;
}
