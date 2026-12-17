//! The commands of the move buffer (`BufferService`), over the saves folder of the settings:
//! an item added, the references listed, one removed, the buffer emptied.

use d2r_core::move_buffer::ItemReference;

use crate::item_move::buffer::{BufferError, BufferListing};
use crate::item_move::item_key::ItemKey;

/// The move buffer, as its inbound adapters command it.
pub trait BufferCommands {
    /// Adds the item named `item` by the API, named in the language of the items of the
    /// settings; refused if the key names no item of the saves scanned (`NoSuchItem`), if the
    /// item found at its number no longer has the game identifier the scan saw on it (the
    /// save changed since the scan: `ItemChanged`), or if the move would not take it from
    /// where it lies; allowed while the game runs, since it writes no save.
    fn add_to_buffer(&self, item: &ItemKey) -> Result<ItemReference, BufferError>;

    /// The references of the buffer, each one looked for again in the saves (a reference
    /// whose item is missing or modified is removed).
    fn list_buffer(&self) -> BufferListing;

    /// Removes `reference` from the buffer.
    fn remove_from_buffer(&self, reference: &ItemReference) -> Result<(), BufferError>;

    /// Empties the buffer.
    fn clear_buffer(&self) -> Result<(), BufferError>;
}
