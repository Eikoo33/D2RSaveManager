//! Hand-written store of the collections for the tests: the collection of each game mode and
//! the copies held in memory (of a global collection, of a dated collection, of trophies), a collection or a copy that cannot be read or written on demand,
//! the number of reads and writes, and a work done when the next collection is set aside.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use d2r_core::game_mode::GameMode;

use crate::collection::collection_store::{CollectionStore, LoadedCollection};
use crate::collection::copy_store::CollectionCopyStore;
use crate::collection::dated_collection::DatedCollection;
use crate::collection::dated_store::LoadedDatedCollection;
use crate::collection::mode_collection::Collection;
use crate::collection::trophy::Trophy;

/// What the fake store holds.
#[derive(Default)]
struct State {
    collections: HashMap<GameMode, Collection>,
    unreadable: HashMap<GameMode, String>,
    unwritable: bool,
    loads: usize,
    writes: usize,
    copies: HashMap<PathBuf, Collection>,
    dated_copies: HashMap<PathBuf, DatedCollection>,
    trophies_copies: HashMap<PathBuf, Vec<Trophy>>,
    /// The copies, of any kind, that cannot be read.
    unreadable_copies: HashMap<PathBuf, String>,
    unwritable_copies: bool,
    set_aside: Vec<(GameMode, PathBuf)>,
    set_aside_refused: bool,
    /// Done when the next collection is set aside, before it is.
    during_set_aside: Option<Box<dyn FnOnce() + Send>>,
}

/// Size the fake store gives to each copy it writes, in bytes.
pub const COPY_SIZE: u64 = 64;

/// Collections in memory; its clones share them.
#[derive(Clone, Default)]
pub struct FakeCollectionStore(Arc<Mutex<State>>);

impl FakeCollectionStore {
    /// A store holding `collection` for `mode`.
    pub fn with_collection(self, mode: GameMode, collection: Collection) -> Self {
        self.state().collections.insert(mode, collection);
        self
    }

    /// A store whose collection of `mode` cannot be read, for `reason`.
    pub fn unreadable(self, mode: GameMode, reason: &str) -> Self {
        self.state().unreadable.insert(mode, reason.to_owned());
        self
    }

    /// A store whose collections cannot be written.
    pub fn unwritable(self) -> Self {
        self.state().unwritable = true;
        self
    }

    /// A store holding the copy `collection` in the file `file`.
    pub fn with_copy(self, file: &str, collection: Collection) -> Self {
        self.state().copies.insert(PathBuf::from(file), collection);
        self
    }

    /// A store holding the copy of the dated collection `dated` in the file `file`.
    pub fn with_dated_copy(self, file: &str, dated: DatedCollection) -> Self {
        self.state().dated_copies.insert(PathBuf::from(file), dated);
        self
    }

    /// A store holding the copy of the trophies `trophies` in the file `file`.
    pub fn with_trophies_copy(self, file: &str, trophies: Vec<Trophy>) -> Self {
        self.state()
            .trophies_copies
            .insert(PathBuf::from(file), trophies);
        self
    }

    /// A store whose copy, of any kind, in the file `file` cannot be read, for `reason`.
    pub fn unreadable_copy(self, file: &str, reason: &str) -> Self {
        self.state()
            .unreadable_copies
            .insert(PathBuf::from(file), reason.to_owned());
        self
    }

    /// A store whose copies cannot be written.
    pub fn unwritable_copies(self) -> Self {
        self.state().unwritable_copies = true;
        self
    }

    /// A store that refuses to set a collection aside.
    pub fn refusing_set_aside(self) -> Self {
        self.state().set_aside_refused = true;
        self
    }

    /// Does `work` when the next collection is set aside, before it is, without holding the
    /// store: `work` may use it.
    pub fn during_next_set_aside(&self, work: impl FnOnce() + Send + 'static) {
        self.state().during_set_aside = Some(Box::new(work));
    }

