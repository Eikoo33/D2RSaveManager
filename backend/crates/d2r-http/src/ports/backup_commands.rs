//! The commands of the copy of the saves, given to the application by the routes
//! `PUT /api/backup` and `POST /api/backup/run`.

use d2r_app::backup::{BackupError, BackupTrigger};
use d2r_app::settings::{BackupUpdate, SettingsError};

/// The commands of the copy of the saves.
pub trait BackupCommands {
    /// Changes the settings of the copy given by `update` (absent = unchanged); nothing
    /// changes if a value is refused (`AppSettings`).
    fn update_backup(&self, update: &BackupUpdate) -> Result<(), SettingsError>;

    /// Schedules the daily copy again, after a change of its settings (`BackupScheduler`).
    fn reschedule_daily_backup(&self);

    /// Copies the saves now, even if the automatic copy is disabled; refused without a
    /// folder of the copies, the other errors kept in the history (`BackupService`).
    fn run_backup(&self, trigger: BackupTrigger) -> Result<(), BackupError>;
}
