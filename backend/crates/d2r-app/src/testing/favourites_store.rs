//! Hand-written store of the favourite lists for the tests: the lists of each game mode held in
//! memory, in the order they were given or created, files that cannot be read, a folder that
//! cannot be listed or written on demand, and the number of writes.

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard};

use d2r_core::game_mode::GameMode;

use crate::favourites::favourite_list::{FavouriteList, same_name};
use crate::favourites::favourites_store::{FavouritesStore, LoadedLists, UnreadableList};

/// What the fake store holds.
#[derive(Default)]
struct State {
    loaded: HashMap<GameMode, LoadedLists>,
    unlistable: Option<String>,
    unwritable: bool,
    writes: usize,
}

/// Lists in memory; its clones share them.
#[derive(Clone, Default)]
pub struct FakeFavouritesStore(Arc<Mutex<State>>);

impl FakeFavouritesStore {
    /// A store holding `lists`, in this order, for the default mode (Reign of the Warlock,
    /// softcore).
    pub fn with_lists(self, lists: Vec<FavouriteList>) -> Self {
        self.with_lists_of(GameMode::default(), lists)
    }

    /// A store holding `lists`, in this order, for `mode`.
    pub fn with_lists_of(self, mode: GameMode, lists: Vec<FavouriteList>) -> Self {
        self.state().loaded.entry(mode).or_default().lists = lists;
        self
    }

    /// A store with a file `file` of the default mode, standing for the list `name`, that
    /// cannot be read for `reason`.
    pub fn with_unreadable(self, file: &str, name: &str, reason: &str) -> Self {
        self.state()
            .loaded
            .entry(GameMode::default())
            .or_default()
            .unreadable
            .push(UnreadableList {
                file: file.to_owned(),
                name: name.to_owned(),
                reason: reason.to_owned(),
            });
        self
    }

    /// A store whose lists cannot be listed, for `reason`.
    pub fn unlistable(self, reason: &str) -> Self {
        self.state().unlistable = Some(reason.to_owned());
        self
    }

    /// A store whose lists cannot be written.
    pub fn unwritable(self) -> Self {
        self.state().unwritable = true;
        self
    }

    /// The lists held for the default mode, in their order.
    pub fn lists(&self) -> Vec<FavouriteList> {
        self.lists_of(GameMode::default())
    }

    /// The lists held for `mode`, in their order.
    pub fn lists_of(&self, mode: GameMode) -> Vec<FavouriteList> {
        self.state()
            .loaded
            .get(&mode)
            .map(|loaded| loaded.lists.clone())
            .unwrap_or_default()
    }

    /// Number of successful writes (save, rename, delete).
    pub fn writes(&self) -> usize {
        self.state().writes
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("favourites store")
    }

    /// Runs `write` on the lists held for `mode`, unless the store is unwritable.
    fn write(&self, mode: GameMode, write: impl FnOnce(&mut Vec<FavouriteList>)) -> io::Result<()> {
        let mut state = self.state();
        if state.unwritable {
            return Err(io::Error::other("disk full"));
        }
        write(&mut state.loaded.entry(mode).or_default().lists);
        state.writes += 1;
        Ok(())
    }
}

/// Position of the list `name` in `lists`, regardless of case.
fn position(lists: &[FavouriteList], name: &str) -> Option<usize> {
    lists.iter().position(|list| same_name(&list.name, name))
}

impl FavouritesStore for FakeFavouritesStore {
    fn load(&self, mode: GameMode) -> Result<LoadedLists, String> {
        let state = self.state();
        match &state.unlistable {
            Some(reason) => Err(reason.clone()),
            None => Ok(state.loaded.get(&mode).cloned().unwrap_or_default()),
        }
    }

    fn save(&self, mode: GameMode, list: &FavouriteList) -> io::Result<()> {
        self.write(mode, |lists| match position(lists, &list.name) {
            Some(index) => lists[index] = list.clone(),
            None => lists.push(list.clone()),
        })
    }

    fn rename(&self, mode: GameMode, old_name: &str, list: &FavouriteList) -> io::Result<()> {
        self.write(mode, |lists| {
            let index = position(lists, old_name).expect("the list to rename");
            lists[index] = list.clone();
        })
    }

    fn delete(&self, mode: GameMode, name: &str) -> io::Result<()> {
        self.write(mode, |lists| {
            let index = position(lists, name).expect("the list to delete");
            lists.remove(index);
        })
    }
}
