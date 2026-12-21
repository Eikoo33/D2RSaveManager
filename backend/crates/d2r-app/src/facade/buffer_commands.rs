//! The buffer commands of the facade: an item added to the move buffer or removed from it,
//! the buffer listed and cleared.

use d2r_core::move_buffer::ItemReference;

use crate::inbound::BufferCommands;
use crate::item_move::buffer::{BufferError, BufferListing, ScannedItem};
use crate::item_move::item_key::ItemKey;

use super::{AppFacade, Ports};

impl<P: Ports> BufferCommands for AppFacade<P> {
    fn add_to_buffer(&self, item: &ItemKey) -> Result<ItemReference, BufferError> {
        self.with_buffer(|buffer, settings, snapshot| {
            let scanned =
                ScannedItem::of(&snapshot.item_keys, item).ok_or(BufferError::NoSuchItem)?;
            buffer.add_item(&scanned, settings.item_language)
        })
    }

    fn list_buffer(&self) -> BufferListing {
        self.with_buffer(|buffer, settings, snapshot| {
            buffer.list(settings.item_language, &snapshot.item_keys)
        })
    }

    fn remove_from_buffer(&self, reference: &ItemReference) -> Result<(), BufferError> {
        self.with_buffer(|buffer, _, _| buffer.remove(reference))
    }

    fn clear_buffer(&self) -> Result<(), BufferError> {
        self.with_buffer(|buffer, _, _| buffer.clear())
    }
}
