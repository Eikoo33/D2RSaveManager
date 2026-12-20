//! The routes of the collection of the mode shown: the collection read, started, its novelties
//! cleared once seen, its copies in the backups listed and one of them restored. They write no save: they are served while the game runs. A failure is
//! logged by the use case, with its technical detail, which its message does not give.

use d2r_app::collection::collection_service::{CollectionStart, StartChoice};
use d2r_app::error_messages::ToErrorReport;
use d2r_app::models::collection::{CollectionBackup, CollectionRestored, CollectionView};
use serde::{Deserialize, Serialize};

use super::body::{RequestBody, json_body};
use super::{Failure, app_error};
use crate::api_error::ApiError;
use crate::ports::ApiState;

/// Body of `POST /api/collection/start`.
#[derive(Deserialize)]
struct CollectionStartBody {
    /// How the collection starts.
    choice: Option<Choice>,
}

/// Body of `POST /api/collection/restore`.
#[derive(Deserialize)]
struct CollectionRestoreBody {
    /// The dated folder of the copy, `YYYYMMDD-<suffix of the mode>`.
    day: Option<String>,
}

/// How the collection starts, as the API names it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Choice {
    /// Empty.
    New,
    /// Taken over from the Chronicle and the items of the last scan.
    TakeOver,
}

/// Answer of `POST /api/collection/start`: the number of finds of each origin.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CollectionStarted {
    /// Finds taken from the Chronicle, with their date and source.
    from_chronicle: usize,
    /// Entries held by the items of the last scan and not in the Chronicle.
    found_before: usize,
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

/// `POST /api/collection/start`: the collection of the mode shown started as the body asks.
pub(super) fn start(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<CollectionStarted, Failure> {
    let request: CollectionStartBody = json_body(body)?;
    let choice = match request
        .choice
        .ok_or(Failure::Missing("choice".to_owned()))?
    {
        Choice::New => StartChoice::New,
        Choice::TakeOver => StartChoice::TakeOver,
    };
    let CollectionStart {
        from_chronicle,
        found_before,
    } = refused(state, state.app.start_collection(choice))?;
    Ok(CollectionStarted {
        from_chronicle,
        found_before,
    })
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
/// the backup the body names.
pub(super) fn restore(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<CollectionRestored, Failure> {
    let request: CollectionRestoreBody = json_body(body)?;
    let day = request.day.ok_or(Failure::Missing("day".to_owned()))?;
    refused(state, state.app.restore_collection(&day))
}

/// The answer of a command that ended with `outcome`, its refusal in the interface language;
/// the use case already logged it.
fn refused<T, E: ToErrorReport>(state: &ApiState, outcome: Result<T, E>) -> Result<T, Failure> {
    outcome.map_err(|error| Failure::App(ApiError::unlogged(&error, state.app.settings().language)))
}

#[cfg(test)]
mod tests;
