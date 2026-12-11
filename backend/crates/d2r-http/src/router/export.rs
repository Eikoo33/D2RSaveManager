//! The export of the inventory: `GET /api/items/export?format=`, the file sent as an
//! attachment.

use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use d2r_app::error_messages::{InvalidParameter, ParameterType};
use d2r_app::export::format::{ExportFormat, UnknownExportFormat};
use d2r_app::export::inventory::ExportContent;
use serde::Deserialize;

use super::{Failure, app_error, snapshot};
use crate::params::Query;
use crate::ports::ApiState;

/// Parameters of `GET /api/items/export`.
#[derive(Deserialize)]
pub(super) struct ExportParams {
    /// Key of the format: `csv`, `json` or `xlsx`.
    format: String,
}

/// `GET /api/items/export?format=`: every exported item of the current snapshot in the file of
/// `format`, sent as an attachment named and dated by the export; the sheets of the JSON
/// export written like the other answers. An unknown format is refused before any scan.
pub(super) fn export_inventory(
    state: &ApiState,
    Query(ExportParams { format }): Query<ExportParams>,
) -> Result<Response, Failure> {
    let settings = state.app.settings();
    let format = ExportFormat::parse(&format)
        .map_err(|error| app_error(&invalid_format(error), &settings))?;
    let snapshot = snapshot(state, &settings);
    let file = state
        .app
        .export_inventory(&snapshot, format)
        .map_err(|error| app_error(&error, &settings))?;
    let body = match file.content {
        ExportContent::Bytes(bytes) => bytes,
        ExportContent::Sheets(sheets) => serde_json::to_vec(&sheets).expect("a JSON value"),
    };
    let headers = [
        (CONTENT_TYPE, file.media_type.to_owned()),
        (
            CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", file.name),
        ),
    ];
    Ok((headers, body).into_response())
}

/// The refusal of an unknown `format` parameter.
fn invalid_format(UnknownExportFormat { value }: UnknownExportFormat) -> InvalidParameter {
    InvalidParameter {
        name: "format",
        value,
        expected: ParameterType::ExportFormat,
    }
}

#[cfg(test)]
mod tests;
