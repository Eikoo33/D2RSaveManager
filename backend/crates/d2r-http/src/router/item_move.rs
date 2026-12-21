//! The routes of the item move: a move previewed, a move executed, each answered with where the
//! item goes and the warnings of an equipment, and a series of moves to one owner previewed,
//! each item answered with its preview or its refusal. A required field of the body that is missing is
//! named by its JSON path (`MISSING_PARAMETER`); a failure of the server is logged with its
//! technical detail, which its message does not give.

use d2r_app::item_move::item_key::ItemKey;
use d2r_app::item_move::move_answer::{MoveAnswer, SeriesAnswer, SeriesItemAnswer};
use d2r_app::item_move::move_request::{
    DestinationError, InvalidMoveRequest, parse_content_hash, parse_destination,
    parse_series_destination,
};
use d2r_app::item_move::move_service::{Destination, ItemMoveError, MovePreview, SeriesMove};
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

/// Body of `POST /api/items/move/preview-series`.
#[derive(Deserialize)]
struct SeriesBody {
    /// The owner and the place that receive the items, and the default slot of an equipment.
    destination: Option<SeriesDestinationBody>,
    /// The items, in the order of the series.
    items: Option<Vec<SeriesItemBody>>,
}

/// The destination of a [`SeriesBody`].
#[derive(Deserialize)]
struct SeriesDestinationBody {
    /// A character or a shared stash (`CharacterInfo.id`, `StashInfo.id`).
    owner: Option<String>,
    /// A key of `location`.
    place: Option<String>,
    /// The equipment slot, 1 to 12, of the items that do not name theirs; without it, each
    /// such item goes to the first free slot that takes it.
    slot: Option<u8>,
}

/// An item of a [`SeriesBody`].
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeriesItemBody {
    /// The item to move (`ItemRecord.id`).
    item_id: Option<String>,
    /// Its cell in a grid or a tab, none for the first free one.
    cell: Option<CellBody>,
    /// Its equipment slot, none for the slot of the destination (or the first free slot that
    /// takes it).
    slot: Option<u8>,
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
    let item = item_id(request.item_id.as_deref(), &settings)?;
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
    let item = item_id(request.item_id.as_deref(), &settings)?;
    let hash = required(request.content_hash.as_deref(), "contentHash")?;
    let hash = parse_content_hash(hash).map_err(|error| app_error(&error, &settings))?;
    let destination = destination(request.destination.as_ref(), &settings)?;
    answer(
        state.app.execute_move(&item, hash, &destination),
        &destination,
        &settings,
    )
}

/// `POST /api/items/move/preview-series`: where each item would go after the previous ones,
/// or why it is refused; nothing is written.
pub(super) fn preview_series(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<SeriesAnswer, Failure> {
    let request: SeriesBody = json_body(body)?;
    let settings = state.app.settings();
    let destination = required(request.destination.as_ref(), "destination")?;
    let owner = required(destination.owner.as_deref(), "destination.owner")?;
    let place = required(destination.place.as_deref(), "destination.place")?;
    let items = required(request.items.as_ref(), "items")?;
    if items.is_empty() {
        return Err(app_error(&InvalidMoveRequest::EmptySeries, &settings));
    }
    let default_slot = destination.slot;
    let series = items
        .iter()
        .enumerate()
        .map(|(index, item)| series_item(index, item, (owner, place, default_slot), &settings))
        .collect::<Result<Vec<_>, _>>()?;
    let moves: Vec<SeriesMove<ItemKey>> = series
        .iter()
        .map(|(_, item, destination)| SeriesMove {
            item: item.clone(),
            target: destination.target,
        })
        .collect();
    let outcomes = state
        .app
        .preview_move_series(&series[0].2.owner, &moves)
        .map_err(|error| Failure::App(move_refusal(&error, &settings)))?;
    let items = series
        .iter()
        .zip(&outcomes)
        .map(|((id, _, destination), outcome)| {
            if let Err(error) = outcome {
                // a failure of the server is logged as for a single move
                move_refusal(error, &settings);
            }
            SeriesItemAnswer::of(id, outcome, destination, settings.language)
        })
        .collect();
    Ok(SeriesAnswer { items })
}

/// The item of index `index` of a series to the owner, the place and the default slot of
/// `destination`: its identifier as written, the item and where it goes.
fn series_item<'a>(
    index: usize,
    body: &'a SeriesItemBody,
    (owner, place, default_slot): (&str, &str, Option<u8>),
    settings: &Settings,
) -> Result<(&'a str, ItemKey, Destination), Failure> {
    let path = |field: &str| format!("items[{index}].{field}");
    let id = required(body.item_id.as_deref(), &path("itemId"))?;
    let cell = cell(body.cell.as_ref(), &path("cell"))?;
    let item = parse_item_id(id, settings)?;
    let destination = parse_series_destination(owner, place, body.slot.or(default_slot), cell)
        .map_err(|error| {
            let field = match (&error, body.slot) {
                (DestinationError::SlotNotAllowed, None) => "destination.slot".to_owned(),
                (DestinationError::SlotNotAllowed, Some(_)) => path("slot"),
                _ => path("cell"),
            };
            destination_failure(error, field, settings)
        })?;
    Ok((id, item, destination))
}

