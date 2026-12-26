//! Port to the file of the settings (`settings.json`); the adapter lives in `d2r-infra`.

use std::io;

use crate::settings::Settings;

/// Values read from the file of the settings, each one absent if the file has no such key or
/// if its value is not of the expected type (string, integer, boolean): such a value is
/// ignored.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoredSettings {
    /// `savesDir`.
    pub saves_dir: Option<String>,
    /// `language`.
    pub language: Option<String>,
    /// `itemLanguage`.
    pub item_language: Option<String>,
    /// `scanIntervalMinutes`, a number brought to an `i32`.
    pub scan_interval_minutes: Option<i32>,
    /// `liveScanSeconds`, a number brought to an `i32`.
    pub live_scan_seconds: Option<i32>,
    /// `muleRegex`.
    pub mule_regex: Option<String>,
    /// `showMiscItems`.
    pub show_misc_items: Option<bool>,
    /// `datedCollections`.
    pub dated_collections: Option<bool>,
    /// `logLevel`.
    pub log_level: Option<String>,
    /// `gameKind`.
    pub game_kind: Option<String>,
    /// `hardcore`.
    pub hardcore: Option<bool>,
    /// `gameModeLocked`.
    pub game_mode_locked: Option<bool>,
    /// `maxFloatingCards`, a number brought to an `i32`.
    pub max_floating_cards: Option<i32>,
    /// `overlayOpacity`, a number brought to an `i32`.
    pub overlay_opacity: Option<i32>,
    /// `overlayStartWithGame`.
    pub overlay_start_with_game: Option<bool>,
    /// `overlayPlace`.
    pub overlay_place: Option<String>,
    /// `overlayShortcut`.
    pub overlay_shortcut: Option<String>,
    /// `backupEnabled`.
    pub backup_enabled: Option<bool>,
    /// `backupDir`.
    pub backup_dir: Option<String>,
    /// `backupOnStartup`.
    pub backup_on_startup: Option<bool>,
    /// `backupGameIntervalMinutes`, a number brought to an `i32`.
    pub backup_game_interval_minutes: Option<i32>,
    /// `backupDailyTime`.
    pub backup_daily_time: Option<String>,
    /// `backupGit`.
    pub backup_git: Option<bool>,
    /// `backupGitMessage`.
    pub backup_git_message: Option<String>,
    /// `backupGitSshKey`.
    pub backup_git_ssh_key: Option<String>,
    /// `backupKeptCopies`, a number brought to an `i32`.
    pub backup_kept_copies: Option<i32>,
}

/// Reading and writing of the settings.
pub trait SettingsStore {
    /// The values of the file: none if there is no file, an error (its reason, for the logs)
    /// if it cannot be read or is not a JSON object.
    fn load(&self) -> Result<Option<StoredSettings>, String>;

    /// Writes all the settings, replacing the file.
    fn save(&self, settings: &Settings) -> io::Result<()>;
}
