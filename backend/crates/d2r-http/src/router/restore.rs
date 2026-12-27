//! The routes of the dated backups: the backups listed, their characters read, a character
//! restored from one of them, a backup deleted, and the folder of the copies or of a backup opened
//! in the file explorer. Each refusal is answered in the interface language.

use axum::extract::Path as PathParam;
use d2r_app::backup::restore::RestoreRequest;
use d2r_app::backup::restore_dto::{BackupCopy, RestoreResult};
use serde::Deserialize;

use super::body::{RequestBody, json_body};
use super::{Failure, Query, app_error};
use crate::ports::ApiState;
use crate::views::{BackupCharacters, CharacterDetailBody};

/// `GET /api/backup/copies`: the dated backups, newest first.
pub(super) fn backup_copies(state: &ApiState, (): ()) -> Result<Vec<BackupCopy>, Failure> {
    let copies = state.app.backup_copies();
    copies.map_err(|error| app_error(&error, &state.app.settings()))
}

/// `GET /api/backup/copies/{day}/characters`: the characters of the backup `day`.
pub(super) fn backup_characters(
    state: &ApiState,
    PathParam(day): PathParam<String>,
) -> Result<BackupCharacters, Failure> {
    let settings = state.app.settings();
    let characters = state
        .app
        .backup_characters(&day)
        .map_err(|error| app_error(&error, &settings))?;
    Ok(BackupCharacters {
        characters,
        language: settings.language,
    })
}

/// Parameters of `GET /api/backup/copies/{day}/character`.
#[derive(Deserialize)]
pub(super) struct CharacterParams {
    /// Folder of the character in the backup, none or empty for its top.
    folder: Option<String>,
    /// Name of the character.
    name: String,
    /// Keys of the auras that count, separated by commas; without it, those of the default choice.
    auras: Option<String>,
}

/// `GET /api/backup/copies/{day}/character?folder=&name=&auras=`: the sheet of a character of the
/// backup `day`.
pub(super) fn backup_character(
    state: &ApiState,
    (
        PathParam(day),
        Query(CharacterParams {
            folder,
            name,
            auras,
        }),
    ): (PathParam<String>, Query<CharacterParams>),
) -> Result<CharacterDetailBody, Failure> {
    let settings = state.app.settings();
    let folder = folder.unwrap_or_default();
    let detail = state
        .app
        .backup_character(&day, &folder, &name, auras.as_deref())
        .map_err(|error| app_error(&error, &settings))?;
    Ok(CharacterDetailBody {
        detail,
        language: settings.language,
    })
}

/// Body of `POST /api/backup/copies/{day}/restore`.
#[derive(Deserialize)]
struct RestoreBody {
    /// Folder of the character in the backup, none or empty for its top.
    folder: Option<String>,
    /// Name of the character.
    name: Option<String>,
}

/// `POST /api/backup/copies/{day}/restore`: the character of the body restored from the
/// backup `day`, then what was done.
pub(super) fn restore_character(
    state: &ApiState,
    PathParam(day): PathParam<String>,
    body: &RequestBody,
) -> Result<RestoreResult, Failure> {
    let request: RestoreBody = json_body(body)?;
    let name = request.name.ok_or(Failure::Missing("name".to_owned()))?;
    let restored = state.app.restore_character(RestoreRequest {
        day: &day,
        folder: request.folder.as_deref(),
        name: &name,
    });
    restored.map_err(|error| app_error(&error, &state.app.settings()))
}

/// `DELETE /api/backup/copies/{day}`: the backup `day` sent to the Recycle Bin (answered
/// `204 No Content`).
pub(super) fn delete_backup(
    state: &ApiState,
    PathParam(day): PathParam<String>,
) -> Result<(), Failure> {
    let deleted = state.app.delete_backup(&day);
    deleted.map_err(|error| app_error(&error, &state.app.settings()))
}

/// `POST /api/backup/open-folder`: the folder of the copies opened in the file explorer
/// (answered `204 No Content`).
pub(super) fn open_backup_folder(state: &ApiState, (): ()) -> Result<(), Failure> {
    let opened = state.app.open_backup_folder();
    opened.map_err(|error| app_error(&error, &state.app.settings()))
}

/// `POST /api/backup/copies/{day}/open-folder`: the folder of the backup `day` opened in the
/// file explorer (answered `204 No Content`).
pub(super) fn open_backup_copy_folder(
    state: &ApiState,
    PathParam(day): PathParam<String>,
) -> Result<(), Failure> {
    let opened = state.app.open_backup_copy_folder(&day);
    opened.map_err(|error| app_error(&error, &state.app.settings()))
}

#[cfg(test)]
mod tests;
