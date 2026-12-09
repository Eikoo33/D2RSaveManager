//! Hand-written save store for the tests: files and folders under `saves`, held in memory.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use crate::save_store::{FileMetadata, SaveStore, SaveStoreError};

/// Root of the fake store, always a folder.
pub const SAVES: &str = "saves";

/// Path relative to the root of the fake store.
pub fn saves(relative: &str) -> PathBuf {
    Path::new(SAVES).join(relative)
}

/// File of the fake store: its content, or the reason why it cannot be read, and its metadata.
struct FakeFile {
    path: PathBuf,
    content: Result<Vec<u8>, String>,
    metadata: FileMetadata,
}

/// Regular files and folders, and the paths whose kind was asked.
pub struct FakeStore {
    files: Vec<FakeFile>,
    directories: Vec<PathBuf>,
    queries: RefCell<Vec<PathBuf>>,
}

impl FakeStore {
    /// Empty files and folders, paths relative to `saves`.
    pub fn new(files: &[&str], directories: &[&str]) -> Self {
        let mut all_directories = vec![PathBuf::from(SAVES)];
        all_directories.extend(directories.iter().map(|d| saves(d)));
        let store = FakeStore {
            files: Vec::new(),
            directories: all_directories,
            queries: RefCell::new(Vec::new()),
        };
        files.iter().fold(store, |store, file| {
            store.with_file(file, Ok(Vec::new()), 0)
        })
    }

    /// Adds a file, relative to `saves`: its content or the reason why it cannot be read, and
    /// its date; its size is the length of its content.
    pub fn with_file(mut self, file: &str, content: Result<Vec<u8>, &str>, modified: i64) -> Self {
        let size = content.as_ref().map_or(0, |bytes| bytes.len() as u64);
        self.files.push(FakeFile {
            path: saves(file),
            content: content.map_err(str::to_owned),
            metadata: FileMetadata { modified, size },
        });
        self
    }

    /// Paths whose kind was asked, in order.
    pub fn queries(&self) -> Vec<PathBuf> {
        self.queries.borrow().clone()
    }

    fn file(&self, path: &Path) -> &FakeFile {
        self.files
            .iter()
            .find(|f| f.path == path)
            .expect("file of the fake store")
    }
}

impl SaveStore for FakeStore {
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError> {
        if !self.directories.iter().any(|d| d == folder) {
            return Err(SaveStoreError::Unlistable {
                folder: folder.to_path_buf(),
                reason: "absent".to_string(),
            });
        }
        Ok(self
            .files
            .iter()
            .map(|f| &f.path)
            .chain(&self.directories)
            .filter(|p| p.parent() == Some(folder))
            .cloned()
            .collect())
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        self.queries.borrow_mut().push(path.to_path_buf());
        self.files.iter().any(|f| f.path == path)
    }

    fn is_directory(&self, path: &Path) -> bool {
        self.queries.borrow_mut().push(path.to_path_buf());
        self.directories.iter().any(|d| d == path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
        Ok(self.file(path).metadata)
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
        self.file(path)
            .content
            .clone()
            .map_err(|reason| SaveStoreError::Unreadable {
                file: path.to_path_buf(),
                reason,
            })
    }
}
