//! The data of the data folder: `GET /api/data/export`, the zip sent as an attachment.

use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};

use super::{Failure, app_error};
use crate::ports::ApiState;

/// Media type of the zip of an export.
const ZIP: &str = "application/zip";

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
