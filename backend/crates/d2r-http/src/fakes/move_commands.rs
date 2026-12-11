//! The item move of the fake application: the commands received, and the outcome set by the
//! tests.

use std::sync::Mutex;

use d2r_app::inbound::MoveCommands;
use d2r_app::item_move::item_id::ItemId;
use d2r_app::item_move::move_service::{Destination, ItemMoveError, MovePreview};

use super::FakeApp;

/// A command of the item move received by the fake application.
#[derive(Debug, PartialEq)]
pub(crate) enum MoveCommand {
    Preview {
        item: ItemId,
        destination: Destination,
    },
    Execute {
        item: ItemId,
        item_hash: u64,
        destination: Destination,
    },
}

/// The outcome of the next command of the item move, and the commands it received.
#[derive(Default)]
pub(crate) struct FakeMoves {
    /// Outcome of the next command, set by the test that sends it.
    pub outcome: Mutex<Option<Result<MovePreview, ItemMoveError>>>,
    /// Each command received.
    pub received: Mutex<Vec<MoveCommand>>,
}

impl FakeMoves {
    /// Records `command`, then answers the outcome set by the test.
    fn command(&self, command: MoveCommand) -> Result<MovePreview, ItemMoveError> {
        self.received.lock().unwrap().push(command);
        let outcome = self.outcome.lock().unwrap().take();
        outcome.expect("an outcome set by the test")
    }
}

impl MoveCommands for FakeApp {
    fn preview_move(
        &self,
        item: &ItemId,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        self.moves.command(MoveCommand::Preview {
            item: item.clone(),
            destination: destination.clone(),
        })
    }

    fn execute_move(
        &self,
        item: &ItemId,
        item_hash: u64,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        self.moves.command(MoveCommand::Execute {
            item: item.clone(),
            item_hash,
            destination: destination.clone(),
        })
    }
}
