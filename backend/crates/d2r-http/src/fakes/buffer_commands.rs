//! The move buffer of the fake application: the commands received, the refusal and the
//! listing set by the tests.

use std::sync::Mutex;

use d2r_app::inbound::BufferCommands;
use d2r_app::item_move::buffer::{BufferError, BufferListing};
use d2r_app::item_move::item_id::ItemId;
use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};

use super::FakeApp;

/// A command of the buffer received by the fake application.
#[derive(Debug, PartialEq)]
pub(crate) enum BufferCommand {
    Add(ItemId),
    List,
    Remove(ItemReference),
    Clear,
}

/// The answers of the buffer, and the commands it received.
#[derive(Default)]
pub(crate) struct FakeBuffer {
    /// Refusal of the next add, removal or clearing, none for a success.
    pub refusal: Mutex<Option<BufferError>>,
    /// What each listing answers.
    pub listing: BufferListing,
    /// Each command received.
    pub received: Mutex<Vec<BufferCommand>>,
}

impl FakeBuffer {
    /// Records `command`, then answers the refusal set by the test, if any.
    fn command(&self, command: BufferCommand) -> Result<(), BufferError> {
        self.received.lock().unwrap().push(command);
        self.refusal.lock().unwrap().take().map_or(Ok(()), Err)
    }
}

impl BufferCommands for FakeApp {
    fn add_to_buffer(&self, item: &ItemId) -> Result<ItemReference, BufferError> {
        self.buffer.command(BufferCommand::Add(item.clone()))?;
        Ok(ItemReference {
            file: SaveFile {
                folder: item.owner.folder.clone(),
                name: item.owner.name.clone(),
            },
            place: ItemPlace {
                list: ItemList::Character,
                byte_range: 0..0,
            },
            identifier: None,
            hash: 0,
            name: String::new(),
        })
    }

    fn list_buffer(&self) -> BufferListing {
        self.buffer
            .received
            .lock()
            .unwrap()
            .push(BufferCommand::List);
        self.buffer.listing.clone()
    }

    fn remove_from_buffer(&self, reference: &ItemReference) -> Result<(), BufferError> {
        self.buffer
            .command(BufferCommand::Remove(reference.clone()))
    }

    fn clear_buffer(&self) -> Result<(), BufferError> {
        self.buffer.command(BufferCommand::Clear)
    }
}