/// `value`, the field of JSON path `path`, refused if missing.
fn required<T>(value: Option<T>, path: &str) -> Result<T, Failure> {
    value.ok_or_else(|| Failure::Missing(path.to_owned()))
}

/// The item named by `id`, the `itemId` field of a body: refused as missing without one, then
/// as invalid if it names no item. Shared by the routes of the move, the buffer and the
/// favourite lists.
pub(super) fn item_id(id: Option<&str>, settings: &Settings) -> Result<ItemKey, Failure> {
    parse_item_id(required(id, "itemId")?, settings)
}

/// The item named `id`, refused if `id` names none.
fn parse_item_id(id: &str, settings: &Settings) -> Result<ItemKey, Failure> {
    ItemKey::parse(id)
        .ok_or_else(|| app_error(&InvalidMoveRequest::ItemId(id.to_owned()), settings))
}

/// The cell of `body`, the field of JSON path `path`, none without one.
fn cell(body: Option<&CellBody>, path: &str) -> Result<Option<Cell>, Failure> {
    body.map(|cell| {
        Ok(Cell {
            x: required(cell.x, &format!("{path}.x"))?,
            y: required(cell.y, &format!("{path}.y"))?,
        })
    })
    .transpose()
}

/// The refusal of a destination refused with `error`, a slot or a cell not allowed being the
/// field of JSON path `field`.
fn destination_failure(error: DestinationError, field: String, settings: &Settings) -> Failure {
    match error {
        DestinationError::MissingSlot => Failure::Missing("destination.slot".to_owned()),
        DestinationError::SlotNotAllowed => {
            app_error(&InvalidMoveRequest::SlotNotAllowed(field), settings)
        }
        DestinationError::CellNotAllowed => {
            app_error(&InvalidMoveRequest::CellNotAllowed(field), settings)
        }
        DestinationError::Invalid(field) => app_error(&field, settings),
    }
}

/// The destination of `body`, the `destination` of a request.
fn destination(
    body: Option<&DestinationBody>,
    settings: &Settings,
) -> Result<Destination, Failure> {
    let body = required(body, "destination")?;
    let owner = required(body.owner.as_deref(), "destination.owner")?;
    let place = required(body.place.as_deref(), "destination.place")?;
    let cell = cell(body.cell.as_ref(), "destination.cell")?;
    parse_destination(owner, place, body.slot, cell).map_err(|error| {
        let field = match error {
            DestinationError::SlotNotAllowed => "destination.slot",
            _ => "destination.cell",
        };
        destination_failure(error, field.to_owned(), settings)
    })
}

/// The answer of a move to `destination` that ended with `outcome`; a failure of the server
/// is logged once, with its technical detail.
fn answer(
    outcome: Result<MovePreview, ItemMoveError>,
    destination: &Destination,
    settings: &Settings,
) -> Result<MoveAnswer, Failure> {
    let preview = outcome.map_err(|error| Failure::App(move_refusal(&error, settings)))?;
    Ok(MoveAnswer::of(&preview, destination, settings.language))
}

/// The refusal of a move ended with `error`; a failure of the server is logged once, with its
/// technical detail.
fn move_refusal(error: &ItemMoveError, settings: &Settings) -> ApiError {
    ApiError::logging_failure(error, settings.language, "Item move failed")
}

#[cfg(test)]
mod tests;
