//! Hand-written disk for the tests of the writes: files and folders held in memory, moved,
//! created and deleted through the ports, with the refusals of a real disk on demand.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::save_files::eq_ignore_case;
use crate::save_store::{
    EntryKind, FileMetadata, ListedEntry, SaveRewriter, SaveStore, SaveStoreError, SaveWriter,
};
use crate::time::timestamp::Timestamp;

/// Files (their content) and folders (no content), by path.
type Entries = BTreeMap<PathBuf, Option<Vec<u8>>>;

/// What runs once, just before the first write (move or copy to a new file).
type WriteHook = Box<dyn FnOnce() + Send>;

/// What runs at each copy or write of a file of the rewriter.
type RewriteHook = Arc<dyn Fn() + Send + Sync>;

/// The queries of the disk (method of the port, path), in order.
type Calls = Vec<(&'static str, PathBuf)>;

/// Disk whose entries change with the writes. Folders may be unlistable, files unreadable,
/// entries refuse to be written or deleted (some only once copied), the moves and the copies
/// to a new file may all fail after a number of them, a copy may come out different from its
/// original, and the first write (move or copy to a new file) may run a hook (one that
/// blocks, for instance). It records its queries (listings, kinds, metadata). Its clones share
/// its entries and its queries.
#[derive(Clone, Default)]
pub struct FakeDisk {
    entries: Arc<Mutex<Entries>>,
    unlistable: Vec<PathBuf>,
    unreadable: Vec<PathBuf>,
    refused: Vec<PathBuf>,
    undeletable: Vec<PathBuf>,
    altered_copies: Vec<PathBuf>,
    moves_left: Arc<Mutex<Option<usize>>>,
    copies_left: Arc<Mutex<Option<usize>>>,
    undeletable_copies: Vec<PathBuf>,
    held: Arc<Mutex<Vec<PathBuf>>>,
    before_first_write: Arc<Mutex<Option<WriteHook>>>,
    on_rewrite: Option<RewriteHook>,
    calls: Arc<Mutex<Calls>>,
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

    /// Refuses to read the file `file` (a file another program holds without sharing).
    pub fn with_unreadable(mut self, file: &str) -> Self {
        self.unreadable.push(PathBuf::from(file));
        self
    }

    /// Refuses to move, create or delete `path`.
    pub fn with_refused(mut self, path: &str) -> Self {
        self.refused.push(PathBuf::from(path));
        self
    }

    /// Refuses to delete the file `file`.
    pub fn with_undeletable(mut self, file: &str) -> Self {
        self.undeletable.push(PathBuf::from(file));
        self
    }

    /// Writes other bytes than those of the original when a file is copied to the new file
    /// `file` (a copy that went wrong).
    pub fn with_altered_copy(mut self, file: &str) -> Self {
        self.altered_copies.push(PathBuf::from(file));
        self
    }

    /// Accepts `moves` moves, then refuses all the next ones (a full disk).
    pub fn with_moves_left(self, moves: usize) -> Self {
        *self.moves_left.lock().expect("moves") = Some(moves);
        self
    }

    /// Accepts `copies` copies to a new file, then refuses all the next ones (a full disk).
    pub fn with_copies_left(self, copies: usize) -> Self {
        *self.copies_left.lock().expect("copies") = Some(copies);
        self
    }

    /// Refuses to delete the file `file` once a file was copied to it (a copy that another
    /// program holds open).
    pub fn with_undeletable_copy(mut self, file: &str) -> Self {
        self.undeletable_copies.push(PathBuf::from(file));
        self
    }

    /// Runs `hook` once, just before the first write (move or copy to a new file), outside of
    /// the locks of the disk.
    pub fn with_before_first_write(self, hook: impl FnOnce() + Send + 'static) -> Self {
        *self.before_first_write.lock().expect("hook") = Some(Box::new(hook));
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

    /// The queries of the port received so far (method, path), in order.
    pub fn calls(&self) -> Calls {
        self.calls.lock().expect("calls").clone()
    }

    /// Records the query `method` of `path`.
    fn record(&self, method: &'static str, path: &Path) {
        self.calls
            .lock()
            .expect("calls")
            .push((method, path.to_path_buf()));
    }

    fn entries(&self) -> MutexGuard<'_, Entries> {
        self.entries.lock().expect("entries")
    }

    /// Entries directly in `folder`, with their kind; refused for an unlistable folder or
    /// one that is absent or a file.
    fn listed(&self, folder: &Path) -> Result<Vec<ListedEntry>, SaveStoreError> {
        let entries = self.entries();
        if entries.get(folder) != Some(&None) || self.unlistable.iter().any(|u| u == folder) {
            return Err(SaveStoreError::Unlistable {
                folder: folder.to_path_buf(),
                reason: "unlistable".to_owned(),
            });
        }
        Ok(entries
            .iter()
            .filter(|(path, _)| path.parent() == Some(folder))
            .map(|(path, content)| ListedEntry {
                path: path.clone(),
                kind: if content.is_some() {
                    EntryKind::File
                } else {
                    EntryKind::Folder
                },
            })
            .collect())
    }

    /// Runs the hook of the rewrites, if any.
    fn rewriting(&self) {
        if let Some(hook) = &self.on_rewrite {
            hook();
        }
    }

    /// Runs the hook of the first write, if it did not run yet.
    fn writing(&self) {
        let hook = self.before_first_write.lock().expect("hook").take();
        if let Some(hook) = hook {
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
        self.record("list", folder);
        Ok(self.listed(folder)?.into_iter().map(|e| e.path).collect())
    }

    /// The kinds come with the listing, in a single query.
    fn list_with_kinds(&self, folder: &Path) -> Result<Vec<ListedEntry>, SaveStoreError> {
        self.record("list_with_kinds", folder);
        self.listed(folder)
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        self.record("is_regular_file", path);
        matches!(self.entries().get(path), Some(Some(_)))
    }

    fn is_directory(&self, path: &Path) -> bool {
        self.record("is_directory", path);
        self.entries().get(path) == Some(&None)
    }

    /// Date 0, and the size of the content (0 for a folder).
    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
        self.record("metadata", path);
        let size = self.entries()[path].as_ref().map_or(0, Vec::len);
        Ok(FileMetadata {
            modified: Timestamp::from_millis(0),
            size: size as u64,
        })
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
        match self.entries().get(path) {
            _ if self.unreadable.iter().any(|file| file == path) => {
                Err(SaveStoreError::Unreadable {
                    file: path.to_path_buf(),
                    reason: "unreadable".to_owned(),
                })
            }
            Some(Some(content)) => Ok(content.clone()),
            _ => Err(SaveStoreError::Unreadable {
                file: path.to_path_buf(),
                reason: "absent".to_owned(),
            }),
        }
    }
}

impl SaveWriter for FakeDisk {
    /// Moves the entry and, for a folder, everything under it. Like a Windows disk, a name
    /// that differs only by case is the entry itself, and already exists.
    fn move_entry(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        self.writing();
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
        let mut entries = self.entries();
        if entries.keys().any(|path| path.parent() == Some(folder)) {
            return Err(Self::refuse(folder, "not empty"));
        }
        entries.remove(folder);
        Ok(())
    }

    /// Copies the content (other bytes for an altered copy); the date is not kept, every entry
    /// of this disk having date 0.
    fn copy_new_file(&self, from: &Path, to: &Path) -> Result<(), SaveStoreError> {
        self.writing();
        let mut copies_left = self.copies_left.lock().expect("copies");
        if *copies_left == Some(0) {
            return Err(Self::refuse(to, "disk full"));
        }
        let mut entries = self.entries();
        if entries.contains_key(to) {
            return Err(Self::refuse(to, "already exists"));
        }
        if self.refused.iter().any(|r| r == to) {
            return Err(Self::refuse(to, "refused"));
        }
        *copies_left = copies_left.map(|left| left - 1);
        if self.undeletable_copies.iter().any(|u| u == to) {
            self.held.lock().expect("held").push(to.to_path_buf());
        }
        let content = if self.altered_copies.iter().any(|a| a == to) {
            Some(b"altered".to_vec())
        } else {
            entries[from].clone()
        };
        entries.insert(to.to_path_buf(), content);
        Ok(())
    }
}

/// The files of the disk, rewritten in memory; only the deletion of an undeletable file, or of
/// an undeletable copy once copied, is refused.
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
        let held = self.held.lock().expect("held").iter().any(|h| h == file);
        if held || self.undeletable.iter().any(|u| u == file) {
            return Err(Self::refuse(file, "refused"));
        }
        self.entries().remove(file);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use d2r_test_tag::tag;

    use super::FakeDisk;
    use crate::save_store::{SaveRewriter, SaveStoreError, SaveWriter};

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_file_is_copied_whole_to_a_new_file() {
        let disk = FakeDisk::default()
            .with_folder("Backup")
            .with_file("Backup/Hero.d2s", "save")
            .with_folder("Saves");
        disk.copy_new_file(Path::new("Backup/Hero.d2s"), Path::new("Saves/Hero.d2s"))
            .unwrap();
        assert_eq!(disk.content("Saves/Hero.d2s"), "save");
        assert_eq!(disk.content("Backup/Hero.d2s"), "save");
    }

    #[tag(unit)]
    #[test]
    fn a_copy_onto_an_existing_or_a_refused_file_changes_nothing() {
        let disk = FakeDisk::default()
            .with_folder("Saves")
            .with_file("Saves/Hero.d2s", "old")
            .with_file("Saves/Hero.key", "key")
            .with_refused("Saves/Hero.ctl");
        let from = Path::new("Saves/Hero.key");
        let refusals = [
            ("Saves/Hero.d2s", "already exists"),
            ("Saves/Hero.ctl", "refused"),
        ]
        .map(|(to, reason)| {
            (
                disk.copy_new_file(from, Path::new(to)),
                Err(SaveStoreError::Unwritable {
                    path: PathBuf::from(to),
                    reason: reason.to_owned(),
                }),
            )
        });
        for (refused, expected) in refusals {
            assert_eq!(refused, expected);
        }
        assert_eq!(disk.names("Saves"), ["Hero.d2s", "Hero.key"]);
        assert_eq!(disk.content("Saves/Hero.d2s"), "old");
    }

    #[tag(unit)]
    #[test]
    fn after_the_copies_left_every_copy_is_refused() {
        let disk = FakeDisk::default()
            .with_folder("Saves")
            .with_file("Saves/Hero.d2s", "save")
            .with_copies_left(1);
        let from = Path::new("Saves/Hero.d2s");
        disk.copy_new_file(from, Path::new("Saves/Copy.d2s"))
            .unwrap();
        assert_eq!(
            disk.copy_new_file(from, Path::new("Saves/Other.d2s")),
            Err(SaveStoreError::Unwritable {
                path: PathBuf::from("Saves/Other.d2s"),
                reason: "disk full".to_owned()
            })
        );
        assert_eq!(disk.names("Saves"), ["Copy.d2s", "Hero.d2s"]);
    }

    #[tag(unit)]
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
