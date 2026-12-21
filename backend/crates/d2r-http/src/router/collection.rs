//! The routes of the collection of the mode shown: the collection read, its novelties cleared
//! once seen, its copies in the backups listed and one of them restored. They write no save:
//! they are served while the game runs. A failure is logged by the use case, with its technical
//! detail, which its message does not give.

use d2r_app::collection::dated_restore::DatedChoice;
use d2r_app::error_messages::ToErrorReport;
use d2r_app::models::collection::{CollectionBackup, CollectionRestored, CollectionView};
use serde::{Deserialize, Serialize};

use super::body::{RequestBody, json_body};
use super::{Failure, app_error};
use crate::api_error::ApiError;
use crate::ports::ApiState;

/// Body of `POST /api/collection/restore`.
#[derive(Deserialize)]
struct CollectionRestoreBody {
    /// The dated folder of the copy, `YYYYMMDD-<suffix of the mode>`.
    day: Option<String>,
    /// What the user chose when the backup holds another dated collection than the one in
    /// progress: `keep` or `replace`.
    dated: Option<DatedChoice>,
}

/// Answer of `POST /api/collection/seen`.
#[derive(Serialize)]
pub(crate) struct CollectionSeen {
    /// Number of novelties cleared.
    seen: usize,
}

/// `GET /api/collection`: the collection of the mode shown.
pub(super) fn collection(state: &ApiState, (): ()) -> Result<CollectionView, Failure> {
    Ok(state.app.collection())
}

/// `POST /api/collection/seen`: the novelties of the collection of the mode shown cleared.
pub(super) fn seen(state: &ApiState, (): ()) -> Result<CollectionSeen, Failure> {
    let seen = refused(state, state.app.mark_collection_seen())?;
    Ok(CollectionSeen { seen })
}

/// `GET /api/collection/copies`: the copies of the collection of the mode shown in the backups,
/// newest first. A folder of the copies that cannot be listed is logged here: the use case
/// does not log it.
pub(super) fn copies(state: &ApiState, (): ()) -> Result<Vec<CollectionBackup>, Failure> {
    let copies = state.app.collection_copies();
    copies.map_err(|error| app_error(&error, &state.app.settings()))
}

/// `POST /api/collection/restore`: the collection of the mode shown replaced by its copy in
/// the backup the body names, its dated collection as the body chooses.
pub(super) fn restore(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<CollectionRestored, Failure> {
    let request: CollectionRestoreBody = json_body(body)?;
    let day = request.day.ok_or(Failure::Missing("day".to_owned()))?;
    refused(state, state.app.restore_collection(&day, request.dated))
}

/// The answer of a command that ended with `outcome`, its refusal in the interface language;
/// the use case already logged it.
fn refused<T, E: ToErrorReport>(state: &ApiState, outcome: Result<T, E>) -> Result<T, Failure> {
    outcome.map_err(|error| Failure::App(ApiError::unlogged(&error, state.app.settings().language)))
}

#[cfg(test)]
mod tests;
