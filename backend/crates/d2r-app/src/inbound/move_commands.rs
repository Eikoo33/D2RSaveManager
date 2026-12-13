//! The commands of the item move (`MoveService`), over the saves folder of the settings: a
//! move previewed, a move executed.

use crate::item_move::item_id::{ItemId, OwnerId};
use crate::item_move::move_service::{
    Destination, ItemMoveError, MovePreview, SeriesMove, SeriesPreview,
};

/// The item move, as its inbound adapters command it.
pub trait MoveCommands {
    /// Whether `item` can move to `destination`, and with which warnings; nothing is written.
    fn preview_move(
        &self,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError>;

    /// Whether each move of `moves` to the save of `owner` is possible, and with which
    /// warnings, each accepted move placed after the previous ones; nothing is written.
    fn preview_move_series(
        &self,
        owner: &OwnerId,
        moves: &[SeriesMove],
    ) -> Result<SeriesPreview, ItemMoveError>;

    /// Moves `item`, seen with the hash `item_hash`, to `destination`, once no other write of
    /// the saves runs; the library is invalidated once the saves were rewritten.
    fn execute_move(
        &self,
        item: &ItemId,
        item_hash: u64,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError>;
}
