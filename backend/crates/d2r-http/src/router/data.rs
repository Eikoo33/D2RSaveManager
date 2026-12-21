//! The data of the data folder: `GET /api/data/export`, the zip sent as an attachment;
//! `POST /api/data/import/inspect` and `POST /api/data/import`, the zip of an export received
//! as the body (`application/zip`, up to [`IMPORT_LIMIT`]).

use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};

use d2r_app::collection::dated_restore::DatedChoice;
use d2r_app::data::data_dto::{DataImportInspection, DataImportResult};
use serde::Deserialize;

use super::{Failure, app_error};
use crate::params::{InvalidParameter, ParameterType, Query};
use crate::ports::ApiState;

/// Parameters of `POST /api/data/import`.
#[derive(Deserialize)]
pub(super) struct ImportParams {
    /// What the user chose when the zip holds another dated collection than the one in
    /// progress: `keep` or `replace`; absent or empty, no choice.
    dated: Option<String>,
}

/// Largest zip an import reads, in bytes: 64 MiB.
pub(super) const IMPORT_LIMIT: usize = 64 * 1024 * 1024;

/// Media type of the zip of an export.
const ZIP: &str = "application/zip";

/// `POST /api/data/import/inspect`: what the zip of the body holds, compared with the data
/// folder.
pub(super) fn inspect_import(
    state: &ApiState,
    (): (),
    zip: &[u8],
) -> Result<DataImportInspection, Failure> {
    let inspection = state.app.inspect_data_import(zip);
    inspection.map_err(|error| app_error(&error, &state.app.settings()))
}

/// `POST /api/data/import?dated=`: the zip of the body imported, and what it replaced. `dated`
/// passes on the choice of the user about a dated collection in conflict.
pub(super) fn import(
    state: &ApiState,
    Query(params): Query<ImportParams>,
    zip: &[u8],
) -> Result<DataImportResult, Failure> {
    let settings = || state.app.settings();
    let dated = dated_choice(params.dated).map_err(|error| app_error(&error, &settings()))?;
    let imported = state.app.import_data(zip, dated);
    imported.map_err(|error| app_error(&error, &settings()))
}

/// The choice that `dated` names, none when absent or empty, or its refusal.
fn dated_choice(dated: Option<String>) -> Result<Option<DatedChoice>, InvalidParameter> {
    match dated.as_deref() {
        None | Some("") => Ok(None),
        Some("keep") => Ok(Some(DatedChoice::Keep)),
        Some("replace") => Ok(Some(DatedChoice::Replace)),
        Some(value) => Err(InvalidParameter {
            name: "dated",
            value: value.to_owned(),
            expected: ParameterType::DatedChoice,
        }),
    }
}

/// `GET /api/data/export`: the zip of the data of the data folder, sent as an attachment
/// named and dated by the export.
pub(super) fn export_data(state: &ApiState, (): ()) -> Result<Response, Failure> {
    let file = state
        .app
        .export_data()
        .map_err(|error| app_error(&error, &state.app.settings()))?;
    let headers = [
        (CONTENT_TYPE, ZIP.to_owned()),
        (
            CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", file.name),
        ),
    ];
    Ok((headers, file.bytes).into_response())
}

#[cfg(test)]
mod tests;
