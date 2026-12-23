//! The commands of the favourite lists (`FavouritesService`), seen through the last scan of
//! the saves folder of the settings: the lists read, a list created, renamed or deleted, an
//! item added or removed, each one answering every list; a list put in the move buffer.

use crate::favourites::favourites_service::FavouritesError;
use crate::favourites::favourites_view::{FavouritesBufferResult, FavouritesView};
use crate::scan::item_key::ItemKey;

/// The favourite lists, as their inbound adapters command them.
pub trait FavouritesCommands {
    /// Every list that can be read, sorted by name regardless of case, each entry with its
    /// copies in the last scan and taken from the first of them (as each scan writes it).
    fn favourites(&self) -> Result<FavouritesView, FavouritesError>;

    /// Creates the empty list `name`, then answers every list.
    fn create_favourite_list(&self, name: &str) -> Result<FavouritesView, FavouritesError>;

    /// Renames the list `name` to `new_name`, then answers every list.
    fn rename_favourite_list(
        &self,
        name: &str,
        new_name: &str,
    ) -> Result<FavouritesView, FavouritesError>;

    /// Deletes the list `name`, then answers every list.
    fn delete_favourite_list(&self, name: &str) -> Result<FavouritesView, FavouritesError>;

    /// Adds the item named `item` by the API to the list `list`, kept as the last scan
    /// describes it (in the language of the items of the settings), then answers every list.
    /// It is added at `position` (its index in the list once added), or at the end without one
    /// or beyond the end; an item already in the list changes nothing. Refused if the key names
    /// no item of the scan, or if the item is compact or hidden by the settings.
    fn add_favourite(
        &self,
        list: &str,
        item: &ItemKey,
        position: Option<usize>,
    ) -> Result<FavouritesView, FavouritesError>;

    /// Removes the item of game identifier `id` from the list `list`, then answers every
    /// list.
    fn remove_favourite(&self, list: &str, id: &str) -> Result<FavouritesView, FavouritesError>;

    /// Puts the items of the list `list` in the move buffer, after those it holds: of each
    /// entry, the first of its copies in the last scan, named in the language of the items of
    /// the settings; then answers every list (unchanged), the buffer labelled in the interface
    /// language, and the names of the entries by outcome. Allowed while the game runs, since
    /// it writes no save.
    fn put_favourites_in_buffer(
        &self,
        list: &str,
    ) -> Result<FavouritesBufferResult, FavouritesError>;
}
