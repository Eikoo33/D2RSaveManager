//! The routes of the item move: a move previewed, a move executed, each answered with where the
//! item goes and the warnings of an equipment. A required field of the body that is missing is
//! named by its JSON path (`MISSING_PARAMETER`); a failure of the server is logged with its
//! technical detail, which its message does not give.

use d2r_app::error_chain::ErrorChain;
use d2r_app::item_move::item_id::ItemId;
use d2r_app::item_move::move_request::{
    DestinationError, InvalidMoveRequest, parse_content_hash, parse_destination,
};
use d2r_app::item_move::move_service::{Destination, ItemMoveError, MovePreview};
use d2r_app::models::item_move::MoveAnswer;
use d2r_app::settings::Settings;
use d2r_core::placement::Cell;
use serde::Deserialize;

use super::body::{RequestBody, json_body};
use super::{Failure, app_error};
use crate::api_error::ApiError;
use crate::ports::ApiState;

/// Body of `POST /api/items/move/preview` and `POST /api/items/move`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MoveBody {
    /// The item to move (`ItemRecord.id`).
    item_id: Option<String>,
    /// Its hash as last seen (`ItemRecord.contentHash`), for the execution.
    content_hash: Option<String>,
    /// Where it goes.
    destination: Option<DestinationBody>,
}

/// The destination of a [`MoveBody`].
#[derive(Deserialize)]
struct DestinationBody {
    /// A character or a shared stash (`CharacterInfo.id`, `StashInfo.id`).
    owner: Option<String>,
    /// A key of `location`.
    place: Option<String>,
    /// The equipment slot, 1 to 12, for `equipped` and `mercenary`.
    slot: Option<u8>,
    /// The cell of a grid or a tab, none for the first free one.
    cell: Option<CellBody>,
}

/// A cell of a [`DestinationBody`].
#[derive(Deserialize)]
struct CellBody {
    /// Column.
    x: Option<u16>,
    /// Row.
    y: Option<u16>,
}

/// `POST /api/items/move/preview`: where the item would go, and the warnings; nothing is
/// written.
pub(super) fn preview_move(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<MoveAnswer, Failure> {
    let request: MoveBody = json_body(body)?;
    let settings = state.app.settings();
    let item = item_id(&request, &settings)?;
    let destination = destination(request.destination.as_ref(), &settings)?;
    answer(
        state.app.preview_move(&item, &destination),
        &destination,
        &settings,
    )
}

/// `POST /api/items/move`: the item moved, if it still has the hash of the body.
pub(super) fn execute_move(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<MoveAnswer, Failure> {
    let request: MoveBody = json_body(body)?;
    let settings = state.app.settings();
    let item = item_id(&request, &settings)?;
    let hash = required(request.content_hash.as_deref(), "contentHash")?;
    let hash = parse_content_hash(hash).map_err(|error| app_error(&error, &settings))?;
    let destination = destination(request.destination.as_ref(), &settings)?;
    answer(
        state.app.execute_move(&item, hash, &destination),
        &destination,
        &settings,
    )
}

/// `value`, the field of JSON path `path`, refused if missing.
fn required<T>(value: Option<T>, path: &'static str) -> Result<T, Failure> {
    value.ok_or(Failure::Missing(path))
}

/// The item of `request`.
fn item_id(request: &MoveBody, settings: &Settings) -> Result<ItemId, Failure> {
    let id = required(request.item_id.as_deref(), "itemId")?;
    ItemId::parse(id).ok_or_else(|| app_error(&InvalidMoveRequest::ItemId(id.to_owned()), settings))
}

/// The destination of `body`, the `destination` of a request.
fn destination(
    body: Option<&DestinationBody>,
    settings: &Settings,
) -> Result<Destination, Failure> {
    let body = required(body, "destination")?;
    let owner = required(body.owner.as_deref(), "destination.owner")?;
    let place = required(body.place.as_deref(), "destination.place")?;
    let cell = match &body.cell {
        Some(cell) => Some(Cell {
            x: required(cell.x, "destination.cell.x")?,
            y: required(cell.y, "destination.cell.y")?,
        }),
        None => None,
    };
    parse_destination(owner, place, body.slot, cell).map_err(|error| match error {
        DestinationError::MissingSlot => Failure::Missing("destination.slot"),
        DestinationError::Invalid(field) => app_error(&field, settings),
    })
}

/// The answer of a move to `destination` that ended with `outcome`; a failure of the server
/// is logged once, with its technical detail.
fn answer(
    outcome: Result<MovePreview, ItemMoveError>,
    destination: &Destination,
    settings: &Settings,
) -> Result<MoveAnswer, Failure> {
    let preview = outcome.map_err(|error| {
        let refusal = ApiError::unlogged(&error, settings.language);
        if refusal.status.is_server_error() {
            tracing::error!("Item move failed: {}", ErrorChain(&error));
        }
        Failure::App(refusal)
    })?;
    Ok(MoveAnswer::of(&preview, destination, settings.language))
}

#[cfg(test)]
mod tests;
