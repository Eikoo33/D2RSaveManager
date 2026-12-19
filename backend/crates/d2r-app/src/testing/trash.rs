//! Hand-written Recycle Bin for the tests: nothing moved, every path sent kept.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::backup::trash::Trash;

/// Recycle Bin that only notes the paths sent to it, and refuses those the test says.
#[derive(Default)]
pub struct FakeTrash {
    trashed: Mutex<Vec<PathBuf>>,
    refused: HashSet<PathBuf>,
}

impl FakeTrash {
    /// Refuses the path `path`, with the reason `access denied`.
    #[must_use]
    pub fn refusing(mut self, path: &str) -> Self {
        self.refused.insert(PathBuf::from(path));
        self
    }

    /// The paths sent to the Recycle Bin, in order.
    pub fn trashed(&self) -> Vec<PathBuf> {
        self.trashed.lock().expect("trashed").clone()
    }
}

impl Trash for FakeTrash {
    fn send_to_trash(&self, path: &Path) -> Result<(), String> {
        if self.refused.contains(path) {
            return Err("access denied".to_owned());
        }
        self.trashed
            .lock()
            .expect("trashed")
            .push(path.to_path_buf());
        Ok(())
    }
}
