//! Hand-written target of the copies for the tests: nothing written, every call noted.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::backup::{BackupTarget, CopyReport};

/// What the target does with a call of `copy_files`: given the target folder and the report.
type Answer = Box<dyn Fn(&Path, &mut CopyReport) + Send>;

/// The copies asked: source, files, target folder.
type Copies = Vec<(PathBuf, Vec<PathBuf>, PathBuf)>;

/// What the fake target was asked, and what it answers.
#[derive(Default)]
struct TargetState {
    folders: HashSet<PathBuf>,
    answer: Option<Answer>,
    copies: Copies,
    during_copy: Option<Box<dyn FnOnce() + Send>>,
    not_copied: HashSet<PathBuf>,
    undeletable: HashSet<PathBuf>,
    deleted: Vec<PathBuf>,
    deleted_folders: Vec<PathBuf>,
}

/// Target whose folders and answers are set by the test; a folder copied into becomes one of
/// its folders. By default each file is counted as copied, 2 bytes, and comes out up to date
/// unless the test says it does not; every file and folder is deleted unless the test refuses
/// it.
/// Nothing is written: the deletions are only noted. Its clones share its state.
#[derive(Clone, Default)]
pub struct FakeBackupTarget(Arc<Mutex<TargetState>>);

impl FakeBackupTarget {
    /// Adds the folder `folder`.
    pub fn with_folder(self, folder: &str) -> Self {
        self.state().folders.insert(PathBuf::from(folder));
        self
    }

    /// Answers each copy with `answer` instead of counting its files as copied.
    pub fn answering(self, answer: impl Fn(&Path, &mut CopyReport) + Send + 'static) -> Self {
        self.state().answer = Some(Box::new(answer));
        self
    }

    /// Leaves the copy of the file `file` (relative to the source) not up to date.
    pub fn with_not_copied(self, file: &str) -> Self {
        self.state().not_copied.insert(PathBuf::from(file));
        self
    }

    /// Refuses to delete the file or the folder `file`.
    pub fn with_undeletable(self, file: &str) -> Self {
        self.state().undeletable.insert(PathBuf::from(file));
        self
    }

    /// The folders deleted, in order.
    pub fn deleted_folders(&self) -> Vec<PathBuf> {
        self.state().deleted_folders.clone()
    }

    /// The files deleted, in order.
    pub fn deleted(&self) -> Vec<PathBuf> {
        self.state().deleted.clone()
    }

    /// Runs `action` during the next copy, before it is noted.
    pub fn during_next_copy(&self, action: impl FnOnce() + Send + 'static) {
        self.state().during_copy = Some(Box::new(action));
    }

    /// The copies asked (source, files, target folder), in order.
    pub fn copies(&self) -> Copies {
        self.state().copies.clone()
    }

    /// The target folders of the copies asked, in order.
    pub fn targets(&self) -> Vec<PathBuf> {
        self.copies()
            .into_iter()
            .map(|(_, _, target)| target)
            .collect()
    }

    fn state(&self) -> MutexGuard<'_, TargetState> {
        self.0.lock().expect("target")
    }
}

impl BackupTarget for FakeBackupTarget {
    fn is_directory(&self, path: &Path) -> bool {
        self.state().folders.contains(path)
    }

    fn copy_files(
        &self,
        source: &Path,
        files: &[PathBuf],
        target: &Path,
        report: &mut CopyReport,
    ) -> Vec<PathBuf> {
        let action = self.state().during_copy.take();
        if let Some(action) = action {
            action();
        }
        let mut state = self.state();
        state
            .copies
            .push((source.to_path_buf(), files.to_vec(), target.to_path_buf()));
        state.folders.insert(target.to_path_buf());
        match &state.answer {
            Some(answer) => answer(target, report),
            None => files.iter().for_each(|file| {
                report.add_copied(&file.to_string_lossy().replace('\\', "/"), 2);
            }),
        }
        files
            .iter()
            .filter(|file| state.not_copied.contains(*file))
            .cloned()
            .collect()
    }

    fn delete_file(&self, file: &Path) -> Result<(), String> {
        let mut state = self.state();
        if state.undeletable.contains(file) {
            return Err("locked".to_owned());
        }
        state.deleted.push(file.to_path_buf());
        Ok(())
    }

    fn delete_folder(&self, folder: &Path) -> Result<(), String> {
        let mut state = self.state();
        if state.undeletable.contains(folder) {
            return Err("in use".to_owned());
        }
        state.deleted_folders.push(folder.to_path_buf());
        Ok(())
    }
}
