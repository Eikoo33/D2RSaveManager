//! The writes of the copy of the saves: `PUT /api/backup` (its settings) and
//! `POST /api/backup/run` (a copy now), both answering the overview of `GET /api/backup`.

use d2r_app::backup::BackupTrigger;
use d2r_app::settings::BackupUpdate;
use serde::Deserialize;

use super::body::{RequestBody, json_body};
use super::{Failure, app_error, backup};
use crate::ports::ApiState;
use crate::views::BackupOverview;

/// `POST /api/backup/run`: a copy now, then the overview of the copy.
pub(super) fn run_backup(state: &ApiState, (): ()) -> Result<BackupOverview, Failure> {
    let settings = state.app.settings();
    let run = state.app.run_backup(BackupTrigger::Manual);
    run.map_err(|error| app_error(&error, &settings))?;
    backup(state, ())
}

/// `PUT /api/backup`: changes the settings of the copy given by the body, schedules the
/// daily copy again, then the overview of the copy; a refused value answered in the
/// interface language.
pub(super) fn update_backup(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<BackupOverview, Failure> {
    let request: BackupUpdateRequest = json_body(body)?;
    let settings = state.app.settings();
    let update = state.app.update_backup(&request.into());
    update.map_err(|error| app_error(&error, &settings))?;
    state.app.reschedule_daily_backup();
    backup(state, ())
}

/// Body of `PUT /api/backup`: absent or `null` = unchanged, the unknown fields ignored, the
/// values read strictly (see [`json_body`]).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupUpdateRequest {
    enabled: Option<bool>,
    dir: Option<String>,
    on_startup: Option<bool>,
    game_interval_minutes: Option<i32>,
    daily_time: Option<String>,
    git: Option<bool>,
    git_message: Option<String>,
    git_ssh_key: Option<String>,
    kept_copies: Option<i32>,
    settings_version: Option<u64>,
}

impl From<BackupUpdateRequest> for BackupUpdate {
    fn from(request: BackupUpdateRequest) -> Self {
        BackupUpdate {
            enabled: request.enabled,
            dir: request.dir,
            on_startup: request.on_startup,
            game_interval_minutes: request.game_interval_minutes,
            daily_time: request.daily_time,
            git: request.git,
            git_message: request.git_message,
            git_ssh_key: request.git_ssh_key,
            kept_copies: request.kept_copies,
            settings_version: request.settings_version,
        }
    }
}

#[cfg(test)]
mod tests;
