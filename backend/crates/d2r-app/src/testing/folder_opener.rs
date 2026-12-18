//! Hand-written opener of folders for the tests: no window, every folder opened kept.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::logs::folder_opener::FolderOpener;

/// Opener of folders that only notes the folders opened.
#[derive(Default)]
pub struct FakeFolderOpener(Mutex<Vec<PathBuf>>);

impl FakeFolderOpener {
    /// The folders opened, in order.
    pub fn opened(&self) -> Vec<PathBuf> {
        self.0.lock().expect("folders").clone()
    }
}

impl FolderOpener for FakeFolderOpener {
    fn open(&self, folder: &Path) {
        self.0.lock().expect("folders").push(folder.to_path_buf());
    }
}
