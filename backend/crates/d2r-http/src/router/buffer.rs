//! The routes of the move buffer: the buffer listed, an item added, a reference removed, the
//! buffer emptied, each answered with the whole buffer. They write no save: they are served
//! while the game runs. A failure of the server is logged with its technical detail, which its
//! message does not give.

use d2r_app::error_chain::ErrorChain;
use d2r_app::item_move::buffer::BufferError;
use d2r_app::item_move::item_key::ItemKey;
use d2r_app::item_move::move_request::InvalidMoveRequest;
use d2r_app::item_move::reference_key::parse_reference_key;
use d2r_app::models::buffer::BufferView;
use serde::Deserialize;

use super::body::{RequestBody, json_body};
use super::{Failure, app_error};
use crate::api_error::ApiError;
use crate::ports::ApiState;

/// Body of `POST /api/buffer`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddBody {
    /// The item to add (`ItemRecord.id`).
    item_id: Option<String>,
}

/// Body of `POST /api/buffer/remove`.
#[derive(Deserialize)]
struct RemoveBody {
    /// The key of the reference to remove (`BufferedItem.reference`).
    reference: Option<String>,
}

/// `GET /api/buffer`: the buffer, each reference looked for again in the saves.
pub(super) fn list_buffer(state: &ApiState, (): ()) -> Result<BufferView, Failure> {
    Ok(view(state))
}

/// `POST /api/buffer`: the item added, then the buffer.
pub(super) fn add_to_buffer(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<BufferView, Failure> {
    let request: AddBody = json_body(body)?;
    let id = request
        .item_id
        .ok_or(Failure::Missing("itemId".to_owned()))?;
    let settings = state.app.settings();
    let item = ItemKey::parse(&id)
        .ok_or_else(|| app_error(&InvalidMoveRequest::ItemId(id.clone()), &settings))?;
    refused(state, state.app.add_to_buffer(&item).map(drop))?;
    Ok(view(state))
}

/// `POST /api/buffer/remove`: the reference removed, then the buffer.
pub(super) fn remove_from_buffer(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<BufferView, Failure> {
    let request: RemoveBody = json_body(body)?;
    let key = request
        .reference
        .ok_or(Failure::Missing("reference".to_owned()))?;
    let reference = parse_reference_key(&key).ok_or_else(|| {
        app_error(
            &InvalidMoveRequest::Reference(key.clone()),
            &state.app.settings(),
        )
    })?;
    refused(state, state.app.remove_from_buffer(&reference))?;
    Ok(view(state))
}

/// `DELETE /api/buffer`: the buffer emptied, then answered.
pub(super) fn clear_buffer(state: &ApiState, (): ()) -> Result<BufferView, Failure> {
    refused(state, state.app.clear_buffer())?;
    Ok(view(state))
}

/// The buffer as listed, labelled in the interface language.
fn view(state: &ApiState) -> BufferView {
    BufferView::of(&state.app.list_buffer(), state.app.settings().language)
}

/// The refusal of a command that ended with `outcome`; a failure of the server is logged
/// once, with its technical detail.
fn refused(state: &ApiState, outcome: Result<(), BufferError>) -> Result<(), Failure> {
    outcome.map_err(|error| {
        let refusal = ApiError::unlogged(&error, state.app.settings().language);
        if refusal.status.is_server_error() {
            tracing::error!("Move buffer action failed: {}", ErrorChain(&error));
        }
        Failure::App(refusal)
    })
}

#[cfg(test)]
mod tests;
