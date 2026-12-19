//! Port to the collections of the data folder, one per game mode; the adapter lives in
//! `d2r-infra`.

use std::io;

use d2r_core::game_mode::GameMode;

use crate::collection::mode_collection::Collection;

/// The collection of a game mode, as the store holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadedCollection {
    /// The user has not started the collection of this mode.
    NotStarted,
    /// The collection, started (possibly with nothing found yet).
    Started(Collection),
    /// The collection is kept but cannot be read; never overwritten silently.
    Unreadable {
        /// Why it cannot be read (for the logs).
        reason: String,
    },
}

/// Reading and writing of the collections. Each game mode has its own: writing the collection
/// of `mode` never touches that of another mode.
pub trait CollectionStore {
    /// The collection of `mode`.
    fn load(&self, mode: GameMode) -> LoadedCollection;

    /// Writes `collection` as the collection of `mode`, replacing the one kept.
    fn save(&self, mode: GameMode, collection: &Collection) -> io::Result<()>;
}
