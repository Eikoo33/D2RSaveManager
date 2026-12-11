//! Hand-written rewriter for the tests of the rewrite of the saves: files held in memory,
//! copied, written, renamed and deleted through the port, with the refusal of a given
//! operation on a given path on demand. Its clones share the same files.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::save_store::{SaveRewriter, SaveStoreError};

/// An operation of the port, for the refusals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// [`SaveRewriter::copy_file`], refused on its target.
    Copy,
    /// [`SaveRewriter::write_file`], refused on its file.
    Write,
    /// [`SaveRewriter::replace_file`], refused on its target.
    Replace,
    /// [`SaveRewriter::delete_file`], refused on its file.
    Delete,
}

/// Files whose content changes with the operations of the port. An operation may be refused
/// on a path: every call of this operation whose target is this path fails, and changes
/// nothing.
#[derive(Clone, Default)]
pub struct FakeRewriter {
    files: Arc<Mutex<BTreeMap<PathBuf, Vec<u8>>>>,
    refused: Vec<(Operation, PathBuf)>,
}

impl FakeRewriter {
    /// Adds the file `file`, whose content is `content`.
    pub fn with_file(self, file: &str, content: &str) -> Self {
        self.files()
            .insert(PathBuf::from(file), content.as_bytes().to_vec());
        self
    }

    /// Adds the file `file`, whose content is the bytes `content`.
    pub fn with_bytes(self, file: &str, content: &[u8]) -> Self {
        self.files().insert(PathBuf::from(file), content.to_vec());
        self
    }

    /// Refuses `operation` when its target is `path`.
    pub fn refusing(mut self, operation: Operation, path: &str) -> Self {
        self.refused.push((operation, PathBuf::from(path)));
        self
    }

    /// Every file and its content, as text.
    pub fn contents(&self) -> BTreeMap<PathBuf, String> {
        self.files()
            .iter()
            .map(|(path, content)| {
                let text = String::from_utf8(content.clone()).expect("text");
                (path.clone(), text)
            })
            .collect()
    }

    /// Every file and its content, as bytes.
    pub fn bytes(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        self.files().clone()
    }

    fn files(&self) -> MutexGuard<'_, BTreeMap<PathBuf, Vec<u8>>> {
        self.files.lock().expect("files")
    }

    /// Fails if `operation` is refused on `target`.
    fn check(&self, operation: Operation, target: &Path) -> Result<(), SaveStoreError> {
        if self.refused.contains(&(operation, target.to_path_buf())) {
            return Err(SaveStoreError::Unwritable {
                path: target.to_path_buf(),
                reason: "refused".to_owned(),
            });
        }
        Ok(())
    }
}

impl SaveRewriter for FakeRewriter {
    fn copy_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        self.check(Operation::Copy, to)?;
        let mut files = self.files();
        let content = files[from].clone();
        files.insert(to.to_path_buf(), content);
        Ok(())
    }

    fn write_file(&self, file: &Path, content: &[u8]) -> Result<(), SaveStoreError> {
        self.check(Operation::Write, file)?;
        self.files().insert(file.to_path_buf(), content.to_vec());
        Ok(())
    }

    fn replace_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        self.check(Operation::Replace, to)?;
        let mut files = self.files();
        let content = files.remove(from).expect("file to rename");
        files.insert(to.to_path_buf(), content);
        Ok(())
    }

    fn delete_file(&self, file: &Path) -> Result<(), SaveStoreError> {
        self.check(Operation::Delete, file)?;
        self.files().remove(file);
        Ok(())
    }
}
