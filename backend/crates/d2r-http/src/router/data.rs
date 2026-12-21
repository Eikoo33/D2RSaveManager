//! The data of the data folder: `GET /api/data/export`, the zip sent as an attachment;
//! `POST /api/data/import/inspect` and `POST /api/data/import`, the zip of an export received
//! as the body (`application/zip`, up to [`IMPORT_LIMIT`]).

use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};

use d2r_app::models::data::{DataImportInspection, DataImportResult};

use super::{Failure, app_error};
use crate::ports::ApiState;

/// Largest zip an import reads, in bytes: 64 MiB.
pub(super) const IMPORT_LIMIT: usize = 64 * 1024 * 1024;

/// Media type of the zip of an export.
const ZIP: &str = "application/zip";

/// `POST /api/data/import/inspect`: what the zip of the body holds, compared with the data
/// folder.
pub(super) fn inspect_import(
    state: &ApiState,
    zip: &[u8],
) -> Result<DataImportInspection, Failure> {
    let inspection = state.app.inspect_data_import(zip);
    inspection.map_err(|error| app_error(&error, &state.app.settings()))
}

/// `POST /api/data/import`: the zip of the body imported, and what it replaced. The choice of
/// the user about a dated collection in conflict is not passed yet: such an import is refused.
pub(super) fn import(state: &ApiState, zip: &[u8]) -> Result<DataImportResult, Failure> {
    let imported = state.app.import_data(zip, None);
    imported.map_err(|error| app_error(&error, &state.app.settings()))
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
