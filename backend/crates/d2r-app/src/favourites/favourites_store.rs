//! Port to the favourite lists of the data folder (one file per list); the adapter lives in
//! `d2r-infra`.

use std::io;

use crate::favourites::favourite_list::FavouriteList;

/// A file of a list that cannot be read: it is skipped, never deleted, and its name stays
/// taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadableList {
    /// Name of the file (for the logs).
    pub file: String,
    /// Name of the list the file stands for (the file name without its extension).
    pub name: String,
    /// Why it cannot be read (for the logs).
    pub reason: String,
}

/// The lists read, and the files that could not be read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoadedLists {
    /// The lists read, in no given order.
    pub lists: Vec<FavouriteList>,
    /// The files that could not be read.
    pub unreadable: Vec<UnreadableList>,
}

/// Reading and writing of the favourite lists, one list at a time.
pub trait FavouritesStore {
    /// Every list kept (none when there is no list yet), and the files that cannot be read;
    /// why the lists cannot be listed at all otherwise (for the logs).
    fn load(&self) -> Result<LoadedLists, String>;

    /// Writes `list`, creating it or replacing the list of the same name, regardless of case.
    fn save(&self, list: &FavouriteList) -> io::Result<()>;

    /// Renames the list `old_name` to the name of `list`, written as `list`; the new name may
    /// differ from the old one by its case only, and then takes its case.
    fn rename(&self, old_name: &str, list: &FavouriteList) -> io::Result<()>;

    /// Deletes the list `name`.
    fn delete(&self, name: &str) -> io::Result<()>;
}
