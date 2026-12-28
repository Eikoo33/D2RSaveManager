//! Hand-written save store for the tests: files and folders under `saves`, held in memory, and
//! the same store stopped by the test during a scan.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::save_store::{EntryKind, FileMetadata, ListedEntry, SaveStore, SaveStoreError};
use crate::time::timestamp::Timestamp;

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

/// Regular files and folders, and the paths whose kind was asked. Folders may be unlistable,
/// and entries broken (listed, but neither a file nor a folder, and without metadata).
pub struct FakeStore {
    files: Vec<FakeFile>,
    directories: Vec<PathBuf>,
    unlistable: Vec<PathBuf>,
    broken: Vec<PathBuf>,
    queries: Mutex<Vec<PathBuf>>,
}

impl FakeStore {
    /// Empty files and folders, paths relative to `saves`.
    pub fn new(files: &[&str], directories: &[&str]) -> Self {
        let mut all_directories = vec![PathBuf::from(SAVES)];
        all_directories.extend(directories.iter().map(|d| saves(d)));
        let store = FakeStore {
            files: Vec::new(),
            directories: all_directories,
            unlistable: Vec::new(),
            broken: Vec::new(),
            queries: Mutex::new(Vec::new()),
        };
        files.iter().fold(store, |store, file| {
            store.with_file(file, Ok(Vec::new()), 0)
        })
    }

    /// Adds a file, relative to `saves`: its content or the reason why it cannot be read, and
    /// its date (in milliseconds since 1970); its size is the length of its content.
    pub fn with_file(mut self, file: &str, content: Result<Vec<u8>, &str>, modified: i64) -> Self {
        let size = content.as_ref().map_or(0, |bytes| bytes.len() as u64);
        self.files.push(FakeFile {
            path: saves(file),
            content: content.map_err(str::to_owned),
            metadata: FileMetadata {
                modified: Timestamp::from_millis(modified),
                size,
            },
        });
        self
    }

    /// Makes the folder `directory`, relative to `saves` (empty for the root), unlistable.
    pub fn with_unlistable(mut self, directory: &str) -> Self {
        self.unlistable.push(saves(directory));
        self
    }

    /// Adds a broken entry, relative to `saves`: listed, but neither a file nor a folder, and
    /// without metadata (a file deleted after the listing, a dangling link).
    pub fn with_broken(mut self, entry: &str) -> Self {
        self.broken.push(saves(entry));
        self
    }

    /// Paths whose kind was asked, in order.
    pub fn queries(&self) -> Vec<PathBuf> {
        self.queries.lock().expect("queries").clone()
    }

    fn ask(&self, path: &Path) {
        self.queries
            .lock()
            .expect("queries")
            .push(path.to_path_buf());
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
        Ok(self
            .list_with_kinds(folder)?
            .into_iter()
            .map(|entry| entry.path)
            .collect())
    }

    /// The kinds come with the listing, none of them asked: files, then folders, then broken
    /// entries (neither).
    fn list_with_kinds(&self, folder: &Path) -> Result<Vec<ListedEntry>, SaveStoreError> {
        if !self.directories.iter().any(|d| d == folder)
            || self.unlistable.iter().any(|d| d == folder)
        {
            return Err(SaveStoreError::Unlistable {
                folder: folder.to_path_buf(),
                reason: "absent".to_string(),
            });
        }
        let files = self.files.iter().map(|f| (&f.path, EntryKind::File));
        let directories = self.directories.iter().map(|d| (d, EntryKind::Folder));
        let broken = self.broken.iter().map(|b| (b, EntryKind::Other));
        Ok(files
            .chain(directories)
            .chain(broken)
            .filter(|(path, _)| path.parent() == Some(folder))
            .map(|(path, kind)| ListedEntry {
                path: path.clone(),
                kind,
            })
            .collect())
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        self.ask(path);
        self.files.iter().any(|f| f.path == path)
    }

    fn is_directory(&self, path: &Path) -> bool {
        self.ask(path);
        self.directories.iter().any(|d| d == path)
    }

