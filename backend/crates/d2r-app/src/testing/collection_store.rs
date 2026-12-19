//! Hand-written store of the collections for the tests: the collection of each game mode held
//! in memory, a collection that cannot be read or written on demand, and the number of reads
//! and writes.

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard};

use d2r_core::game_mode::GameMode;

use crate::collection::collection_store::{CollectionStore, LoadedCollection};
use crate::collection::mode_collection::Collection;

/// What the fake store holds.
#[derive(Default)]
struct State {
    collections: HashMap<GameMode, Collection>,
    unreadable: HashMap<GameMode, String>,
    unwritable: bool,
    loads: usize,
    writes: usize,
}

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

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::{GameKind, GameMode};

    use super::FakeCollectionStore;
    use crate::collection::collection_store::{CollectionStore, LoadedCollection};
    use crate::collection::mode_collection::Collection;
    use crate::time::timestamp::Timestamp;

    const HARDCORE: GameMode = GameMode::new(GameKind::Expansion, true);

    fn started(millis: i64) -> Collection {
        Collection::start(Timestamp::from_millis(millis))
    }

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

    #[test]
    fn a_collection_given_or_saved_is_read_back_for_its_mode_only() {
        let store = FakeCollectionStore::default().with_collection(HARDCORE, started(1));
        assert_eq!(store.load(HARDCORE), LoadedCollection::Started(started(1)));
        store.save(GameMode::default(), &started(2)).expect("saved");
        assert_eq!(store.collection(GameMode::default()), Some(started(2)));
        assert_eq!(store.collection(HARDCORE), Some(started(1)));
        assert_eq!(store.writes(), 1);
    }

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
}