    /// The collections set aside, each with the file it was copied to, in order.
    pub fn set_aside_files(&self) -> Vec<(GameMode, PathBuf)> {
        self.state().set_aside.clone()
    }

    /// The copy held in the file `file`, none when there is none.
    pub fn copy(&self, file: &str) -> Option<Collection> {
        self.state().copies.get(Path::new(file)).cloned()
    }

    /// The copy of a dated collection held in the file `file`, none when there is none.
    pub fn dated_copy(&self, file: &str) -> Option<DatedCollection> {
        self.state().dated_copies.get(Path::new(file)).cloned()
    }

    /// The copy of trophies held in the file `file`, none when there is none.
    pub fn trophies_copy(&self, file: &str) -> Option<Vec<Trophy>> {
        self.state().trophies_copies.get(Path::new(file)).cloned()
    }

    /// The files of the copies held, of every kind, sorted.
    pub fn copy_files(&self) -> Vec<PathBuf> {
        let state = self.state();
        let mut files: Vec<PathBuf> = (state.copies.keys())
            .chain(state.dated_copies.keys())
            .chain(state.trophies_copies.keys())
            .cloned()
            .collect();
        files.sort();
        files
    }

    /// The collections can be written again.
    pub fn make_writable(&self) {
        self.state().unwritable = false;
    }

    /// The collection held for `mode`, none when it is not started.
    pub fn collection(&self, mode: GameMode) -> Option<Collection> {
        self.state().collections.get(&mode).cloned()
    }

    /// Number of reads.
    pub fn loads(&self) -> usize {
        self.state().loads
    }

    /// Number of successful writes.
    pub fn writes(&self) -> usize {
        self.state().writes
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("collection store")
    }
}

impl CollectionStore for FakeCollectionStore {
    fn load(&self, mode: GameMode) -> LoadedCollection {
        let mut state = self.state();
        state.loads += 1;
        if let Some(reason) = state.unreadable.get(&mode) {
            return LoadedCollection::Unreadable {
                reason: reason.clone(),
            };
        }
        match state.collections.get(&mode) {
            Some(collection) => LoadedCollection::Started(collection.clone()),
            None => LoadedCollection::NotStarted,
        }
    }

    fn save(&self, mode: GameMode, collection: &Collection) -> io::Result<()> {
        let mut state = self.state();
        if state.unwritable {
            return Err(io::Error::other("disk full"));
        }
        state.collections.insert(mode, collection.clone());
        state.writes += 1;
        Ok(())
    }
}

impl CollectionCopyStore for FakeCollectionStore {
    fn load_copy(&self, file: &Path) -> LoadedCollection {
        let state = self.state();
        if let Some(reason) = state.unreadable_copies.get(file) {
            return LoadedCollection::Unreadable {
                reason: reason.clone(),
            };
        }
        match state.copies.get(file) {
            Some(collection) => LoadedCollection::Started(collection.clone()),
            None => LoadedCollection::NotStarted,
        }
    }

    /// Each copy written is [`COPY_SIZE`] bytes.
    fn save_copy(&self, file: &Path, collection: &Collection) -> io::Result<u64> {
        let mut state = self.state();
        if state.unwritable_copies {
            return Err(io::Error::other("backup disk full"));
        }
        state.unreadable_copies.remove(file);
        state.copies.insert(file.to_path_buf(), collection.clone());
        Ok(COPY_SIZE)
    }

    fn load_dated_copy(&self, file: &Path) -> LoadedDatedCollection {
        let state = self.state();
        if let Some(reason) = state.unreadable_copies.get(file) {
            return LoadedDatedCollection::Unreadable {
                reason: reason.clone(),
            };
        }
        match state.dated_copies.get(file) {
            Some(dated) => LoadedDatedCollection::Kept(dated.clone()),
            None => LoadedDatedCollection::Absent,
        }
    }

