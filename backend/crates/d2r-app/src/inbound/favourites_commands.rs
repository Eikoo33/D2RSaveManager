//! The commands of the favourite lists (`FavouritesService`), seen through the last scan of
//! the saves folder of the settings: the lists read, a list created, renamed or deleted, an
//! item added or removed; each one answers every list.

use crate::favourites::favourites_service::FavouritesError;
use crate::item_move::item_key::ItemKey;
use crate::models::favourites::FavouritesView;

/// The favourite lists, as their inbound adapters command them.
pub trait FavouritesCommands {
    /// Every list that can be read, sorted by name regardless of case, each entry with its
    /// copies in the last scan.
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
    /// describes it (in the language of the items of the settings), then answers every list;
    /// refused if the key names no item of the scan, or if the item is compact or hidden by
    /// the settings.
    fn add_favourite(&self, list: &str, item: &ItemKey) -> Result<FavouritesView, FavouritesError>;

    /// Removes the item of game identifier `id` from the list `list`, then answers every
    /// list.
    fn remove_favourite(&self, list: &str, id: &str) -> Result<FavouritesView, FavouritesError>;
}
