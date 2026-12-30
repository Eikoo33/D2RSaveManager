//! The routes of the collection of the mode shown: the collection read (the global one, the
//! dated one or a trophy), its catalogue searched by name, a unique or set item described from the
//! game tables, its novelties cleared once seen, its copies in the backups listed and one of them
//! restored, its dated collection listed, started and deleted. They write no save: they are served
//! while the game runs. A failure is logged by the use case, with its technical detail, which its
//! message does not give.

use d2r_app::collection::catalogue_dto::CatalogueMatch;
use d2r_app::collection::collection_dto::{CollectionBackup, CollectionRestored, CollectionView};
use d2r_app::collection::dated_collections_dto::{
    DatedCollectionDeleted, DatedCollectionStarted, DatedCollections,
};
use d2r_app::collection::dated_restore::DatedChoice;
use d2r_app::collection::reference_item::reference_item;
use d2r_app::error_messages::ToErrorReport;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::describe::reference::ReferenceItem;
use serde::{Deserialize, Serialize};

use super::body::{RequestBody, json_body};
use super::{Failure, app_error, snapshot};
use crate::api_error::ApiError;
use crate::params::{InvalidParameter, ParameterType, Query};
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

/// Parameters of `GET /api/collection`, in a fixed order (the first refused one answers).
#[derive(Deserialize)]
pub(super) struct CollectionParams {
    which: Option<String>,
    started: Option<String>,
}

/// The collection shown by `GET /api/collection`.
enum Shown {
    /// The global collection.
    Global,
    /// The dated collection in progress.
    Dated,
    /// The trophy started at this date.
    Trophy(Timestamp),
}

/// `GET /api/collection?which=&started=`: the collection of the mode shown. `which` is
/// `global` (the default, also when empty), `dated` or `trophy`; `started`, the start date of
/// the trophy in milliseconds, is required by `trophy` alone and ignored otherwise.
pub(super) fn collection(
    state: &ApiState,
    Query(params): Query<CollectionParams>,
) -> Result<CollectionView, Failure> {
    let shown = shown(params).map_err(|refusal| match refusal {
        ShownRefusal::Missing(name) => Failure::Missing(name.to_owned()),
        ShownRefusal::Invalid(parameter) => app_error(&parameter, &state.app.settings()),
    })?;
    match shown {
        Shown::Global => Ok(state.app.collection()),
        Shown::Dated => refused(state, state.app.dated_view()),
        Shown::Trophy(started_at) => refused(state, state.app.trophy_view(started_at)),
    }
}

/// Why the collection shown cannot be read from the parameters.
enum ShownRefusal {
    /// A required parameter, named, is missing.
    Missing(&'static str),
    /// A parameter has a value of the wrong type.
    Invalid(InvalidParameter),
}

/// The collection that `params` show, or why they are refused.
fn shown(params: CollectionParams) -> Result<Shown, ShownRefusal> {
    let which = params.which.unwrap_or_default();
    match which.as_str() {
        "" | "global" => Ok(Shown::Global),
        "dated" => Ok(Shown::Dated),
        "trophy" => {
            let started = params
                .started
                .filter(|started| !started.is_empty())
                .ok_or(ShownRefusal::Missing("started"))?;
            let millis = started.trim().parse().map_err(|_| {
                ShownRefusal::Invalid(InvalidParameter {
                    name: "started",
                    value: started.clone(),
                    expected: ParameterType::Integer,
                })
            })?;
            Ok(Shown::Trophy(Timestamp::from_millis(millis)))
        }
        _ => Err(ShownRefusal::Invalid(InvalidParameter {
            name: "which",
            value: which,
            expected: ParameterType::CollectionShown,
        })),
    }
}

/// Parameters of `GET /api/catalogue`.
#[derive(Deserialize)]
pub(super) struct CatalogueParams {
    /// Name searched, required; blank, it finds nothing.
    q: String,
}

/// `GET /api/catalogue?q=`: every entry of the catalogue of the mode shown whose name matches
/// `q`, owned or not.
pub(super) fn catalogue(
    state: &ApiState,
    Query(params): Query<CatalogueParams>,
) -> Result<Vec<CatalogueMatch>, Failure> {
    Ok(state.app.search_catalogue(&params.q))
}

/// Parameters of `GET /api/reference`.
#[derive(Deserialize)]
pub(super) struct ReferenceParams {
    /// Key of the item in the catalogue: `unique:<id>` or `set:<id>`.
    key: String,
}

/// `GET /api/reference?key=`: a unique or set item described from the game tables of the mode
/// shown, whether the saves hold it or not.
pub(super) fn reference(
    state: &ApiState,
    Query(params): Query<ReferenceParams>,
) -> Result<ReferenceItem, Failure> {
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    reference_item(&snapshot, &params.key).map_err(|error| app_error(&error, &settings))
}

/// `GET /api/collection/dated`: the dated collection of the mode shown and its trophies; none
/// while the setting of the dated collections is off.
pub(super) fn dated(state: &ApiState, (): ()) -> Result<DatedCollections, Failure> {
    Ok(state.app.dated_overview())
}

/// `POST /api/collection/dated`: the dated collection of the mode shown started now.
pub(super) fn start_dated(state: &ApiState, (): ()) -> Result<DatedCollectionStarted, Failure> {
    refused(state, state.app.start_dated())
}

/// `DELETE /api/collection/dated`: the dated collection of the mode shown deleted, after its
/// file is set aside in the data folder.
pub(super) fn delete_dated(state: &ApiState, (): ()) -> Result<DatedCollectionDeleted, Failure> {
    refused(state, state.app.delete_dated())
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
