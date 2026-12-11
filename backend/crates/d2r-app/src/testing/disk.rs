//! Hand-written disk for the tests of the writes: files and folders held in memory, moved,
//! created and deleted through the ports, with the refusals of a real disk on demand.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::save_store::{FileMetadata, SaveRewriter, SaveStore, SaveStoreError, SaveWriter};
use crate::scan::save_files::eq_ignore_case;
use crate::time::timestamp::Timestamp;

/// Files (their content) and folders (no content), by path.
type Entries = BTreeMap<PathBuf, Option<Vec<u8>>>;

/// What runs once, just before the first move.
type MoveHook = Box<dyn FnOnce() + Send>;

/// What runs at each copy or write of a file of the rewriter.
type RewriteHook = Arc<dyn Fn() + Send + Sync>;

/// Disk whose entries change with the writes. Folders may be unlistable, entries refuse to
/// be written, the moves may all fail after a number of them, and the first move may run a
/// hook (one that blocks, for instance). Its clones share its entries.
#[derive(Clone, Default)]
pub struct FakeDisk {
    entries: Arc<Mutex<Entries>>,
    unlistable: Vec<PathBuf>,
    refused: Vec<PathBuf>,
    moves_left: Arc<Mutex<Option<usize>>>,
    before_first_move: Arc<Mutex<Option<MoveHook>>>,
    on_rewrite: Option<RewriteHook>,
}

impl FakeDisk {
    /// Adds the folder `folder`.
    pub fn with_folder(self, folder: &str) -> Self {
        self.entries().insert(PathBuf::from(folder), None);
        self
    }

    /// Adds the file `file`, whose content is `content`.
    pub fn with_file(self, file: &str, content: impl AsRef<[u8]>) -> Self {
        self.entries()
            .insert(PathBuf::from(file), Some(content.as_ref().to_vec()));
        self
    }

    /// Makes the folder `folder` unlistable.
    pub fn with_unlistable(mut self, folder: &str) -> Self {
        self.unlistable.push(PathBuf::from(folder));
        self
    }

    /// Refuses to move, create or delete `path`.
    pub fn with_refused(mut self, path: &str) -> Self {
        self.refused.push(PathBuf::from(path));
        self
    }

    /// Accepts `moves` moves, then refuses all the next ones (a full disk).
    pub fn with_moves_left(self, moves: usize) -> Self {
        *self.moves_left.lock().expect("moves") = Some(moves);
        self
    }

    /// Runs `hook` once, just before the first move, outside of the locks of the disk.
    pub fn with_before_first_move(self, hook: impl FnOnce() + Send + 'static) -> Self {
        *self.before_first_move.lock().expect("hook") = Some(Box::new(hook));
        self
    }

    /// Runs `hook` at each copy or write of a file through the rewriter, outside of the locks
    /// of the disk.
    pub fn with_on_rewrite(mut self, hook: impl Fn() + Send + Sync + 'static) -> Self {
        self.on_rewrite = Some(Arc::new(hook));
        self
    }

    /// Names of the entries directly in `folder`, sorted.
    pub fn names(&self, folder: &str) -> Vec<String> {
        self.entries()
            .keys()
            .filter(|path| path.parent() == Some(Path::new(folder)))
            .map(|path| {
                path.file_name()
                    .expect("name")
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }

    /// Content of the file `file`, as text.
    pub fn content(&self, file: &str) -> String {
        String::from_utf8(self.read(Path::new(file)).expect("file")).expect("text")
    }

    fn entries(&self) -> MutexGuard<'_, Entries> {
        self.entries.lock().expect("entries")
    }

    /// Runs the hook of the rewrites, if any.
    fn rewriting(&self) {
        if let Some(hook) = &self.on_rewrite {
            hook();
        }
    }

    fn refuse(path: &Path, reason: &str) -> SaveStoreError {
        SaveStoreError::Unwritable {
            path: path.to_path_buf(),
            reason: reason.to_owned(),
        }
    }
}

impl SaveStore for FakeDisk {
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError> {
        let entries = self.entries();
        if entries.get(folder) != Some(&None) || self.unlistable.iter().any(|u| u == folder) {
            return Err(SaveStoreError::Unlistable {
                folder: folder.to_path_buf(),
                reason: "unlistable".to_owned(),
            });
        }
        Ok(entries
            .keys()
            .filter(|path| path.parent() == Some(folder))
            .cloned()
            .collect())
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        matches!(self.entries().get(path), Some(Some(_)))
    }

    fn is_directory(&self, path: &Path) -> bool {
        self.entries().get(path) == Some(&None)
    }

