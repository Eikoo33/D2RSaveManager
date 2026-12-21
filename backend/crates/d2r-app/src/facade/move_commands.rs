//! The item move commands of the facade: a move or a series of moves previewed, and a move
//! executed.

use crate::inbound::MoveCommands;
use crate::item_move::item_id::{ItemId, OwnerId};
use crate::item_move::item_key::ItemKey;
use crate::item_move::move_service::{
    Destination, ItemMoveError, MovePreview, SeriesMove, SeriesPreview,
};
use crate::scan::MiscItems;
use crate::scan::snapshot::Snapshot;

use super::{AppFacade, Ports};

/// The item named by `key` in `snapshot`, refused if it names none.
fn resolve<'a>(snapshot: &'a Snapshot, key: &ItemKey) -> Result<&'a ItemId, ItemMoveError> {
    snapshot
        .item_keys
        .item(key)
        .ok_or_else(|| ItemMoveError::UnknownItem(key.clone()))
}

impl<P: Ports> MoveCommands for AppFacade<P> {
    fn preview_move(
        &self,
        item: &ItemKey,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        let settings = self.settings.current();
        let snapshot = self.snapshot_of(&settings);
        self.moves.preview(
            &settings.saves_dir,
            MiscItems::of(&settings),
            resolve(&snapshot, item)?,
            destination,
        )
    }

    /// The items the keys name in no save scanned are refused alone; the others are
    /// previewed as a series of their own.
    fn preview_move_series(
        &self,
        owner: &OwnerId,
        moves: &[SeriesMove<ItemKey>],
    ) -> Result<SeriesPreview, ItemMoveError> {
        let settings = self.settings.current();
        let snapshot = self.snapshot_of(&settings);
        let resolved: Vec<_> = moves
            .iter()
            .map(|series_move| {
                resolve(&snapshot, &series_move.item).map(|item| SeriesMove {
                    item: item.clone(),
                    target: series_move.target,
                })
            })
            .collect();
        let found: Vec<SeriesMove> = resolved.iter().flatten().cloned().collect();
        let mut outcomes = self
            .moves
            .preview_series(&settings.saves_dir, MiscItems::of(&settings), owner, &found)?
            .into_iter();
        Ok(resolved
            .into_iter()
            .map(|series_move| {
                series_move.and_then(|_| outcomes.next().expect("an outcome per item found"))
            })
            .collect())
    }

    /// Holds the lock of the writes during the whole move, from its checks to its rewrite, so
    /// that no archiving, copy or git commit runs in the meantime.
    fn execute_move(
        &self,
        item: &ItemKey,
        item_hash: u64,
        destination: &Destination,
    ) -> Result<MovePreview, ItemMoveError> {
        let settings = self.settings.current();
        let snapshot = self.snapshot_of(&settings);
        let item = resolve(&snapshot, item)?;
        let _writes = self.writes.hold();
        self.moves.execute(
            &settings.saves_dir,
            MiscItems::of(&settings),
            item,
            item_hash,
            destination,
        )
    }
}
