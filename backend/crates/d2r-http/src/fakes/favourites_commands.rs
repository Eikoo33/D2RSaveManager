//! The favourite lists of the fake application: the commands received, the refusal and the
//! answers set by the tests.

use std::sync::Mutex;

use d2r_app::favourites::favourites_service::FavouritesError;
use d2r_app::favourites::favourites_view::{
    BufferedFavourites, FavouritesBufferResult, FavouritesView,
};
use d2r_app::inbound::FavouritesCommands;
use d2r_app::item_move::buffer_view::BufferView;
use d2r_app::scan::item_key::ItemKey;

use super::FakeApp;

/// A command of the favourite lists received by the fake application.
#[derive(Debug, PartialEq)]
pub(crate) enum FavouritesCommand {
    List,
    Create(String),
    Rename {
        name: String,
        new_name: String,
    },
    Delete(String),
    Add {
        list: String,
        item: ItemKey,
        position: Option<usize>,
    },
    Remove {
        list: String,
        id: String,
    },
    PutInBuffer {
        list: String,
        entry_ids: Vec<String>,
    },
}

/// The answers of the favourite lists, and the commands they received.
pub(crate) struct FakeFavourites {
    /// Refusal of the next command, none for a success.
    pub refusal: Mutex<Option<FavouritesError>>,
    /// What each command answers: every list.
    pub view: FavouritesView,
    /// What the entries of a list put in the buffer answer.
    pub buffered: FavouritesBufferResult,
    /// Each command received.
    pub received: Mutex<Vec<FavouritesCommand>>,
}

impl Default for FakeFavourites {
    /// No list, an empty buffer.
    fn default() -> Self {
        FakeFavourites {
            refusal: Mutex::default(),
            view: FavouritesView { lists: Vec::new() },
            buffered: FavouritesBufferResult {
                favourites: FavouritesView { lists: Vec::new() },
                buffer: BufferView {
                    entries: Vec::new(),
                    removed: Vec::new(),
                    unverified: Vec::new(),
                },
                names: BufferedFavourites::default(),
            },
            received: Mutex::default(),
        }
    }
}

impl FakeFavourites {
    /// Records `command`, then answers `answer` unless a refusal was set.
    fn command<T: Clone>(
        &self,
        command: FavouritesCommand,
        answer: &T,
    ) -> Result<T, FavouritesError> {
        self.received.lock().unwrap().push(command);
        self.refusal
            .lock()
            .unwrap()
            .take()
            .map_or_else(|| Ok(answer.clone()), Err)
    }
}

impl FavouritesCommands for FakeApp {
    fn favourites(&self) -> Result<FavouritesView, FavouritesError> {
        let favourites = &self.favourites;
        favourites.command(FavouritesCommand::List, &favourites.view)
    }

    fn create_favourite_list(&self, name: &str) -> Result<FavouritesView, FavouritesError> {
        let favourites = &self.favourites;
        favourites.command(FavouritesCommand::Create(name.to_owned()), &favourites.view)
    }

    fn rename_favourite_list(
        &self,
        name: &str,
        new_name: &str,
    ) -> Result<FavouritesView, FavouritesError> {
        let command = FavouritesCommand::Rename {
            name: name.to_owned(),
            new_name: new_name.to_owned(),
        };
        self.favourites.command(command, &self.favourites.view)
    }

    fn delete_favourite_list(&self, name: &str) -> Result<FavouritesView, FavouritesError> {
        let favourites = &self.favourites;
        favourites.command(FavouritesCommand::Delete(name.to_owned()), &favourites.view)
    }

    fn add_favourite(
        &self,
        list: &str,
        item: &ItemKey,
        position: Option<usize>,
    ) -> Result<FavouritesView, FavouritesError> {
        let command = FavouritesCommand::Add {
            list: list.to_owned(),
            item: item.clone(),
            position,
        };
        self.favourites.command(command, &self.favourites.view)
    }

    fn remove_favourite(&self, list: &str, id: &str) -> Result<FavouritesView, FavouritesError> {
        let command = FavouritesCommand::Remove {
            list: list.to_owned(),
            id: id.to_owned(),
        };
        self.favourites.command(command, &self.favourites.view)
    }

    fn put_favourites_in_buffer(
        &self,
        list: &str,
        entry_ids: &[String],
    ) -> Result<FavouritesBufferResult, FavouritesError> {
        let command = FavouritesCommand::PutInBuffer {
            list: list.to_owned(),
            entry_ids: entry_ids.to_vec(),
        };
        self.favourites.command(command, &self.favourites.buffered)
    }
}
