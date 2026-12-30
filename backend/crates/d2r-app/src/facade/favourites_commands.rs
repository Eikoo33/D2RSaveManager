//! The favourites commands of the facade: the favourite lists of the mode shown, changed,
//! and their entries chosen put in the move buffer.

use crate::favourites::favourite_items::{entry, put_in_buffer, view};
use crate::favourites::favourites_service::{FavouritesError, FavouritesService};
use crate::favourites::favourites_view::{FavouritesBufferResult, FavouritesView};
use crate::inbound::FavouritesCommands;
use crate::item_move::buffer_view::BufferView;
use crate::scan::item_key::ItemKey;
use crate::scan::snapshot::Snapshot;

use super::{AppFacade, Ports};

impl<P: Ports> AppFacade<P> {
    /// The use cases of the favourite lists of the mode shown by `snapshot`, over their files.
    fn favourite_lists(&self, snapshot: &Snapshot) -> FavouritesService<'_> {
        FavouritesService {
            store: &*self.favourite_lists,
            mode: snapshot.game_mode,
            writing: &self.favourites_writing,
        }
    }

    /// The favourite lists of the mode shown by the snapshot of the settings, once `change`
    /// made on them (given that snapshot too), seen through that snapshot.
    fn changed_favourites(
        &self,
        change: impl FnOnce(&FavouritesService<'_>, &Snapshot) -> Result<(), FavouritesError>,
    ) -> Result<FavouritesView, FavouritesError> {
        let snapshot = self.snapshot_of(&self.settings.current());
        let lists = self.favourite_lists(&snapshot);
        change(&lists, &snapshot)?;
        Ok(view(lists.lists()?, &snapshot))
    }
}

impl<P: Ports> FavouritesCommands for AppFacade<P> {
    fn favourites(&self) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|_, _| Ok(()))
    }

    fn create_favourite_list(&self, name: &str) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, _| lists.create(name))
    }

    fn rename_favourite_list(
        &self,
        name: &str,
        new_name: &str,
    ) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, _| lists.rename(name, new_name))
    }

    fn delete_favourite_list(&self, name: &str) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, _| lists.delete(name))
    }

    /// The list is looked up before the item. The item is kept as the snapshot of the settings
    /// describes it, and the lists answered are seen through that same snapshot.
    fn add_favourite(
        &self,
        list: &str,
        item: &ItemKey,
        position: Option<usize>,
    ) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, snapshot| {
            lists.add(list, position, &|| entry(snapshot, item))
        })
    }

    fn remove_favourite(&self, list: &str, id: &str) -> Result<FavouritesView, FavouritesError> {
        self.changed_favourites(|lists, _| lists.remove(list, id))
    }

    fn put_favourites_in_buffer(
        &self,
        list: &str,
        entry_ids: &[String],
    ) -> Result<FavouritesBufferResult, FavouritesError> {
        self.with_buffer(|buffer, settings, snapshot| {
            let favourites = view(self.favourite_lists(snapshot).lists()?, snapshot);
            let names = put_in_buffer(
                &favourites,
                list,
                entry_ids,
                &snapshot.item_keys,
                &|items| buffer.add_items(items, settings.item_language),
            )?;
            let listing = buffer.list(settings.item_language, &snapshot.item_keys);
            Ok(FavouritesBufferResult {
                favourites,
                buffer: BufferView::of(&listing, settings.language),
                names,
            })
        })
    }
}
