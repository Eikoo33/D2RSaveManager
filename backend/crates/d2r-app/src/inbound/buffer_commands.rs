//! The commands of the move buffer (`BufferService`), over the saves folder of the settings:
//! an item added, the references listed, one removed, the buffer emptied.

use d2r_core::move_buffer::ItemReference;

use crate::item_move::buffer::{BufferError, BufferListing, ItemAddress};

/// The move buffer, as its inbound adapters command it.
pub trait BufferCommands {
    /// Adds the item at `address`, named in the language of the items of the settings;
    /// allowed while the game runs, since it writes no save.
    fn add_to_buffer(&self, address: &ItemAddress) -> Result<ItemReference, BufferError>;

    /// The references of the buffer, each one looked for again in the saves (a reference
    /// whose item is missing or modified is removed).
    fn list_buffer(&self) -> BufferListing;

    /// Removes `reference` from the buffer.
    fn remove_from_buffer(&self, reference: &ItemReference) -> Result<(), BufferError>;

    /// Empties the buffer.
    fn clear_buffer(&self) -> Result<(), BufferError>;
}
