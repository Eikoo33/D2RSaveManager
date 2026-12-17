//! Hand-written store of the favourite lists for the tests: the lists held in memory, in the
//! order they were given or created, files that cannot be read, a folder that cannot be listed
//! or written on demand, and the number of writes.

use std::io;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::favourites::favourite_list::{FavouriteList, same_name};
use crate::favourites::favourites_store::{FavouritesStore, LoadedLists, UnreadableList};

/// What the fake store holds.
#[derive(Default)]
struct State {
    loaded: LoadedLists,
    unlistable: Option<String>,
    unwritable: bool,
    writes: usize,
}

/// Lists in memory; its clones share them.
#[derive(Clone, Default)]
pub struct FakeFavouritesStore(Arc<Mutex<State>>);

impl FakeFavouritesStore {
    /// A store holding `lists`, in this order.
    pub fn with_lists(self, lists: Vec<FavouriteList>) -> Self {
        self.state().loaded.lists = lists;
        self
    }

    /// A store with a file `file`, standing for the list `name`, that cannot be read for
    /// `reason`.
    pub fn with_unreadable(self, file: &str, name: &str, reason: &str) -> Self {
        self.state().loaded.unreadable.push(UnreadableList {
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

    /// The lists held, in their order.
    pub fn lists(&self) -> Vec<FavouriteList> {
        self.state().loaded.lists.clone()
    }

    /// Number of successful writes (save, rename, delete).
    pub fn writes(&self) -> usize {
        self.state().writes
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("favourites store")
    }

    /// Runs `write` on the lists held, unless the store is unwritable.
    fn write(&self, write: impl FnOnce(&mut Vec<FavouriteList>)) -> io::Result<()> {
        let mut state = self.state();
        if state.unwritable {
            return Err(io::Error::other("disk full"));
        }
        write(&mut state.loaded.lists);
        state.writes += 1;
        Ok(())
    }
}

/// Position of the list `name` in `lists`, regardless of case.
fn position(lists: &[FavouriteList], name: &str) -> Option<usize> {
    lists.iter().position(|list| same_name(&list.name, name))
}

impl FavouritesStore for FakeFavouritesStore {
    fn load(&self) -> Result<LoadedLists, String> {
        let state = self.state();
        match &state.unlistable {
            Some(reason) => Err(reason.clone()),
            None => Ok(state.loaded.clone()),
        }
    }

    fn save(&self, list: &FavouriteList) -> io::Result<()> {
        self.write(|lists| match position(lists, &list.name) {
            Some(index) => lists[index] = list.clone(),
            None => lists.push(list.clone()),
        })
    }

    fn rename(&self, old_name: &str, list: &FavouriteList) -> io::Result<()> {
        self.write(|lists| {
            let index = position(lists, old_name).expect("the list to rename");
            lists[index] = list.clone();
        })
    }

    fn delete(&self, name: &str) -> io::Result<()> {
        self.write(|lists| {
            let index = position(lists, name).expect("the list to delete");
            lists.remove(index);
        })
    }
}
