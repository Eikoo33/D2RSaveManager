//! The routes of the favourite lists: the lists read, a list created, renamed or deleted, an
//! item added to a list or removed from it, each answered with every list; entries of a list
//! put in the move buffer. They write no save: they are served while the game runs. A failure
//! of the server is logged with its technical detail, which its message does not give.

use axum::extract::Path as PathParam;
use d2r_app::favourites::favourites_service::FavouritesError;
use d2r_app::favourites::favourites_view::{FavouritesBufferResult, FavouritesView};
use serde::Deserialize;

use super::Failure;
use super::body::{RequestBody, json_body};
use super::item_move::item_id;
use crate::api_error::ApiError;
use crate::ports::ApiState;

/// Body of `POST /api/favourites`.
#[derive(Deserialize)]
struct CreateBody {
    /// Name of the new list.
    name: Option<String>,
}

/// Body of `PATCH /api/favourites/{name}`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RenameBody {
    /// New name of the list.
    new_name: Option<String>,
}

/// Body of `POST /api/favourites/{name}/items`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddBody {
    /// The item to add (`ItemRecord.id`).
    item_id: Option<String>,
    /// Its index in the list once added; none for the end of the list.
    position: Option<usize>,
}

/// Body of `POST /api/favourites/{name}/buffer`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BufferBody {
    /// The entries chosen (`FavouriteItem.id`).
    entry_ids: Option<Vec<String>>,
}

/// `GET /api/favourites`: every list.
pub(super) fn favourites(state: &ApiState, (): ()) -> Result<FavouritesView, Failure> {
    refused(state, state.app.favourites())
}

/// `POST /api/favourites`: the list of the body created, then every list (answered
/// `201 Created`).
pub(super) fn create_list(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<FavouritesView, Failure> {
    let request: CreateBody = json_body(body)?;
    let name = request.name.ok_or(Failure::Missing("name".to_owned()))?;
    refused(state, state.app.create_favourite_list(&name))
}

/// `PATCH /api/favourites/{name}`: the list `name` renamed as the body asks, then every list.
pub(super) fn rename_list(
    state: &ApiState,
    PathParam(name): PathParam<String>,
    body: &RequestBody,
) -> Result<FavouritesView, Failure> {
    let request: RenameBody = json_body(body)?;
    let new_name = request
        .new_name
        .ok_or(Failure::Missing("newName".to_owned()))?;
    refused(state, state.app.rename_favourite_list(&name, &new_name))
}

/// `DELETE /api/favourites/{name}`: the list `name` deleted, then every list.
pub(super) fn delete_list(
    state: &ApiState,
    PathParam(name): PathParam<String>,
) -> Result<FavouritesView, Failure> {
    refused(state, state.app.delete_favourite_list(&name))
}

/// `POST /api/favourites/{name}/items`: the item of the body added to the list `name`, at the
/// position of the body if any, then every list.
pub(super) fn add_item(
    state: &ApiState,
    PathParam(name): PathParam<String>,
    body: &RequestBody,
) -> Result<FavouritesView, Failure> {
    let request: AddBody = json_body(body)?;
    let item = item_id(request.item_id.as_deref(), &state.app.settings())?;
    refused(
        state,
        state.app.add_favourite(&name, &item, request.position),
    )
}

/// `DELETE /api/favourites/{name}/items/{id}`: the item of game identifier `id` removed from
/// the list `name`, then every list.
pub(super) fn remove_item(
    state: &ApiState,
    PathParam((name, id)): PathParam<(String, String)>,
) -> Result<FavouritesView, Failure> {
    refused(state, state.app.remove_favourite(&name, &id))
}

/// `POST /api/favourites/{name}/buffer`: the entries of the body put in the move buffer, taken
/// from the list `name`, then every list, the buffer and the names of these entries by outcome.
pub(super) fn put_in_buffer(
    state: &ApiState,
    PathParam(name): PathParam<String>,
    body: &RequestBody,
) -> Result<FavouritesBufferResult, Failure> {
    let request: BufferBody = json_body(body)?;
    let entry_ids = request
        .entry_ids
        .ok_or(Failure::Missing("entryIds".to_owned()))?;
    refused(state, state.app.put_favourites_in_buffer(&name, &entry_ids))
}

/// The answer of a command that ended with `outcome`, its refusal in the interface language;
/// a failure of the server is logged once, with its technical detail.
fn refused<T>(state: &ApiState, outcome: Result<T, FavouritesError>) -> Result<T, Failure> {
    outcome.map_err(|error| {
        Failure::App(ApiError::logging_failure(
            &error,
            state.app.settings().language,
            "Favourite lists action failed",
        ))
    })
}

#[cfg(test)]
mod tests;
