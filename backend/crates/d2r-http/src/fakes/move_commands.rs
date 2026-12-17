//! The item move of the fake application: the commands received, and the outcome set by the
//! tests.

use std::sync::Mutex;

use d2r_app::inbound::MoveCommands;
use d2r_app::item_move::item_id::OwnerId;
use d2r_app::item_move::item_key::ItemKey;
use d2r_app::item_move::move_service::{
    Destination, ItemMoveError, MovePreview, SeriesMove, SeriesPreview,
};

use super::FakeApp;

/// A command of the item move received by the fake application.
#[derive(Debug, PartialEq)]
pub(crate) enum MoveCommand {
    Preview {
        item: ItemKey,
        destination: Destination,
    },
    Execute {
        item: ItemKey,
        item_hash: u64,
        destination: Destination,
    },
    PreviewSeries {
        owner: OwnerId,
        moves: Vec<SeriesMove<ItemKey>>,
    },
}

/// The outcome of the next command of the item move, and the commands it received.
#[derive(Default)]
pub(crate) struct FakeMoves {
    /// Outcome of the next command, set by the test that sends it.
    pub outcome: Mutex<Option<Result<MovePreview, ItemMoveError>>>,
    /// Outcome of the next preview of a series, set by the test that sends it.
    pub series_outcome: Mutex<Option<Result<SeriesPreview, ItemMoveError>>>,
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
        item: &ItemKey,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        self.moves.command(MoveCommand::Preview {
            item: item.clone(),
            destination: destination.clone(),
        })
    }

    fn preview_move_series(
        &self,
        owner: &OwnerId,
        moves: &[SeriesMove<ItemKey>],
    ) -> Result<SeriesPreview, ItemMoveError> {
        self.moves
            .received
            .lock()
            .unwrap()
            .push(MoveCommand::PreviewSeries {
                owner: owner.clone(),
                moves: moves.to_vec(),
            });
        let outcome = self.moves.series_outcome.lock().unwrap().take();
        outcome.expect("an outcome set by the test")
    }

    fn execute_move(
        &self,
        item: &ItemKey,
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