    /// Each copy written is [`COPY_SIZE`] bytes.
    fn save_dated_copy(&self, file: &Path, dated: &DatedCollection) -> io::Result<u64> {
        let mut state = self.state();
        if state.unwritable_copies {
            return Err(io::Error::other("backup disk full"));
        }
        state.unreadable_copies.remove(file);
        state.dated_copies.insert(file.to_path_buf(), dated.clone());
        Ok(COPY_SIZE)
    }

    fn load_trophies_copy(&self, file: &Path) -> Result<Vec<Trophy>, String> {
        let state = self.state();
        match state.unreadable_copies.get(file) {
            Some(reason) => Err(reason.clone()),
            None => Ok(state.trophies_copies.get(file).cloned().unwrap_or_default()),
        }
    }

    /// Each copy written is [`COPY_SIZE`] bytes.
    fn save_trophies_copy(&self, file: &Path, trophies: &[Trophy]) -> io::Result<u64> {
        let mut state = self.state();
        if state.unwritable_copies {
            return Err(io::Error::other("backup disk full"));
        }
        state.unreadable_copies.remove(file);
        state
            .trophies_copies
            .insert(file.to_path_buf(), trophies.to_vec());
        Ok(COPY_SIZE)
    }

    /// A collection held or unreadable has a file; the file set aside is only noted, and a
    /// file already noted exists.
    fn set_aside(&self, mode: GameMode, to: &Path) -> io::Result<bool> {
        let during = self.state().during_set_aside.take();
        if let Some(work) = during {
            work();
        }
        let mut state = self.state();
        if state.set_aside_refused {
            return Err(io::Error::other("data disk full"));
        }
        let has_file =
            state.collections.contains_key(&mode) || state.unreadable.contains_key(&mode);
        if has_file {
            if state.set_aside.iter().any(|(_, file)| file == to) {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            state.set_aside.push((mode, to.to_path_buf()));
        }
        Ok(has_file)
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use std::io;
    use std::path::{Path, PathBuf};

    use std::collections::BTreeMap;

    use super::{COPY_SIZE, FakeCollectionStore};
    use crate::collection::collection_store::{CollectionStore, LoadedCollection};
    use crate::collection::copy_store::CollectionCopyStore;
    use crate::collection::dated_collection::DatedCollection;
    use crate::collection::dated_store::LoadedDatedCollection;
    use crate::collection::mode_collection::Collection;
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::collection::trophy::Trophy;
    use crate::time::timestamp::Timestamp;

    const HARDCORE: GameMode = GameMode::new(GameKind::Expansion, true);

    fn started(millis: i64) -> Collection {
        Collection::start(Timestamp::from_millis(millis))
    }

    #[tag(unit)]
    #[test]
    fn a_mode_without_a_collection_is_not_started() {
        let store = FakeCollectionStore::default();
        assert_eq!(
            store.load(GameMode::default()),
            LoadedCollection::NotStarted
        );
        assert_eq!(store.collection(GameMode::default()), None);
        assert_eq!(store.writes(), 0);
        assert_eq!(store.loads(), 1);
    }

    #[tag(unit)]
    #[test]
    fn a_collection_given_or_saved_is_read_back_for_its_mode_only() {
        let store = FakeCollectionStore::default().with_collection(HARDCORE, started(1));
        assert_eq!(store.load(HARDCORE), LoadedCollection::Started(started(1)));
        store.save(GameMode::default(), &started(2)).expect("saved");
        assert_eq!(store.collection(GameMode::default()), Some(started(2)));
        assert_eq!(store.collection(HARDCORE), Some(started(1)));
        assert_eq!(store.writes(), 1);
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_collection_gives_its_reason() {
        let store = FakeCollectionStore::default()
            .with_collection(HARDCORE, started(1))
            .unreadable(HARDCORE, "bad json");
        assert_eq!(
            store.load(HARDCORE),
            LoadedCollection::Unreadable {
                reason: "bad json".to_owned(),
            }
        );
        assert_eq!(
            store.load(GameMode::default()),
            LoadedCollection::NotStarted
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unwritable_store_refuses_to_save() {
        let store = FakeCollectionStore::default().unwritable();
        let error = store.save(HARDCORE, &started(1)).expect_err("refused");
        assert_eq!(error.to_string(), "disk full");
        assert_eq!(store.collection(HARDCORE), None);
        assert_eq!(store.writes(), 0);
        store.make_writable();
        store.save(HARDCORE, &started(1)).expect("saved");
        assert_eq!(store.collection(HARDCORE), Some(started(1)));
    }

    #[tag(unit)]
    #[test]
    fn a_copy_given_or_saved_is_read_back_from_its_file_only() {
        let store = FakeCollectionStore::default().with_copy("a/collection.json", started(1));
        let a = Path::new("a/collection.json");
        let b = Path::new("b/collection.json");
        assert_eq!(store.load_copy(a), LoadedCollection::Started(started(1)));
        assert_eq!(store.load_copy(b), LoadedCollection::NotStarted);
        assert_eq!(store.save_copy(b, &started(2)).expect("saved"), COPY_SIZE);
        assert_eq!(store.copy("b/collection.json"), Some(started(2)));
        assert_eq!(store.copy("c/collection.json"), None);
        assert_eq!(
            store.copy_files(),
            [
                PathBuf::from("a/collection.json"),
                PathBuf::from("b/collection.json")
            ]
        );
        // the copies are not the collections of the modes
        assert_eq!(store.writes(), 0);
        assert_eq!(store.collection(HARDCORE), None);
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_copy_gives_its_reason_until_it_is_written_again() {
        let store = FakeCollectionStore::default().unreadable_copy("a/collection.json", "bad");
        let a = Path::new("a/collection.json");
        assert_eq!(
            store.load_copy(a),
            LoadedCollection::Unreadable {
                reason: "bad".to_owned()
            }
        );
        store.save_copy(a, &started(1)).expect("saved");
        assert_eq!(store.load_copy(a), LoadedCollection::Started(started(1)));
    }

    #[tag(unit)]
    #[test]
    fn copies_that_cannot_be_written_are_refused() {
        let store = FakeCollectionStore::default().unwritable_copies();
        let error = store
            .save_copy(Path::new("a/collection.json"), &started(1))
            .expect_err("refused");
        assert_eq!(error.to_string(), "backup disk full");
        assert_eq!(store.copy_files(), Vec::<PathBuf>::new());
    }

    fn trophy(millis: i64) -> Trophy {
        Trophy::restore(
            Timestamp::from_millis(millis),
            Timestamp::from_millis(millis + 1),
            BTreeMap::new(),
        )
    }

    fn dated(millis: i64) -> DatedCollection {
        DatedCollection::start(
            Timestamp::from_millis(millis),
            StartSnapshot::new([], RuneCounts::default()),
        )
    }

    #[tag(unit)]
    #[test]
    fn copies_of_dated_collections_and_trophies_are_read_back_from_their_file_only() {
        let store = FakeCollectionStore::default()
            .with_dated_copy("a/collection-dated.json", dated(1))
            .with_trophies_copy("a/collection-trophies.json", vec![trophy(1)]);
        let dated_a = Path::new("a/collection-dated.json");
        let dated_b = Path::new("b/collection-dated.json");
        let trophies_a = Path::new("a/collection-trophies.json");
        let trophies_b = Path::new("b/collection-trophies.json");
        assert_eq!(
            store.load_dated_copy(dated_a),
            LoadedDatedCollection::Kept(dated(1))
        );
        assert_eq!(
            store.load_dated_copy(dated_b),
            LoadedDatedCollection::Absent
        );
        assert_eq!(store.load_trophies_copy(trophies_a), Ok(vec![trophy(1)]));
        assert_eq!(store.load_trophies_copy(trophies_b), Ok(vec![]));
        assert_eq!(
            store.save_dated_copy(dated_b, &dated(2)).expect("saved"),
            COPY_SIZE
        );
        assert_eq!(
            store
                .save_trophies_copy(trophies_b, &[trophy(2)])
                .expect("saved"),
            COPY_SIZE
        );
        assert_eq!(store.dated_copy("b/collection-dated.json"), Some(dated(2)));
        assert_eq!(
            store.trophies_copy("b/collection-trophies.json"),
            Some(vec![trophy(2)])
        );
        assert_eq!(store.dated_copy("c/collection-dated.json"), None);
        assert_eq!(store.trophies_copy("c/collection-trophies.json"), None);
        assert_eq!(store.copy_files().len(), 4);
    }

    #[tag(unit)]
    #[test]
    fn unreadable_copies_of_dated_collections_and_trophies_give_their_reason_until_written() {
        let dated_a = Path::new("a/collection-dated.json");
        let trophies_a = Path::new("a/collection-trophies.json");
        let store = FakeCollectionStore::default()
            .unreadable_copy("a/collection-dated.json", "bad")
            .unreadable_copy("a/collection-trophies.json", "worse");
        assert_eq!(
            store.load_dated_copy(dated_a),
            LoadedDatedCollection::Unreadable {
                reason: "bad".to_owned()
            }
        );
        assert_eq!(
            store.load_trophies_copy(trophies_a),
            Err("worse".to_owned())
        );
        store.save_dated_copy(dated_a, &dated(1)).expect("saved");
        store
            .save_trophies_copy(trophies_a, &[trophy(1)])
            .expect("saved");
        assert_eq!(
            store.load_dated_copy(dated_a),
            LoadedDatedCollection::Kept(dated(1))
        );
        assert_eq!(store.load_trophies_copy(trophies_a), Ok(vec![trophy(1)]));
        let unwritable = FakeCollectionStore::default().unwritable_copies();
        assert!(unwritable.save_dated_copy(dated_a, &dated(1)).is_err());
        assert!(unwritable.save_trophies_copy(trophies_a, &[]).is_err());
        assert_eq!(unwritable.copy_files(), Vec::<PathBuf>::new());
    }

    #[tag(unit)]
    #[test]
    fn a_collection_held_or_unreadable_is_set_aside_and_a_missing_one_is_not() {
        let store = FakeCollectionStore::default()
            .with_collection(HARDCORE, started(1))
            .unreadable(GameMode::default(), "bad");
        let (to, other_to) = (Path::new("set-aside/a.json"), Path::new("set-aside/b.json"));
        assert!(store.set_aside(HARDCORE, to).expect("set aside"));
        assert!(
            store
                .set_aside(GameMode::default(), other_to)
                .expect("set aside")
        );
        let other = GameMode::new(GameKind::Warlock, true);
        assert!(!store.set_aside(other, to).expect("nothing"));
        // a file already noted exists, whatever the mode
        let error = store
            .set_aside(GameMode::default(), to)
            .expect_err("exists");
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            store.set_aside_files(),
            [
                (HARDCORE, PathBuf::from("set-aside/a.json")),
                (GameMode::default(), PathBuf::from("set-aside/b.json"))
            ]
        );
        let refusing = FakeCollectionStore::default().refusing_set_aside();
        let error = refusing.set_aside(HARDCORE, to).expect_err("refused");
        assert_eq!(error.to_string(), "data disk full");
    }

    #[tag(unit)]
    #[test]
    fn a_work_is_done_once_when_the_next_collection_is_set_aside_before_it_is() {
        let store = FakeCollectionStore::default().with_collection(HARDCORE, started(1));
        let during = store.clone();
        store.during_next_set_aside(move || {
            // the store is free, and nothing is set aside yet
            assert_eq!(during.set_aside_files(), []);
        });
        assert!(
            store
                .set_aside(HARDCORE, Path::new("a.json"))
                .expect("set aside")
        );
        assert!(
            store
                .set_aside(HARDCORE, Path::new("b.json"))
                .expect("set aside")
        );
        assert_eq!(store.set_aside_files().len(), 2);
    }
}
