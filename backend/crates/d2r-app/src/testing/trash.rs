//! Hand-written Recycle Bin for the tests: nothing moved, every path sent kept.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::backup::trash::Trash;

/// What the test does while the next path is sent to the Recycle Bin.
type During = Box<dyn FnOnce() + Send>;

/// Recycle Bin that only notes the paths sent to it, and refuses those the test says.
#[derive(Default)]
pub struct FakeTrash {
    trashed: Mutex<Vec<PathBuf>>,
    refused: HashSet<PathBuf>,
    during_next_send: Mutex<Option<During>>,
}

impl FakeTrash {
    /// Refuses the path `path`, with the reason `access denied`.
    #[must_use]
    pub fn refusing(mut self, path: &str) -> Self {
        self.refused.insert(PathBuf::from(path));
        self
    }

    /// Does `work` when the next path is sent to the Recycle Bin, before it is noted.
    pub fn during_next_send(&self, work: impl FnOnce() + Send + 'static) {
        *self.during_next_send.lock().expect("during") = Some(Box::new(work));
    }

    /// The paths sent to the Recycle Bin, in order.
    pub fn trashed(&self) -> Vec<PathBuf> {
        self.trashed.lock().expect("trashed").clone()
    }
}

impl Trash for FakeTrash {
    fn send_to_trash(&self, path: &Path) -> Result<(), String> {
        let during = self.during_next_send.lock().expect("during").take();
        if let Some(work) = during {
            work();
        }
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