    /// Metadata of a file, or of a folder (date 0, size 0); a broken entry has none.
    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
        if self.broken.iter().any(|b| b == path) {
            return Err(SaveStoreError::Unreadable {
                file: path.to_path_buf(),
                reason: "vanished".to_string(),
            });
        }
        if self.directories.iter().any(|d| d == path) {
            return Ok(FileMetadata {
                modified: Timestamp::from_millis(0),
                size: 0,
            });
        }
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

/// Bound of every wait of the concurrency tests: a test that fails never hangs.
pub const WAIT: Duration = Duration::from_secs(10);

/// The gate of a [`GatedStore`]: told when a listing reaches it, then held until released.
struct Gate {
    reached: Sender<()>,
    released: Receiver<()>,
}

/// A [`FakeStore`] whose next listing, once armed, stops the scan until the test releases it;
/// its clones share the store and the gate.
#[derive(Clone)]
pub struct GatedStore {
    store: Arc<FakeStore>,
    gate: Arc<Mutex<Option<Gate>>>,
}

impl GatedStore {
    /// `store`, without gate.
    pub fn new(store: FakeStore) -> Self {
        GatedStore {
            store: Arc::new(store),
            gate: Arc::default(),
        }
    }

    /// Stops the next listing: the receiver tells it is reached, the sender releases it.
    pub fn arm(&self) -> (Receiver<()>, Sender<()>) {
        let (reached, reached_rx) = mpsc::channel();
        let (release, released) = mpsc::channel();
        *self.gate.lock().expect("gate") = Some(Gate { reached, released });
        (reached_rx, release)
    }

    /// Stops at the gate, if armed, until the test releases it; disarms it.
    fn pass_gate(&self) {
        let gate = self.gate.lock().expect("gate").take();
        if let Some(gate) = gate {
            gate.reached.send(()).expect("test waiting");
            let _ = gate.released.recv_timeout(WAIT);
        }
    }
}

impl SaveStore for GatedStore {
    fn list(&self, folder: &Path) -> Result<Vec<PathBuf>, SaveStoreError> {
        self.pass_gate();
        self.store.list(folder)
    }

    fn list_with_kinds(&self, folder: &Path) -> Result<Vec<ListedEntry>, SaveStoreError> {
        self.pass_gate();
        self.store.list_with_kinds(folder)
    }

    fn is_regular_file(&self, path: &Path) -> bool {
        self.store.is_regular_file(path)
    }

    fn is_directory(&self, path: &Path) -> bool {
        self.store.is_directory(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, SaveStoreError> {
        self.store.metadata(path)
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, SaveStoreError> {
        self.store.read(path)
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::thread;

    use d2r_test_tag::tag;

    use super::{FakeStore, GatedStore, SAVES, WAIT, saves};
    use crate::save_store::{EntryKind, ListedEntry, SaveStore, SaveStoreError};

    #[tag(unit)]
    #[test]
    fn the_fake_store_lists_each_entry_with_its_kind_without_asking_it() {
        let store = FakeStore::new(&["Azula.d2s"], &["Mules"]).with_broken("Gone.d2s");
        let mut listed = store.list_with_kinds(Path::new(SAVES)).expect("listed");
        listed.sort_by(|a, b| a.path.cmp(&b.path));
        let entry = |relative: &str, kind| ListedEntry {
            path: saves(relative),
            kind,
        };
        assert_eq!(
            listed,
            [
                entry("Azula.d2s", EntryKind::File),
                entry("Gone.d2s", EntryKind::Other),
                entry("Mules", EntryKind::Folder),
            ]
        );
        assert_eq!(store.queries(), Vec::<PathBuf>::new());
        assert_eq!(
            store.list_with_kinds(&saves("Absent")),
            Err(SaveStoreError::Unlistable {
                folder: saves("Absent"),
                reason: "absent".to_owned(),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_listing_with_kinds_is_stopped_by_the_gate_too() {
        let gated = GatedStore::new(FakeStore::new(&["Azula.d2s"], &[]));
        let (reached, release) = gated.arm();
        let listing = thread::spawn({
            let gated = gated.clone();
            move || gated.list_with_kinds(Path::new(SAVES))
        });
        reached
            .recv_timeout(WAIT)
            .expect("listing reached the gate");
        release.send(()).expect("listing waiting");
        assert_eq!(
            listing.join().expect("listing"),
            Ok(vec![ListedEntry {
                path: saves("Azula.d2s"),
                kind: EntryKind::File,
            }])
        );
    }
}
