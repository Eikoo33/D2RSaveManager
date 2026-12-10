//! Folder of a test, created empty in the temporary folder of the system and deleted with
//! its content when dropped.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Number of the next folder, unique in the process.
static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A temporary folder, deleted when dropped.
pub struct TempDir(PathBuf);

impl TempDir {
    /// A new empty folder, named after the process and a counter.
    pub fn new() -> Self {
        let number = NEXT.fetch_add(1, Ordering::SeqCst);
        let path =
            std::env::temp_dir().join(format!("d2r-server-test-{}-{number}", std::process::id()));
        // a folder left by a crashed run of a process of the same number
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temporary folder");
        TempDir(path)
    }

    /// The folder.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
