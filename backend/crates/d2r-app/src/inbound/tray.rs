//! What the menu of the icon of the notification area (`d2r-server`) reads and runs in the
//! application.

use d2r_game_data::language::Language;

use crate::backup::BackupError;
use crate::time::local_time::DateTime;

/// What the menu reads and runs in the application.
pub trait TrayFacade: Send + Sync {
    /// Whether the game is running.
    fn game_running(&self) -> bool;
    /// The last copy, none before the first one.
    fn last_copy(&self) -> Option<LastCopy>;
    /// The language of the interface (setting `language`).
    fn interface_language(&self) -> Language;
    /// Whether the overlay starts with the game (setting `overlayStartWithGame`).
    fn overlay_starts_with_game(&self) -> bool;
    /// Copies the saves now (`Manual`).
    fn backup_now(&self) -> Result<(), BackupError>;
    /// Scans the saves again (`Manual`).
    fn rescan_now(&self);
    /// Opens the folder of the logs in the file explorer, like `POST /api/logs/open-folder`.
    fn open_logs_folder(&self);
}

/// The last copy, as the menu shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastCopy {
    /// Start, in local time.
    pub at: DateTime,
    /// The copy, or one of its files, failed.
    pub failed: bool,
}