    /// Date 0, and the size of the content (0 for a folder).
    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
        let size = self.entries()[path].as_ref().map_or(0, Vec::len);
        Ok(FileMetadata {
            modified: Timestamp::from_millis(0),
            size: size as u64,
        })
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
        Ok(self.entries()[path].clone().expect("a file"))
    }
}

impl SaveWriter for FakeDisk {
    /// Moves the entry and, for a folder, everything under it. Like a Windows disk, a name
    /// that differs only by case is the entry itself, and already exists.
    fn move_entry(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        let hook = self.before_first_move.lock().expect("hook").take();
        if let Some(hook) = hook {
            hook();
        }
        let mut moves_left = self.moves_left.lock().expect("moves");
        if *moves_left == Some(0) {
            return Err(Self::refuse(from, "disk full"));
        }
        let mut entries = self.entries();
        let same_entry = eq_ignore_case(&from.to_string_lossy(), &to.to_string_lossy());
        if entries.contains_key(to) || same_entry {
            return Err(Self::refuse(from, "already exists"));
        }
        if self.refused.iter().any(|r| r == from) {
            return Err(Self::refuse(from, "refused"));
        }
        *moves_left = moves_left.map(|left| left - 1);
        let moved: Vec<PathBuf> = entries
            .keys()
            .filter(|path| path.starts_with(from))
            .cloned()
            .collect();
        for path in moved {
            let content = entries.remove(&path).expect("entry");
            let relative = path.strip_prefix(from).expect("under the entry");
            entries.insert(to.join(relative), content);
        }
        Ok(())
    }

    fn create_folder(&self, folder: &Path) -> Result<(), SaveStoreError> {
        let mut entries = self.entries();
        if entries.contains_key(folder) || self.refused.iter().any(|r| r == folder) {
            return Err(Self::refuse(folder, "refused"));
        }
        entries.insert(folder.to_path_buf(), None);
        Ok(())
    }

    fn delete_folder(&self, folder: &Path) -> Result<(), SaveStoreError> {
        if self.refused.iter().any(|r| r == folder) {
            return Err(Self::refuse(folder, "refused"));
        }
        self.entries().remove(folder);
        Ok(())
    }
}

/// The files of the disk, rewritten in memory; never refused.
impl SaveRewriter for FakeDisk {
    fn copy_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        self.rewriting();
        let mut entries = self.entries();
        let content = entries[from].clone();
        entries.insert(to.to_path_buf(), content);
        Ok(())
    }

    fn write_file(&self, file: &Path, content: &[u8]) -> Result<(), SaveStoreError> {
        self.rewriting();
        self.entries()
            .insert(file.to_path_buf(), Some(content.to_vec()));
        Ok(())
    }

    fn replace_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        let mut entries = self.entries();
        let content = entries.remove(from).expect("file to rename");
        entries.insert(to.to_path_buf(), content);
        Ok(())
    }

    fn delete_file(&self, file: &Path) -> Result<(), SaveStoreError> {
        self.entries().remove(file);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::FakeDisk;
    use crate::save_store::{SaveRewriter, SaveStoreError, SaveWriter};

    #[test]
    fn a_rewritten_file_is_copied_written_replaced_and_deleted_in_memory() {
        let disk = FakeDisk::default()
            .with_folder("Saves")
            .with_file("Saves/Hero.d2s", "old");
        let (file, copy, temporary) = (
            Path::new("Saves/Hero.d2s"),
            Path::new("Saves/Hero.d2s.bak"),
            Path::new("Saves/Hero.d2s.tmp"),
        );
        disk.copy_file(file, copy).unwrap();
        disk.write_file(temporary, b"new").unwrap();
        assert_eq!(
            disk.names("Saves"),
            ["Hero.d2s", "Hero.d2s.bak", "Hero.d2s.tmp"]
        );
        disk.replace_file(temporary, file).unwrap();
        assert_eq!(disk.content("Saves/Hero.d2s"), "new");
        disk.delete_file(copy).unwrap();
        assert_eq!(disk.names("Saves"), ["Hero.d2s"]);
    }

    #[test]
    fn like_windows_a_name_in_another_case_is_the_entry_itself() {
        let disk = FakeDisk::default().with_folder("Runes");
        assert_eq!(
            disk.move_entry(Path::new("Runes"), Path::new("RUNES")),
            Err(SaveStoreError::Unwritable {
                path: PathBuf::from("Runes"),
                reason: "already exists".to_owned()
            })
        );
        assert_eq!(disk.names(""), ["Runes"]);
    }
}
