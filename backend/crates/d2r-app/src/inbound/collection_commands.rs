//! The commands of the collections (`CollectionService`), on the collection of the mode shown
//! by the last scan of the saves folder of the settings: the collection read, started, its
//! novelties counted and cleared once seen.

use d2r_core::game_mode::GameMode;

use crate::collection::collection_service::{CollectionError, CollectionStart, StartChoice};
use crate::models::collection::CollectionView;

/// The collections, as their inbound adapters command them.
pub trait CollectionCommands {
    /// The collection of the mode shown, as the Collection tab shows it with the items of the
    /// last scan. Records nothing.
    fn collection(&self) -> CollectionView;

    /// Starts the collection of the mode shown, as `choice` says: empty, or taken over from
    /// the Chronicle and the items of the last scan; refused when it is already started or
    /// kept but unreadable, or when it cannot be written.
    fn start_collection(&self, choice: StartChoice) -> Result<CollectionStart, CollectionError>;

    /// The user has seen the collection of the mode shown: none of its finds is a novelty any
    /// more. Returns how many were, 0 when it is not started.
    fn mark_collection_seen(&self) -> Result<usize, CollectionError>;

    /// Number of novelties of the collection of `mode`, 0 when it is not started: read from
    /// memory once the collection was read.
    fn collection_novelties(&self, mode: GameMode) -> usize;
}
