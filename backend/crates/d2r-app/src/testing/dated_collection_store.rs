//! Hand-written store of the dated collections and the trophies for the tests: held in memory
//! per game mode, a dated collection or trophies that cannot be read on demand, and writes or
//! deletions that fail on demand.

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use d2r_core::game_mode::GameMode;

use crate::collection::dated_collection::DatedCollection;
use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
use crate::collection::trophy::Trophy;

/// What the fake store holds.
#[derive(Default)]
struct State {
    dated: HashMap<GameMode, DatedCollection>,
    unreadable_dated: HashMap<GameMode, String>,
    trophies: HashMap<GameMode, Vec<Trophy>>,
    unreadable_trophies: HashMap<GameMode, String>,
    unwritable: bool,
    undeletable: bool,
    undeletable_modes: HashSet<GameMode>,
    set_aside: Vec<(GameMode, PathBuf)>,
    set_aside_refused: bool,
    writes: usize,
}

/// Dated collections and trophies in memory; its clones share them.
#[derive(Clone, Default)]
pub struct FakeDatedCollectionStore(Arc<Mutex<State>>);

impl FakeDatedCollectionStore {
    /// A store holding `dated` as the dated collection of `mode`.
    pub fn with_dated(self, mode: GameMode, dated: DatedCollection) -> Self {
        self.state().dated.insert(mode, dated);
        self
    }

    /// A store whose dated collection of `mode` cannot be read, for `reason`.
    pub fn unreadable_dated(self, mode: GameMode, reason: &str) -> Self {
        self.state()
            .unreadable_dated
            .insert(mode, reason.to_owned());
        self
    }

    /// A store holding `trophy` among the trophies of `mode`.
    pub fn with_trophy(self, mode: GameMode, trophy: Trophy) -> Self {
        add(self.state().trophies.entry(mode).or_default(), trophy);
        self
    }

    /// A store whose trophies of `mode` cannot be read, for `reason`.
    pub fn unreadable_trophies(self, mode: GameMode, reason: &str) -> Self {
        self.state()
            .unreadable_trophies
            .insert(mode, reason.to_owned());
        self
    }

    /// A store whose dated collections and trophies cannot be written.
    pub fn unwritable(self) -> Self {
        self.state().unwritable = true;
        self
    }

    /// The dated collections and the trophies can be written again.
    pub fn make_writable(&self) {
        self.state().unwritable = false;
    }

    /// Number of dated collections written.
    pub fn writes(&self) -> usize {
        self.state().writes
    }

    /// A store whose dated collections cannot be deleted.
    pub fn undeletable(self) -> Self {
        self.state().undeletable = true;
        self
    }

    /// A store whose dated collection of `mode` cannot be deleted.
    pub fn undeletable_for(self, mode: GameMode) -> Self {
        self.state().undeletable_modes.insert(mode);
        self
    }

    /// The dated collections can be deleted again.
    pub fn make_deletable(&self) {
        self.state().undeletable = false;
    }

    /// A store that refuses to set a dated collection aside.
    pub fn refusing_set_aside(self) -> Self {
        self.state().set_aside_refused = true;
        self
    }

    /// Each dated collection set aside, with its mode and the file it was copied to.
    pub fn set_aside_files(&self) -> Vec<(GameMode, PathBuf)> {
        self.state().set_aside.clone()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("dated collection store")
    }
}

/// Adds `trophy` to `trophies`, sorted by start date, in place of one of the same start date.
fn add(trophies: &mut Vec<Trophy>, trophy: Trophy) {
    trophies.retain(|kept| kept.started_at() != trophy.started_at());
    trophies.push(trophy);
    trophies.sort_by_key(Trophy::started_at);
}

impl DatedCollectionStore for FakeDatedCollectionStore {
    fn load_dated(&self, mode: GameMode) -> LoadedDatedCollection {
        let state = self.state();
        if let Some(reason) = state.unreadable_dated.get(&mode) {
            return LoadedDatedCollection::Unreadable {
                reason: reason.clone(),
            };
        }
        match state.dated.get(&mode) {
            Some(dated) => LoadedDatedCollection::Kept(dated.clone()),
            None => LoadedDatedCollection::Absent,
        }
    }

    fn save_dated(&self, mode: GameMode, dated: &DatedCollection) -> io::Result<()> {
        let mut state = self.state();
        if state.unwritable {
            return Err(io::Error::other("disk full"));
        }
        state.writes += 1;
        state.unreadable_dated.remove(&mode);
        state.dated.insert(mode, dated.clone());
        Ok(())
    }

