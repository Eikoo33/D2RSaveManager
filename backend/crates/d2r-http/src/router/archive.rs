//! The archiving routes (port of the archiving part of `ApiController`): characters moved,
//! archive folders created, renamed and deleted, each answered with what the saves became.

use std::path::Path;

use d2r_app::archive::{ArchiveError, CharacterRef};
use d2r_app::error_messages::NoCharacterSelected;
use serde::Deserialize;
use serde_json::Value;

use super::body::{RequestBody, json_body};
use super::{Failure, app_error, snapshot, to_json};
use crate::params::Params;
use crate::ports::{ApiState, Application};
use crate::views::Moved;

/// `DELETE /api/folders/{name}`: the folders once the folder `name` is deleted.
pub(super) fn delete_folder(state: &ApiState, params: &Params) -> Result<Value, Failure> {
    let name = params.path("name");
    folders_after(state, |app, saves_dir| app.delete_folder(saves_dir, name))
}

/// Body of `POST /api/characters/move` (`MoveBody` of the Java).
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(super) struct MoveRequest {
    /// Characters to move.
    pub characters: Option<Vec<MovedCharacter>>,
    /// Target folder, none or empty for the active characters.
    pub target: Option<String>,
    /// Creates the target folder if it does not exist.
    pub create_target: Option<bool>,
    /// Even if the game is running.
    pub force: Option<bool>,
}

/// A character of a [`MoveRequest`] (`CharacterRef` of the Java).
#[derive(Debug, Deserialize, PartialEq)]
pub(super) struct MovedCharacter {
    /// Its folder, none or empty for the active characters.
    pub folder: Option<String>,
    /// Its name.
    pub name: String,
}

/// `POST /api/characters/move`: `{ moved }`, the characters moved as the body asks.
pub(super) fn move_characters(
    state: &ApiState,
    _params: &Params,
    body: &RequestBody,
) -> Result<Value, Failure> {
    let request: MoveRequest = json_body(body)?;
    let settings = state.app.settings();
    let characters: Vec<CharacterRef> = request
        .characters
        .into_iter()
        .flatten()
        .map(|MovedCharacter { folder, name }| CharacterRef { folder, name })
        .collect();
    if characters.is_empty() {
        return Err(app_error(&NoCharacterSelected, &settings));
    }
    let moved = state
        .app
        .move_characters(
            &settings.saves_dir,
            &characters,
            request.target.as_deref().unwrap_or_default(),
            request.create_target.unwrap_or_default(),
            request.force.unwrap_or_default(),
        )
        .map_err(|error| app_error(&error, &settings))?;
    Ok(to_json(Moved { moved }))
}

/// Body of `POST /api/folders` (`FolderBody` of the Java).
#[derive(Debug, Deserialize, PartialEq)]
pub(super) struct CreateFolder {
    /// Name of the new folder.
    pub name: Option<String>,
}

/// `POST /api/folders`: the folders once the folder of the body is created (answered
/// `201 Created`).
pub(super) fn create_folder(
    state: &ApiState,
    _params: &Params,
    body: &RequestBody,
) -> Result<Value, Failure> {
    let request: CreateFolder = json_body(body)?;
    folders_after(state, |app, saves_dir| {
        app.create_folder(saves_dir, request.name.as_deref())
    })
}

/// Body of `PATCH /api/folders/{name}` (`FolderBody` of the Java).
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(super) struct RenameFolder {
    /// New name of the folder.
    pub new_name: Option<String>,
    /// Even if the game is running.
    pub force: Option<bool>,
}

/// `PATCH /api/folders/{name}`: the folders once the folder `name` is renamed as the body
/// asks.
pub(super) fn rename_folder(
    state: &ApiState,
    params: &Params,
    body: &RequestBody,
) -> Result<Value, Failure> {
    let request: RenameFolder = json_body(body)?;
    let name = params.path("name");
    folders_after(state, |app, saves_dir| {
        let force = request.force.unwrap_or_default();
        app.rename_folder(saves_dir, name, request.new_name.as_deref(), force)
    })
}

/// The folders once `command` changed the saves folder of the settings, read from the
/// snapshot that follows it; its refusal in the interface language.
fn folders_after(
    state: &ApiState,
    command: impl FnOnce(&dyn Application, &Path) -> Result<(), ArchiveError>,
) -> Result<Value, Failure> {
    let settings = state.app.settings();
    command(state.app.as_ref(), &settings.saves_dir).map_err(|e| app_error(&e, &settings))?;
    Ok(to_json(&snapshot(state, &settings).folders))
}

#[cfg(test)]
mod tests;
