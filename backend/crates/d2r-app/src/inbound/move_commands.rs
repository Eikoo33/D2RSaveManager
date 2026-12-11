//! The commands of the item move (`MoveService`), over the saves folder of the settings: a
//! move previewed, a move executed.

use crate::item_move::item_id::ItemId;
use crate::item_move::move_service::{Destination, ItemMoveError, MovePreview};

/// The item move, as its inbound adapters command it.
pub trait MoveCommands {
    /// Whether `item` can move to `destination`, and with which warnings; nothing is written.
    fn preview_move(
        &self,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError>;

    /// Moves `item`, seen with the hash `item_hash`, to `destination`, once no other write of
    /// the saves runs; the library is invalidated once the saves were rewritten.
    fn execute_move(
        &self,
        item: &ItemId,
        item_hash: u64,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError>;
}