    fn delete_dated(&self, mode: GameMode) -> io::Result<bool> {
        let mut state = self.state();
        if state.undeletable || state.undeletable_modes.contains(&mode) {
            return Err(io::Error::other("file in use"));
        }
        let unreadable = state.unreadable_dated.remove(&mode).is_some();
        Ok(state.dated.remove(&mode).is_some() || unreadable)
    }

    fn set_aside_dated(&self, mode: GameMode, to: &Path) -> io::Result<bool> {
        let mut state = self.state();
        if state.set_aside_refused {
            return Err(io::Error::other("access denied"));
        }
        if !state.dated.contains_key(&mode) && !state.unreadable_dated.contains_key(&mode) {
            return Ok(false);
        }
        if state.set_aside.iter().any(|(_, file)| file == to) {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        state.set_aside.push((mode, to.to_path_buf()));
        Ok(true)
    }

    fn trophies(&self, mode: GameMode) -> Result<Vec<Trophy>, String> {
        let state = self.state();
        match state.unreadable_trophies.get(&mode) {
            Some(reason) => Err(reason.clone()),
            None => Ok(state.trophies.get(&mode).cloned().unwrap_or_default()),
        }
    }

    /// Replaces the trophies of `mode`, readable or not.
    fn save_trophies(&self, mode: GameMode, trophies: &[Trophy]) -> io::Result<()> {
        let mut state = self.state();
        if state.unwritable {
            return Err(io::Error::other("disk full"));
        }
        state.unreadable_trophies.remove(&mode);
        let mut kept = trophies.to_vec();
        kept.sort_by_key(Trophy::started_at);
        state.trophies.insert(mode, kept);
        Ok(())
    }

    fn add_trophy(&self, mode: GameMode, trophy: &Trophy) -> io::Result<()> {
        let mut state = self.state();
        if let Some(reason) = state.unreadable_trophies.get(&mode) {
            return Err(io::Error::other(format!(
                "the trophies cannot be read: {reason}"
            )));
        }
        if state.unwritable {
            return Err(io::Error::other("disk full"));
        }
        add(state.trophies.entry(mode).or_default(), trophy.clone());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::io;
    use std::path::Path;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    use super::FakeDatedCollectionStore;
    use crate::collection::dated_collection::DatedCollection;
    use crate::collection::dated_store::{DatedCollectionStore, LoadedDatedCollection};
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::collection::trophy::Trophy;
    use crate::time::timestamp::Timestamp;

    const HARDCORE: GameMode = GameMode::new(GameKind::Expansion, true);

    fn dated(millis: i64) -> DatedCollection {
        DatedCollection::start(
            Timestamp::from_millis(millis),
            StartSnapshot::new([], RuneCounts::default()),
        )
    }

    fn trophy(millis: i64) -> Trophy {
        Trophy::restore(
            Timestamp::from_millis(millis),
            Timestamp::from_millis(millis + 1),
            BTreeMap::new(),
        )
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_given_saved_or_deleted_is_read_back_for_its_mode_only() {
        let store = FakeDatedCollectionStore::default().with_dated(HARDCORE, dated(1));
        let other = GameMode::default();
        assert_eq!(
            store.load_dated(HARDCORE),
            LoadedDatedCollection::Kept(dated(1))
        );
        assert_eq!(store.load_dated(other), LoadedDatedCollection::Absent);
        store.save_dated(other, &dated(2)).expect("saved");
        assert_eq!(
            store.load_dated(other),
            LoadedDatedCollection::Kept(dated(2))
        );
        assert!(store.delete_dated(HARDCORE).expect("deleted"));
        assert!(!store.delete_dated(HARDCORE).expect("nothing"));
        assert_eq!(store.load_dated(HARDCORE), LoadedDatedCollection::Absent);
        assert_eq!(
            store.load_dated(other),
            LoadedDatedCollection::Kept(dated(2))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_dated_collection_gives_its_reason_until_written_or_deleted() {
        let store = FakeDatedCollectionStore::default()
            .unreadable_dated(HARDCORE, "bad json")
            .unreadable_dated(GameMode::default(), "bad");
        assert_eq!(
            store.load_dated(HARDCORE),
            LoadedDatedCollection::Unreadable {
                reason: "bad json".to_owned()
            }
        );
        store.save_dated(HARDCORE, &dated(1)).expect("saved");
        assert_eq!(
            store.load_dated(HARDCORE),
            LoadedDatedCollection::Kept(dated(1))
        );
        assert!(store.delete_dated(GameMode::default()).expect("deleted"));
        assert_eq!(
            store.load_dated(GameMode::default()),
            LoadedDatedCollection::Absent
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unwritable_store_refuses_every_write_until_it_is_writable() {
        let store = FakeDatedCollectionStore::default().unwritable();
        let error = store.save_dated(HARDCORE, &dated(1)).expect_err("refused");
        assert_eq!(error.to_string(), "disk full");
        let error = store.add_trophy(HARDCORE, &trophy(1)).expect_err("refused");
        assert_eq!(error.to_string(), "disk full");
        let error = store
            .save_trophies(HARDCORE, &[trophy(1)])
            .expect_err("refused");
        assert_eq!(error.to_string(), "disk full");
        assert_eq!(store.load_dated(HARDCORE), LoadedDatedCollection::Absent);
        assert_eq!(store.trophies(HARDCORE), Ok(vec![]));
        assert_eq!(store.writes(), 0);
        store.make_writable();
        store.save_dated(HARDCORE, &dated(1)).expect("saved");
        assert_eq!(store.writes(), 1);
    }

    #[tag(unit)]
    #[test]
    fn an_undeletable_store_refuses_to_delete_until_it_is_deletable() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(HARDCORE, dated(1))
            .undeletable();
        let error = store.delete_dated(HARDCORE).expect_err("refused");
        assert_eq!(error.to_string(), "file in use");
        store.make_deletable();
        assert!(store.delete_dated(HARDCORE).expect("deleted"));
    }

    #[tag(unit)]
    #[test]
    fn a_store_undeletable_for_one_mode_deletes_the_others() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(HARDCORE, dated(1))
            .with_dated(GameMode::default(), dated(2))
            .undeletable_for(HARDCORE);
        let error = store.delete_dated(HARDCORE).expect_err("refused");
        assert_eq!(error.to_string(), "file in use");
        assert!(store.delete_dated(GameMode::default()).expect("deleted"));
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_readable_or_not_is_set_aside_unless_refused() {
        let store = FakeDatedCollectionStore::default()
            .with_dated(HARDCORE, dated(1))
            .unreadable_dated(GameMode::default(), "bad");
        let (to, other_to) = (Path::new("set-aside/a.json"), Path::new("set-aside/b.json"));
        assert!(store.set_aside_dated(HARDCORE, to).expect("set aside"));
        assert!(
            store
                .set_aside_dated(GameMode::default(), other_to)
                .expect("set aside")
        );
        let none = GameMode::new(GameKind::Warlock, true);
        assert!(!store.set_aside_dated(none, to).expect("nothing"));
        // a file already noted exists, whatever the mode
        let error = store
            .set_aside_dated(GameMode::default(), to)
            .expect_err("exists");
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            store.set_aside_files(),
            [
                (HARDCORE, to.to_path_buf()),
                (GameMode::default(), other_to.to_path_buf())
            ]
        );
        let refusing = store.refusing_set_aside();
        let error = refusing.set_aside_dated(HARDCORE, to).expect_err("refused");
        assert_eq!(error.to_string(), "access denied");
        assert_eq!(refusing.set_aside_files().len(), 2);
    }

    #[tag(unit)]
    #[test]
    fn trophies_are_sorted_by_start_date_once_each_for_their_mode_only() {
        let store = FakeDatedCollectionStore::default().with_trophy(HARDCORE, trophy(5));
        store.add_trophy(HARDCORE, &trophy(1)).expect("added");
        store.add_trophy(HARDCORE, &trophy(5)).expect("added again");
        assert_eq!(store.trophies(HARDCORE), Ok(vec![trophy(1), trophy(5)]));
        assert_eq!(store.trophies(GameMode::default()), Ok(vec![]));
    }

    #[tag(unit)]
    #[test]
    fn trophies_saved_replace_those_kept_even_unreadable_ones() {
        let store = FakeDatedCollectionStore::default()
            .with_trophy(HARDCORE, trophy(5))
            .unreadable_trophies(GameMode::default(), "bad");
        store
            .save_trophies(HARDCORE, &[trophy(9), trophy(1)])
            .expect("saved");
        assert_eq!(store.trophies(HARDCORE), Ok(vec![trophy(1), trophy(9)]));
        store
            .save_trophies(GameMode::default(), &[trophy(2)])
            .expect("saved");
        assert_eq!(store.trophies(GameMode::default()), Ok(vec![trophy(2)]));
    }

    #[tag(unit)]
    #[test]
    fn unreadable_trophies_give_their_reason_and_are_never_overwritten() {
        let store = FakeDatedCollectionStore::default().unreadable_trophies(HARDCORE, "bad");
        assert_eq!(store.trophies(HARDCORE), Err("bad".to_owned()));
        let error = store.add_trophy(HARDCORE, &trophy(1)).expect_err("refused");
        assert_eq!(error.to_string(), "the trophies cannot be read: bad");
        assert_eq!(store.trophies(HARDCORE), Err("bad".to_owned()));
    }
}
