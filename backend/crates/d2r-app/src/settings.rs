//! Settings of the application: folder of the saves, language
//! of the interface and of the items, interval of the scan, continuous scan, pattern of the
//! mules, listing of the miscellaneous items and copy of the saves. The configured values (environment) are the defaults, the
//! file of the settings (`SettingsStore` port) wins over them, except for the folder of the
//! saves, where a configured folder wins over the file (`RG-REG-01`).
//!
//! There is no current language: setting the language of the interface changes
//! no global state, the language is passed as an argument to the use cases.

pub mod log_level;
pub mod mule_pattern;
pub mod overlay_place;
pub mod overlay_shortcut;
mod settings_error_reports;
pub mod settings_store;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use d2r_core::game_mode::GameMode;
use d2r_core::text::{not_blank, utf16_len};
use d2r_core::translations::text;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use regex::{Regex, RegexBuilder};
use thiserror::Error;

use crate::save_files::eq_ignore_case;
use crate::save_store::SaveStore;
use crate::settings::log_level::{LogLevel, LogLevelSwitch};
use crate::settings::overlay_place::OverlayPlace;
use crate::settings::overlay_shortcut::OverlayShortcut;
use crate::settings::settings_store::{SettingsStore, StoredSettings};

/// Highest interval of the automatic scan and of the copies while the game runs, in minutes.
pub const MAX_SCAN_INTERVAL: i32 = 24 * 60;
/// Highest interval of the continuous scan, in seconds.
pub const MAX_LIVE_SECONDS: i32 = 3600;
/// Lowest opacity of the overlay, in percent.
pub const MIN_OVERLAY_OPACITY: i32 = 10;
/// Highest opacity of the overlay, in percent: opaque.
pub const MAX_OVERLAY_OPACITY: i32 = 100;
/// Opacity of the overlay, in percent, by default.
const DEFAULT_OVERLAY_OPACITY: i32 = 50;
/// Language of the interface and of the items when none is configured, or when the
/// configured one is unknown.
pub const DEFAULT_LANGUAGE: Language = Language::En;
/// Names starting with « Mule » or « Toto ».
pub const DEFAULT_MULE_REGEX: &str = "^(Mule|Toto)";
/// Longest commit message, in UTF-16 units, like the `maxlength` of the interface.
pub const MAX_GIT_MESSAGE: usize = 200;
/// Number of dated backups kept of each game mode, by default.
pub const DEFAULT_KEPT_COPIES: u32 = 10;
/// Highest number of item cards shown at once by the interface, by default.
const DEFAULT_FLOATING_CARDS: u32 = 10;
/// Time of the daily copy when the configured one is invalid.
const DEFAULT_DAILY_TIME: TimeOfDay = TimeOfDay {
    hour: 22,
    minute: 0,
};

/// Values of the settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Folder of the saves.
    pub saves_dir: PathBuf,
    /// Language of the interface: texts of the site, locations, tabs, classes, error messages.
    pub language: Language,
    /// Language of the items: names, types, properties, set bonuses (text searched).
    pub item_language: Language,
    /// Interval of the automatic scan in minutes, 0 = disabled.
    pub scan_interval_minutes: i32,
    /// Continuous scan while the game runs, in seconds, 0 = disabled.
    pub live_scan_seconds: i32,
    /// Regular expression (case insensitive) recognizing a mule by its name, empty = no mules.
    pub mule_regex: String,
    /// Whether the miscellaneous items (potions, tomes, scrolls…) are listed in the item lists.
    pub show_misc_items: bool,
    /// Whether the dated collections are used. Turned off, the dated collection in progress
    /// and the trophies are kept as they are, and the scans record nothing in them.
    pub dated_collections: bool,
    /// Lowest level of the events written to the logs.
    pub log_level: LogLevel,
    /// Mode of the game shown: kind of game, softcore or hardcore.
    pub game_mode: GameMode,
    /// The mode shown is locked: a change of it is refused until it is unlocked.
    pub game_mode_locked: bool,
    /// Highest number of item cards the interface shows at once, at least 1. Only the file of
    /// the settings sets it: no update of the interface changes it.
    pub max_floating_cards: u32,
    /// Opacity of every surface of the overlay, in percent, [`MIN_OVERLAY_OPACITY`] to
    /// [`MAX_OVERLAY_OPACITY`].
    pub overlay_opacity: i32,
    /// Whether the overlay starts when the game starts and stops when it closes.
    pub overlay_start_with_game: bool,
    /// Where the band and the panel of the overlay sit at the top of the screen.
    pub overlay_place: OverlayPlace,
    /// Shortcut that opens and folds the overlay.
    pub overlay_shortcut: OverlayShortcut,
    /// Copy of the saves to a dated folder.
    pub backup: Backup,
}

/// The settings and their version, read together.
#[derive(Clone, Debug, PartialEq)]
pub struct VersionedSettings {
    /// The values of the settings.
    pub settings: Settings,
    /// Version of these values: 1 at start-up, 1 more at each change of the settings in
    /// memory. It is not written to the file of the settings.
    pub version: u64,
    /// Whether the folder of the saves is imposed at start-up by the configuration: it comes
    /// before the one of the file. It is not written to the file of the settings.
    pub saves_dir_imposed: bool,
}

/// Copy of the saves into `dir/YYYYMMDD` (only the new or modified files are copied).
#[derive(Clone, Debug, PartialEq)]
pub struct Backup {
    /// Copy enabled (a target folder is needed too).
    pub enabled: bool,
    /// Target folder, empty = no copy.
    pub dir: String,
    /// A copy when the backend starts.
    pub on_startup: bool,
    /// While the game runs: a copy when it starts, every N minutes and when it stops; 0 = none.
    pub game_interval_minutes: i32,
    /// Time of the daily copy (local time), none = no daily copy.
    pub daily_time: Option<TimeOfDay>,
    /// After each copy: commit of the saves folder, then push (see the business rules).
    pub git: bool,
    /// Template of the commit message: `{date}`, `{time}`, `{trigger}` are replaced.
    pub git_message: String,
    /// Private SSH key of the push (path as typed), empty = the ssh of the machine.
    pub git_ssh_key: String,
    /// Number of dated backups kept of each game mode after a copy, the oldest deleted; 0 =
    /// every backup kept.
    pub kept_copies: u32,
}

impl Backup {
    /// Whether the automatic copy is on: enabled, with a non-blank target folder.
    pub fn active(&self) -> bool {
        self.enabled && !self.dir.trim().is_empty()
    }

    /// Whether git runs after the copies: it follows the box of the automatic copy.
    pub fn git_active(&self) -> bool {
        self.enabled && self.git
    }
}

/// A time of the day, local time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeOfDay {
    /// Hour, 0 to 23.
    pub hour: u32,
    /// Minute, 0 to 59.
    pub minute: u32,
}

impl TimeOfDay {
    /// The time typed as `text`, `H:mm` or `HH:mm` (ASCII digits) once trimmed; none if it is
    /// not one.
    pub fn parse(text: &str) -> Option<TimeOfDay> {
        let time = DAILY_TIME.captures(text.trim())?;
        Some(TimeOfDay {
            hour: time[1].parse().ok()?,
            minute: time[2].parse().ok()?,
        })
    }
}

impl fmt::Display for TimeOfDay {
    /// The time as `HH:mm` (`07:05`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// Values configured by the environment (`D2R_…` variables), the defaults of the settings.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfiguredSettings {
    /// Folder of the saves, blank = the saved one, else detection.
    pub saves_dir: String,
    /// Language of the interface, blank = [`DEFAULT_LANGUAGE`] (see [`Language::parse`]).
    pub language: String,
    /// Language of the items, blank = [`DEFAULT_LANGUAGE`] (see [`Language::parse`]).
    pub item_language: String,
    /// Interval of the automatic scan, in minutes.
    pub scan_interval_minutes: i32,
    /// Pattern of the mules.
    pub mule_regex: String,
    /// Continuous scan, in seconds.
    pub live_scan_seconds: i32,
    /// Copy enabled.
    pub backup_enabled: bool,
    /// Target folder of the copies.
    pub backup_dir: String,
    /// A copy when the backend starts.
    pub backup_on_startup: bool,
    /// Interval of the copies while the game runs, in minutes.
    pub backup_game_interval_minutes: i32,
    /// Time of the daily copy.
    pub backup_daily_time: String,
    /// Commit and push after each copy.
    pub backup_git: bool,
    /// Template of the commit message, blank = the default one.
    pub backup_git_message: String,
}

impl Default for ConfiguredSettings {
    /// The defaults of the configuration: no folder, interface and items in English
    /// ([`DEFAULT_LANGUAGE`]), a scan every 10 minutes…
    fn default() -> Self {
        ConfiguredSettings {
            saves_dir: String::new(),
            language: DEFAULT_LANGUAGE.key().to_owned(),
            item_language: DEFAULT_LANGUAGE.key().to_owned(),
            scan_interval_minutes: 10,
            mule_regex: DEFAULT_MULE_REGEX.to_owned(),
            live_scan_seconds: 2,
            backup_enabled: false,
            backup_dir: String::new(),
            backup_on_startup: true,
            backup_game_interval_minutes: 30,
            backup_daily_time: DEFAULT_DAILY_TIME.to_string(),
            backup_git: false,
            backup_git_message: String::new(),
        }
    }
}

/// The switch of the level of the logs, shared between threads.
type LogLevels = Box<dyn LogLevelSwitch + Send + Sync>;

/// The settings, shared between threads, and their file.
pub struct AppSettings<S> {
    store: S,
    /// The settings and their version, changed together under the same lock.
    current: Mutex<VersionedSettings>,
    /// Where the level of the logs is applied, none = nowhere.
    log_levels: Option<LogLevels>,
    /// The configured settings, under those of the file, without folder of the saves.
    configured: Settings,
    /// The configured folder of the saves, which comes before the one of the file.
    configured_dir: Option<PathBuf>,
}

impl<S: SettingsStore> AppSettings<S> {
    /// The settings configured by `configured`, overridden by those of the file of `store`.
    /// Without a configured or saved folder of the saves, it is given by `detect_saves_dir`.
    pub fn new(
        configured: &ConfiguredSettings,
        store: S,
        detect_saves_dir: impl FnOnce() -> PathBuf,
    ) -> Self {
        let configured_dir =
            (!configured.saves_dir.trim().is_empty()).then(|| path_of(&configured.saves_dir));
        let settings = Settings {
            saves_dir: PathBuf::new(),
            language: start_up_language(&configured.language, "language", CONFIGURATION)
                .unwrap_or(DEFAULT_LANGUAGE),
            item_language: start_up_language(
                &configured.item_language,
                "itemLanguage",
                CONFIGURATION,
            )
            .unwrap_or(DEFAULT_LANGUAGE),
            scan_interval_minutes: clamp_interval(configured.scan_interval_minutes),
            live_scan_seconds: clamp_live(configured.live_scan_seconds),
            mule_regex: if is_valid_regex(&configured.mule_regex) {
                configured.mule_regex.trim().to_owned()
            } else {
                DEFAULT_MULE_REGEX.to_owned()
            },
            show_misc_items: false,
            dated_collections: true,
            log_level: LogLevel::default(),
            game_mode: GameMode::default(),
            game_mode_locked: false,
            max_floating_cards: DEFAULT_FLOATING_CARDS,
            overlay_opacity: DEFAULT_OVERLAY_OPACITY,
            overlay_start_with_game: true,
            overlay_place: OverlayPlace::default(),
            overlay_shortcut: OverlayShortcut::default(),
            backup: Backup {
                enabled: configured.backup_enabled,
                dir: configured.backup_dir.trim().to_owned(),
                on_startup: configured.backup_on_startup,
                game_interval_minutes: clamp_interval(configured.backup_game_interval_minutes),
                daily_time: daily_time(&configured.backup_daily_time)
                    .unwrap_or(Some(DEFAULT_DAILY_TIME)),
                git: configured.backup_git,
                // without a valid message, the default one of the final language (below)
                git_message: if is_valid_git_message(&configured.backup_git_message) {
                    configured.backup_git_message.trim().to_owned()
                } else {
                    String::new()
                },
                git_ssh_key: String::new(),
                kept_copies: DEFAULT_KEPT_COPIES,
            },
        };
        let (mut read, saved_dir) = read_from(&settings, &store);
        read.saves_dir = configured_dir
            .clone()
            .or(saved_dir)
            .unwrap_or_else(detect_saves_dir);
        let saves_dir_imposed = configured_dir.is_some();
        tracing::info!(
            "Saves folder: {}{}",
            read.saves_dir.display(),
            if saves_dir_imposed {
                " (given at the start)"
            } else {
                ""
            }
        );
        AppSettings {
            store,
            current: Mutex::new(VersionedSettings {
                settings: read,
                version: 1,
                saves_dir_imposed,
            }),
            log_levels: None,
            configured: settings,
            configured_dir,
        }
    }

    /// The same settings, whose level of the logs is applied by `switch`: at once, then after
    /// each change of the settings.
    #[must_use]
    pub fn applying_log_level(
        mut self,
        switch: impl LogLevelSwitch + Send + Sync + 'static,
    ) -> Self {
        switch.set(self.lock().settings.log_level);
        self.log_levels = Some(Box::new(switch));
        self
    }

    /// The current settings.
    pub fn current(&self) -> Settings {
        self.lock().settings.clone()
    }

    /// The current settings and their version, read together.
    pub fn versioned(&self) -> VersionedSettings {
        self.lock().clone()
    }

    /// Changes the settings given by `update` (absent = unchanged; a blank folder too, and any
    /// folder of the saves while one is configured) and writes them. Nothing changes if a value is refused. A write that fails is logged, and
    /// the changes are kept in memory.
    pub fn update(&self, update: &SettingsUpdate) -> Result<(), SettingsError> {
        let mut current = self.lock();
        check_version(update.settings_version, current.version)?;
        let before = current.settings.clone();
        let settings = &mut current.settings;
        // the lock of the update applies first
        let locked = update.game_mode_locked.unwrap_or(settings.game_mode_locked);
        let mode = settings.game_mode;
        if locked
            && (update.game_kind.is_some_and(|kind| kind != mode.game_kind)
                || update
                    .hardcore
                    .is_some_and(|hardcore| hardcore != mode.hardcore))
        {
            return Err(SettingsError::GameModeLocked);
        }
        if let Some(seconds) = update.live_scan_seconds
            && !(0..=MAX_LIVE_SECONDS).contains(&seconds)
        {
            return Err(SettingsError::LiveScanOutOfRange {
                max: MAX_LIVE_SECONDS,
            });
        }
        if let Some(regex) = &update.mule_regex {
            mule_regex(regex).map_err(|error| SettingsError::InvalidMuleRegex {
                description: error.to_string(),
            })?;
        }
        if let Some(percent) = update.overlay_opacity
            && !(MIN_OVERLAY_OPACITY..=MAX_OVERLAY_OPACITY).contains(&percent)
        {
            return Err(SettingsError::OverlayOpacityOutOfRange {
                min: MIN_OVERLAY_OPACITY,
                max: MAX_OVERLAY_OPACITY,
            });
        }
        if let Some(minutes) = update.scan_interval_minutes {
            if !(0..=MAX_SCAN_INTERVAL).contains(&minutes) {
                return Err(SettingsError::ScanIntervalOutOfRange {
                    max: MAX_SCAN_INTERVAL,
                });
            }
            settings.scan_interval_minutes = minutes;
        }
        if let Some(regex) = &update.mule_regex {
            settings.mule_regex = regex.trim().to_owned();
        }
        if let Some(seconds) = update.live_scan_seconds {
            settings.live_scan_seconds = seconds;
        }
        if let Some(dir) = update.saves_dir.as_deref().filter(|d| !d.trim().is_empty()) {
            let dir = local_path(dir);
            if self.configured_dir.is_none() {
                settings.saves_dir = dir;
            } else if dir != settings.saves_dir {
                tracing::info!("Change of the saves folder ignored: it was given at the start");
            }
        }
        if let Some(language) = update.language {
            // the default message follows the language; a custom one is kept
            if settings.backup.git_message == default_git_message(settings.language) {
                settings.backup.git_message = default_git_message(language).to_owned();
            }
            settings.language = language;
        }
        if let Some(language) = update.item_language {
            settings.item_language = language;
        }
        if let Some(show) = update.show_misc_items {
            settings.show_misc_items = show;
        }
        if let Some(on) = update.dated_collections
            && on != settings.dated_collections
        {
            settings.dated_collections = on;
            if on {
                tracing::info!("Dated collections turned on");
            } else {
                tracing::info!(
                    "Dated collections turned off: the dated collection in progress records \
                     nothing until they are turned on again"
                );
            }
        }
        if let Some(level) = update.log_level {
            settings.log_level = level;
        }
        if let Some(game_kind) = update.game_kind {
            settings.game_mode.game_kind = game_kind;
        }
        if let Some(hardcore) = update.hardcore {
            settings.game_mode.hardcore = hardcore;
        }
        if settings.game_mode != mode {
            tracing::info!("Game mode: {}", settings.game_mode);
        }
        if locked != settings.game_mode_locked {
            settings.game_mode_locked = locked;
            tracing::info!("Game mode {}", if locked { "locked" } else { "unlocked" });
        }
        if let Some(percent) = update.overlay_opacity
            && percent != settings.overlay_opacity
        {
            settings.overlay_opacity = percent;
            tracing::info!("Overlay opacity: {percent}%");
        }
        if let Some(start) = update.overlay_start_with_game
            && start != settings.overlay_start_with_game
        {
            settings.overlay_start_with_game = start;
            tracing::info!(
                "Start of the overlay with the game turned {}",
                if start { "on" } else { "off" }
            );
        }
        if let Some(place) = update.overlay_place
            && place != settings.overlay_place
        {
            settings.overlay_place = place;
            tracing::info!("Overlay place: {}", place.key());
        }
        if let Some(shortcut) = update.overlay_shortcut
            && shortcut != settings.overlay_shortcut
        {
            settings.overlay_shortcut = shortcut;
            tracing::info!("Overlay shortcut: {shortcut}");
        }
        let level = settings.log_level;
        self.save(&mut current, &before);
        if let Some(switch) = &self.log_levels {
            switch.set(level);
        }
        Ok(())
    }

    /// What `write` returns, run under the lock of the settings (no change of the settings
    /// crosses it), then the settings read again from the file of the store, which `write` may
    /// have replaced (an import of the data): the configured values under those of the file, a
    /// configured folder of the saves first, then the one of the file, then the current one.
    /// Their version goes up by 1 when they changed, and their level of the logs is applied.
    pub fn reloaded_after<T>(&self, write: impl FnOnce() -> T) -> T {
        let mut current = self.lock();
        let written = write();
        self.reload(&mut current);
        written
    }

    /// The settings of `current` read again from the file of the store (see `reloaded_after`).
    fn reload(&self, current: &mut VersionedSettings) {
        let (mut settings, saved_dir) = read_from(&self.configured, &self.store);
        settings.saves_dir = self
            .configured_dir
            .clone()
            .or(saved_dir)
            .unwrap_or_else(|| current.settings.saves_dir.clone());
        if settings != current.settings {
            current.version += 1;
            current.settings = settings;
        }
        if let Some(switch) = &self.log_levels {
            switch.set(current.settings.log_level);
        }
    }

    /// The current settings and their version, locked; a lock poisoned by a panic still gives
    /// them.
    fn lock(&self) -> MutexGuard<'_, VersionedSettings> {
        self.current.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes the settings of `current`, a failure logged, and adds 1 to their version if they
    /// differ from `before`, their values before the change. The number of floating cards, set
    /// only in the file, is read from it again first: a value typed there while the application
    /// runs is taken instead of overwritten. While a folder of the saves is configured, the
    /// file keeps the one it holds; it gets the configured one if it holds none.
    fn save(&self, current: &mut VersionedSettings, before: &Settings) {
        let mut file_dir = None;
        match self.store.load() {
            Ok(stored) => {
                let stored = stored.unwrap_or_default();
                apply_floating_cards(&mut current.settings, stored.max_floating_cards);
                file_dir = not_blank(stored.saves_dir);
            }
            Err(reason) => tracing::warn!(
                "Settings unreadable before their save, maxFloatingCards kept from memory: {reason}"
            ),
        }
        if current.settings != *before {
            current.version += 1;
        }
        let mut written = current.settings.clone();
        if self.configured_dir.is_some()
            && let Some(dir) = file_dir
        {
            // as the file writes it
            written.saves_dir = PathBuf::from(dir);
        }
        if let Err(error) = self.store.save(&written) {
            tracing::warn!("Could not save the settings: {error}");
        }
    }
}

impl<S: SettingsStore> AppSettings<S> {
    /// Changes the settings of the copy given by `update` (absent = unchanged) and writes
    /// them. Nothing changes if a value is refused; a write that fails is logged.
    pub fn update_backup(&self, update: &BackupUpdate) -> Result<(), SettingsError> {
        let mut current = self.lock();
        check_version(update.settings_version, current.version)?;
        let before = current.settings.clone();
        let settings = &mut current.settings;
        let backup = &settings.backup;
        if let Some(minutes) = update.game_interval_minutes
            && !(0..=MAX_SCAN_INTERVAL).contains(&minutes)
        {
            return Err(SettingsError::BackupIntervalOutOfRange {
                max: MAX_SCAN_INTERVAL,
            });
        }
        let kept_copies = update
            .kept_copies
            .map(|kept| u32::try_from(kept).map_err(|_| SettingsError::NegativeKeptCopies))
            .transpose()?;
        let daily = update
            .daily_time
            .as_deref()
            .map(|time| {
                daily_time(time).ok_or_else(|| SettingsError::InvalidDailyTime {
                    time: time.to_owned(),
                })
            })
            .transpose()?;
        if let Some(message) = update.git_message.as_deref()
            && !message.trim().is_empty()
            && !is_valid_git_message(message)
        {
            return Err(SettingsError::InvalidGitMessage {
                max: MAX_GIT_MESSAGE,
            });
        }
        let dir = update
            .dir
            .as_deref()
            .map_or_else(|| backup.dir.clone(), |dir| dir.trim().to_owned());
        let enabled = update.enabled.unwrap_or(backup.enabled);
        if enabled && dir.is_empty() {
            return Err(SettingsError::MissingBackupDir);
        }
        if !dir.is_empty() {
            let target = local_path(&dir);
            if !target.is_absolute() {
                return Err(SettingsError::RelativeBackupDir);
            }
            if is_inside(&target, &settings.saves_dir) {
                return Err(SettingsError::BackupDirInsideSaves);
            }
        }
        let default_message = default_git_message(settings.language);
        let backup = &mut settings.backup;
        backup.enabled = enabled;
        backup.dir = dir;
        if let Some(on_startup) = update.on_startup {
            backup.on_startup = on_startup;
        }
        if let Some(minutes) = update.game_interval_minutes {
            backup.game_interval_minutes = minutes;
        }
        if let Some(time) = daily {
            backup.daily_time = time;
        }
        if let Some(git) = update.git {
            backup.git = git;
        }
        if let Some(message) = &update.git_message {
            // blank message: back to the default one
            backup.git_message = if message.trim().is_empty() {
                default_message.to_owned()
            } else {
                message.trim().to_owned()
            };
        }
        if let Some(key) = &update.git_ssh_key {
            backup.git_ssh_key = key.trim().to_owned();
        }
        if let Some(kept) = kept_copies {
            backup.kept_copies = kept;
        }
        self.save(&mut current, &before);
        Ok(())
    }
}

/// Changes of the settings of the copy (**Backups** tab), absent = unchanged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BackupUpdate {
    /// Automatic copy enabled; needs a target folder.
    pub enabled: Option<bool>,
    /// Target folder, as typed: absolute, outside the folder of the saves; trimmed.
    pub dir: Option<String>,
    /// A copy when the backend starts.
    pub on_startup: Option<bool>,
    /// Interval of the copies while the game runs, 0 to [`MAX_SCAN_INTERVAL`] minutes.
    pub game_interval_minutes: Option<i32>,
    /// Time of the daily copy, `H:mm` or `HH:mm`; blank = none.
    pub daily_time: Option<String>,
    /// Commit and push after each copy.
    pub git: Option<bool>,
    /// Template of the commit message; blank = the default one.
    pub git_message: Option<String>,
    /// Private SSH key of the push, trimmed; empty = the ssh of the machine.
    pub git_ssh_key: Option<String>,
    /// Number of dated backups kept of each game mode, 0 = all; refused if negative.
    pub kept_copies: Option<i32>,
    /// Version of the settings this change was made on: refused if they are no longer at it;
    /// absent = not checked.
    pub settings_version: Option<u64>,
}

/// Changes of the settings of the interface (⚙ Settings and **Scans** tab), absent =
/// unchanged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsUpdate {
    /// Folder of the saves, as typed (see [`local_path`]); blank = unchanged.
    pub saves_dir: Option<String>,
    /// Language of the interface (see [`language_update`]).
    pub language: Option<Language>,
    /// Language of the items (see [`language_update`]).
    pub item_language: Option<Language>,
    /// Interval of the automatic scan, 0 to [`MAX_SCAN_INTERVAL`] minutes.
    pub scan_interval_minutes: Option<i32>,
    /// Pattern of the mules, trimmed.
    pub mule_regex: Option<String>,
    /// Continuous scan, 0 to [`MAX_LIVE_SECONDS`] seconds.
    pub live_scan_seconds: Option<i32>,
    /// Whether the miscellaneous items are listed.
    pub show_misc_items: Option<bool>,
    /// Whether the dated collections are used.
    pub dated_collections: Option<bool>,
    /// Lowest level of the events written to the logs (see [`log_level_update`]).
    pub log_level: Option<LogLevel>,
    /// Kind of game of the mode shown (see [`game_kind_update`]).
    pub game_kind: Option<GameKind>,
    /// Hardcore mode shown (otherwise softcore).
    pub hardcore: Option<bool>,
    /// Lock of the mode shown, applied before the mode of the same update.
    pub game_mode_locked: Option<bool>,
    /// Opacity of the overlay, [`MIN_OVERLAY_OPACITY`] to [`MAX_OVERLAY_OPACITY`] percent.
    pub overlay_opacity: Option<i32>,
    /// Whether the overlay starts and stops with the game.
    pub overlay_start_with_game: Option<bool>,
    /// Place of the overlay at the top of the screen (see [`overlay_place_update`]).
    pub overlay_place: Option<OverlayPlace>,
    /// Shortcut of the overlay (see [`overlay_shortcut_update`]).
    pub overlay_shortcut: Option<OverlayShortcut>,
    /// Version of the settings this change was made on: refused if they are no longer at it;
    /// absent = not checked.
    pub settings_version: Option<u64>,
}

/// A refused change of the settings. Its `Display` is an English text for the logs.
#[derive(Clone, Debug, PartialEq, Error)]
pub enum SettingsError {
    /// The continuous scan is not between 0 and `max` seconds.
    #[error("continuous scan must be between 0 and {max} seconds")]
    LiveScanOutOfRange {
        /// Highest value.
        max: i32,
    },
    /// The pattern of the mules is not a valid regular expression.
    #[error("invalid mule pattern: {description}")]
    InvalidMuleRegex {
        /// Description of the error given by the `regex` crate.
        description: String,
    },
    /// The interval of the scan is not between 0 and `max` minutes.
    #[error("scan interval must be between 0 and {max} minutes")]
    ScanIntervalOutOfRange {
        /// Highest value.
        max: i32,
    },
    /// The opacity of the overlay is not between `min` and `max` percent.
    #[error("overlay opacity must be between {min} and {max} percent")]
    OverlayOpacityOutOfRange {
        /// Lowest value.
        min: i32,
        /// Highest value.
        max: i32,
    },
    /// The interval of the copies while the game runs is not between 0 and `max` minutes.
    #[error("backup interval while the game runs must be between 0 and {max} minutes")]
    BackupIntervalOutOfRange {
        /// Highest value.
        max: i32,
    },
    /// The number of backups kept is negative.
    #[error("the number of backups kept cannot be negative")]
    NegativeKeptCopies,
    /// The time of the daily copy is not `HH:mm`.
    #[error("invalid daily backup time '{time}' (HH:mm expected)")]
    InvalidDailyTime {
        /// The time as typed.
        time: String,
    },
    /// The commit message is not one line of at most `max` characters.
    #[error("the commit message must be one line of at most {max} characters")]
    InvalidGitMessage {
        /// Longest message.
        max: usize,
    },
    /// The automatic copy is enabled without a target folder.
    #[error("automatic backup enabled without a backup folder")]
    MissingBackupDir,
    /// The target folder of the copies is not an absolute path.
    #[error("the backup folder is not an absolute path")]
    RelativeBackupDir,
    /// The target folder of the copies is in the folder of the saves.
    #[error("the backup folder is inside the saves folder")]
    BackupDirInsideSaves,
    /// The language is not exactly the key of a language (`Language::ALL`).
    #[error(
        "unknown language '{value}' (accepted codes: {})",
        Language::accepted_keys()
    )]
    UnknownLanguage {
        /// The value as typed.
        value: String,
    },
    /// The level of the logs is not exactly the key of a level (`LogLevel::ALL`).
    #[error(
        "unknown log level '{value}' (accepted values: {})",
        LogLevel::accepted_keys()
    )]
    UnknownLogLevel {
        /// The value as typed.
        value: String,
    },
    /// The kind of game is not exactly the key of a kind (`GameKind::ALL`).
    #[error(
        "unknown game kind '{value}' (accepted values: {})",
        GameKind::accepted_keys()
    )]
    UnknownGameKind {
        /// The value as typed.
        value: String,
    },
    /// The place of the overlay is not exactly the key of a place (`OverlayPlace::ALL`).
    #[error(
        "unknown overlay place '{value}' (accepted values: {})",
        OverlayPlace::accepted_keys()
    )]
    UnknownOverlayPlace {
        /// The value as typed.
        value: String,
    },
    /// The shortcut of the overlay is not exactly the text of a shortcut
    /// ([`OverlayShortcut::parse`]).
    #[error("invalid overlay shortcut '{value}'")]
    InvalidOverlayShortcut {
        /// The value as typed.
        value: String,
    },
    /// The mode shown is locked, and the update would change it.
    #[error("the game mode is locked")]
    GameModeLocked,
    /// The change was made on a version of the settings they are no longer at.
    #[error(
        "the settings changed since they were read (version {sent} sent, version {current} current)"
    )]
    SettingsChanged {
        /// The version the change was made on.
        sent: u64,
        /// The current version.
        current: u64,
    },
}

/// Refuses a change made on the version `sent` of the settings (absent = not checked) when
/// they are at another version, `current`; the refusal is logged.
pub fn check_version(sent: Option<u64>, current: u64) -> Result<(), SettingsError> {
    match sent {
        Some(sent) if sent != current => {
            let error = SettingsError::SettingsChanged { sent, current };
            tracing::info!("Settings change refused: {error}");
            Err(error)
        }
        _ => Ok(()),
    }
}

/// Folder of the saves of the game in `Saved Games`.
const GAME_FOLDER: &str = "Diablo II Resurrected";

/// Looks for the folder of the saves of the game: in the Windows profile (`USERPROFILE`,
/// if set), then in the home folder; failing that, the one of the home folder. The folders
/// of the Windows users seen from WSL (`/mnt/c/Users`) are not looked at: the backend runs
/// on Windows only.
pub fn detect_saves_dir(
    store: &dyn SaveStore,
    user_profile: Option<&Path>,
    user_home: &Path,
) -> PathBuf {
    let game = |user: &Path| user.join("Saved Games").join(GAME_FOLDER);
    let home = game(user_home);
    user_profile
        .map(game)
        .into_iter()
        .chain([home.clone()])
        .find(|dir| store.is_directory(dir))
        .unwrap_or(home)
}

/// A path typed by the user, trimmed (`RG-REG-02`). The backend runs on Windows only: the
/// path is kept as typed, a Windows path `F:\folder` is not turned into a WSL path.
pub fn local_path(path: &str) -> PathBuf {
    path_of(path.trim())
}

/// A language typed for a change of the settings: `None` (unchanged) if blank, otherwise the
/// language whose key it is exactly ([`Language::from_key`]); any other value is refused.
pub fn language_update(value: &str) -> Result<Option<Language>, SettingsError> {
    keyed_update(value, Language::from_key, |value| {
        SettingsError::UnknownLanguage { value }
    })
}

/// A level of the logs typed for a change of the settings: `None` (unchanged) if blank,
/// otherwise the level whose key it is exactly ([`LogLevel::from_key`]); any other value is
/// refused.
pub fn log_level_update(value: &str) -> Result<Option<LogLevel>, SettingsError> {
    keyed_update(value, LogLevel::from_key, |value| {
        SettingsError::UnknownLogLevel { value }
    })
}

/// A kind of game typed for a change of the settings: `None` (unchanged) if blank, otherwise
/// the kind whose key it is exactly ([`GameKind::from_key`]); any other value is refused.
pub fn game_kind_update(value: &str) -> Result<Option<GameKind>, SettingsError> {
    keyed_update(value, GameKind::from_key, |value| {
        SettingsError::UnknownGameKind { value }
    })
}

/// A place of the overlay typed for a change of the settings: `None` (unchanged) if blank,
/// otherwise the place whose key it is exactly ([`OverlayPlace::from_key`]); any other value is
/// refused.
pub fn overlay_place_update(value: &str) -> Result<Option<OverlayPlace>, SettingsError> {
    keyed_update(value, OverlayPlace::from_key, |value| {
        SettingsError::UnknownOverlayPlace { value }
    })
}

/// A shortcut of the overlay typed for a change of the settings: `None` (unchanged) if blank,
/// otherwise the shortcut whose text it is exactly ([`OverlayShortcut::parse`]); any other
/// value is refused.
pub fn overlay_shortcut_update(value: &str) -> Result<Option<OverlayShortcut>, SettingsError> {
    keyed_update(value, OverlayShortcut::parse, |value| {
        SettingsError::InvalidOverlayShortcut { value }
    })
}

/// A value typed for a change of the settings, chosen by its key: `None` (unchanged) if
/// blank, otherwise the value `from_key` finds for it; any other value is refused with the
/// error `unknown` builds from the value as typed.
fn keyed_update<T>(
    value: &str,
    from_key: fn(&str) -> Option<T>,
    unknown: fn(String) -> SettingsError,
) -> Result<Option<T>, SettingsError> {
    if value.trim().is_empty() {
        return Ok(None);
    }
    from_key(value)
        .map(Some)
        .ok_or_else(|| unknown(value.to_owned()))
}

/// Source of the configured settings, in the warnings of [`start_up_language`].
const CONFIGURATION: &str = "the configuration";
/// Source of the saved settings, in the warnings of [`start_up_language`].
const SETTINGS_FILE: &str = "the settings file";

/// The language of `setting` read at start-up from `source`: none if `value` is blank,
/// otherwise [`Language::parse`]; an unknown value is [`DEFAULT_LANGUAGE`], with a warning.
fn start_up_language(value: &str, setting: &str, source: &str) -> Option<Language> {
    if value.trim().is_empty() {
        return None;
    }
    Some(Language::parse(value).unwrap_or_else(|| {
        tracing::warn!(
            "Unknown language '{value}' for the setting {setting} of {source}, English used"
        );
        DEFAULT_LANGUAGE
    }))
}

/// Old key of Reign of the Warlock in the file, read as [`GameKind::Warlock`]: the next save
/// of the settings writes its current key.
const OLD_WARLOCK_KEY: &str = "warlock";

/// The settings `configured` overridden by those of the file of `store`, and the folder of the
/// saves of the file, if any; an unreadable file is logged and leaves the configured ones.
fn read_from(configured: &Settings, store: &impl SettingsStore) -> (Settings, Option<PathBuf>) {
    let mut settings = configured.clone();
    let saved_dir = match store.load() {
        Ok(Some(stored)) => apply(&mut settings, stored),
        Ok(None) => None,
        Err(reason) => {
            tracing::warn!("Unreadable settings: {reason}");
            None
        }
    };
    // no message, or the default one of a language: the default one of the language (in
    // memory; the file follows at its next write)
    let message = &settings.backup.git_message;
    if message.is_empty()
        || Language::ALL
            .map(default_git_message)
            .contains(&message.as_str())
    {
        settings.backup.git_message = default_git_message(settings.language).to_owned();
    }
    (settings, saved_dir)
}

/// Applies the number of floating cards of the file to `settings`: absent = unchanged, zero or
/// a negative number = one card.
fn apply_floating_cards(settings: &mut Settings, stored: Option<i32>) {
    if let Some(cards) = stored {
        settings.max_floating_cards = u32::try_from(cards).unwrap_or(0).max(1);
    }
}

/// Applies the valid values of the file to `settings`, and returns its non-blank folder of
/// the saves.
fn apply(settings: &mut Settings, stored: StoredSettings) -> Option<PathBuf> {
    // a blank language keeps the configured one, like an absent one
    let language = |value: Option<String>, setting| {
        value.and_then(|value| start_up_language(&value, setting, SETTINGS_FILE))
    };
    if let Some(language) = language(stored.language, "language") {
        settings.language = language;
    }
    if let Some(language) = language(stored.item_language, "itemLanguage") {
        settings.item_language = language;
    }
    if let Some(minutes) = stored.scan_interval_minutes {
        settings.scan_interval_minutes = clamp_interval(minutes);
    }
    if let Some(seconds) = stored.live_scan_seconds {
        settings.live_scan_seconds = clamp_live(seconds);
    }
    if let Some(show) = stored.show_misc_items {
        settings.show_misc_items = show;
    }
    if let Some(on) = stored.dated_collections {
        settings.dated_collections = on;
    }
    if let Some(key) = stored.log_level {
        match LogLevel::from_key(&key) {
            Some(level) => settings.log_level = level,
            None => tracing::warn!("Unknown log level ignored: {key}"),
        }
    }
    if let Some(key) = stored.game_kind {
        match GameKind::from_key(&key) {
            Some(game_kind) => settings.game_mode.game_kind = game_kind,
            None if key == OLD_WARLOCK_KEY => {
                settings.game_mode.game_kind = GameKind::Warlock;
                tracing::info!(
                    "The old game kind {key} of the settings is read as {}",
                    GameKind::Warlock.key()
                );
            }
            None => tracing::warn!("Unknown game kind ignored: {key}"),
        }
    }
    if let Some(hardcore) = stored.hardcore {
        settings.game_mode.hardcore = hardcore;
    }
    if let Some(locked) = stored.game_mode_locked {
        settings.game_mode_locked = locked;
    }
    apply_floating_cards(settings, stored.max_floating_cards);
    if let Some(percent) = stored.overlay_opacity {
        settings.overlay_opacity = percent.clamp(MIN_OVERLAY_OPACITY, MAX_OVERLAY_OPACITY);
    }
    if let Some(start) = stored.overlay_start_with_game {
        settings.overlay_start_with_game = start;
    }
    if let Some(key) = stored.overlay_place {
        match OverlayPlace::from_key(&key) {
            Some(place) => settings.overlay_place = place,
            None => tracing::warn!("Unknown overlay place ignored: {key}"),
        }
    }
    if let Some(text) = stored.overlay_shortcut {
        match OverlayShortcut::parse(&text) {
            Some(shortcut) => settings.overlay_shortcut = shortcut,
            None => tracing::warn!("Unknown overlay shortcut ignored: {text}"),
        }
    }
    let backup = &mut settings.backup;
    if let Some(enabled) = stored.backup_enabled {
        backup.enabled = enabled;
    }
    if let Some(dir) = stored.backup_dir {
        backup.dir = dir.trim().to_owned();
    }
    if let Some(on_startup) = stored.backup_on_startup {
        backup.on_startup = on_startup;
    }
    if let Some(minutes) = stored.backup_game_interval_minutes {
        backup.game_interval_minutes = clamp_interval(minutes);
    }
    if let Some(time) = stored.backup_daily_time.as_deref().and_then(daily_time) {
        backup.daily_time = time;
    }
    if let Some(git) = stored.backup_git {
        backup.git = git;
    }
    if let Some(message) = stored
        .backup_git_message
        .filter(|m| is_valid_git_message(m))
    {
        backup.git_message = message.trim().to_owned();
    }
    if let Some(key) = stored.backup_git_ssh_key {
        backup.git_ssh_key = key.trim().to_owned();
    }
    if let Some(kept) = stored.backup_kept_copies {
        // a negative number: every backup kept
        backup.kept_copies = u32::try_from(kept).unwrap_or(0);
    }
    if let Some(regex) = stored.mule_regex {
        if is_valid_regex(&regex) {
            settings.mule_regex = regex.trim().to_owned();
        } else {
            tracing::warn!("Invalid mule pattern ignored: {regex}");
        }
    }
    not_blank(stored.saves_dir).map(|dir| path_of(&dir))
}

/// A path with its redundant and trailing separators removed, the separators of the system.
fn path_of(path: &str) -> PathBuf {
    Path::new(path).components().collect()
}

/// Interval in minutes brought within 0 and [`MAX_SCAN_INTERVAL`].
fn clamp_interval(minutes: i32) -> i32 {
    minutes.clamp(0, MAX_SCAN_INTERVAL)
}

/// Continuous scan in seconds brought within 0 and [`MAX_LIVE_SECONDS`].
fn clamp_live(seconds: i32) -> i32 {
    seconds.clamp(0, MAX_LIVE_SECONDS)
}

/// Whether `regex`, trimmed, is a valid case insensitive pattern for the `regex` crate.
///
/// A pattern with a lookaround or a back-reference, which the `regex` crate does not
/// support, is refused (decision of the user, 2026-12-09; earlier versions accepted it).
fn is_valid_regex(regex: &str) -> bool {
    mule_regex(regex).is_ok()
}

/// The pattern of the mules `regex`, trimmed, case insensitive.
fn mule_regex(regex: &str) -> Result<Regex, regex::Error> {
    RegexBuilder::new(regex.trim())
        .case_insensitive(true)
        .build()
}

/// The time of the daily copy typed as `text`: `Some(None)` if it is blank (daily copy
/// disabled), `Some(time)` for a time (see [`TimeOfDay::parse`]), none if it is neither.
fn daily_time(text: &str) -> Option<Option<TimeOfDay>> {
    if text.trim().is_empty() {
        Some(None)
    } else {
        TimeOfDay::parse(text).map(Some)
    }
}

/// The text of the time of the daily copy, `HH:mm` (`07:05`), as served and saved; empty if
/// there is no daily copy.
pub fn daily_time_text(time: Option<TimeOfDay>) -> String {
    time.map(|time| time.to_string()).unwrap_or_default()
}

/// Whether `path` is `folder` or inside it, both made absolute, regardless of case like a
/// Windows path.
pub(crate) fn is_inside(path: &Path, folder: &Path) -> bool {
    let (path, folder) = (absolute(path), absolute(folder));
    let mut components = path.components();
    folder.components().all(|part| {
        components.next().is_some_and(|other| {
            eq_ignore_case(
                &part.as_os_str().to_string_lossy(),
                &other.as_os_str().to_string_lossy(),
            )
        })
    })
}

/// `path` made absolute against the current folder, without `.` nor `..`; an empty path stays
/// empty.
pub(crate) fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_default()
}

/// `HH:mm` of a daily copy, the hour on one or two digits.
static DAILY_TIME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^([01]?[0-9]|2[0-3]):([0-5][0-9])$").expect("valid pattern"));

/// The default template of the commit message in `language`: « Sauvegarde D2R du {date} à
/// {time} ({trigger}) » in French.
pub fn default_git_message(language: Language) -> &'static str {
    text(language, "git.defaultMessage")
}

/// Whether a commit message is one non-blank line of at most [`MAX_GIT_MESSAGE`] UTF-16
/// units once trimmed.
pub fn is_valid_git_message(message: &str) -> bool {
    !message.trim().is_empty()
        && utf16_len(message.trim()) <= MAX_GIT_MESSAGE
        && !message.contains(['\n', '\r'])
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::panic::{self, AssertUnwindSafe};
    use std::path::PathBuf;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind::{self, Expansion, Warlock};
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{
        AppSettings, Backup, BackupUpdate, ConfiguredSettings, DEFAULT_MULE_REGEX, MAX_GIT_MESSAGE,
        MAX_LIVE_SECONDS, MAX_SCAN_INTERVAL, Settings, SettingsError, SettingsUpdate, TimeOfDay,
        VersionedSettings, daily_time_text, detect_saves_dir, game_kind_update,
        is_valid_git_message, language_update, local_path, log_level_update, overlay_place_update,
        overlay_shortcut_update,
    };
    use crate::settings::log_level::LogLevel;
    use crate::settings::overlay_place::OverlayPlace;
    use crate::settings::overlay_shortcut::OverlayShortcut;
    use crate::settings::settings_store::{SettingsStore, StoredSettings};
    use crate::testing::log_capture::captured;
    use crate::testing::log_levels::FakeLogLevels;
    use crate::testing::save_store::{FakeStore, saves};
    use crate::testing::settings_store::FakeSettingsStore;

    /// Folder found by the detection.
    /// The default commit message of the French interface.
    const FRENCH_MESSAGE: &str = "Sauvegarde D2R du {date} à {time} ({trigger})";

    /// The default commit message of the English interface.
    const ENGLISH_MESSAGE: &str = "D2R backup of {date} at {time} ({trigger})";

    fn detected() -> PathBuf {
        PathBuf::from("detected")
    }

    /// The shortcut of the overlay whose text is `text`.
    fn shortcut(text: &str) -> OverlayShortcut {
        OverlayShortcut::parse(text).expect("a shortcut")
    }

    /// The time `hour:minute`.
    fn at(hour: u32, minute: u32) -> Option<TimeOfDay> {
        Some(TimeOfDay { hour, minute })
    }

    /// The default configured values, with a folder.
    fn configured(saves_dir: &str) -> ConfiguredSettings {
        ConfiguredSettings {
            saves_dir: saves_dir.to_owned(),
            language: "fr".to_owned(),
            item_language: "en".to_owned(),
            scan_interval_minutes: 10,
            mule_regex: "^(Mule|Toto)".to_owned(),
            live_scan_seconds: 2,
            backup_enabled: false,
            backup_dir: String::new(),
            backup_on_startup: true,
            backup_game_interval_minutes: 30,
            backup_daily_time: "22:00".to_owned(),
            backup_git: false,
            backup_git_message: String::new(),
        }
    }

    fn settings(configured: &ConfiguredSettings, store: &FakeSettingsStore) -> Settings {
        AppSettings::new(configured, store.clone(), detected).current()
    }

    fn default_backup() -> Backup {
        Backup {
            enabled: false,
            dir: String::new(),
            on_startup: true,
            game_interval_minutes: 30,
            daily_time: at(22, 0),
            git: false,
            git_message: FRENCH_MESSAGE.to_owned(),
            git_ssh_key: String::new(),
            kept_copies: 10,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_defaults_are_those_of_the_configuration() {
        // the interface and the items in English
        let english = ConfiguredSettings {
            language: "en".to_owned(),
            ..configured("")
        };
        assert_eq!(ConfiguredSettings::default(), english);
    }

    #[tag(unit)]
    #[test]
    fn by_default_the_interface_and_the_items_are_in_english() {
        let settings = settings(&ConfiguredSettings::default(), &FakeSettingsStore::empty());
        assert_eq!((settings.language, settings.item_language), (En, En));
        assert_eq!(settings.backup.git_message, ENGLISH_MESSAGE);
    }

    #[tag(unit)]
    #[test]
    fn a_configured_language_is_read_regardless_of_case_surrounding_spaces_and_region() {
        let configured = ConfiguredSettings {
            language: " FR-ca ".to_owned(),
            item_language: "fr_FR".to_owned(),
            ..configured("saves")
        };
        let (settings, logged) = captured(|| settings(&configured, &FakeSettingsStore::empty()));
        assert_eq!((settings.language, settings.item_language), (Fr, Fr));
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "Saves folder: saves (given at the start)".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_configured_language_is_english_with_a_warning_naming_the_setting() {
        let configured = ConfiguredSettings {
            language: "français".to_owned(),
            item_language: "de".to_owned(),
            ..configured("saves")
        };
        let (settings, logged) = captured(|| settings(&configured, &FakeSettingsStore::empty()));
        assert_eq!((settings.language, settings.item_language), (En, En));
        assert_eq!(settings.backup.git_message, ENGLISH_MESSAGE);
        let warning = |text: &str| (Level::WARN, text.to_owned());
        assert_eq!(
            logged,
            [
                warning(
                    "Unknown language 'français' for the setting language of the configuration, English used"
                ),
                warning(
                    "Unknown language 'de' for the setting itemLanguage of the configuration, English used"
                ),
                (
                    Level::INFO,
                    "Saves folder: saves (given at the start)".to_owned()
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_blank_configured_language_is_english_without_a_warning() {
        let configured = ConfiguredSettings {
            language: " ".to_owned(),
            item_language: String::new(),
            ..configured("saves")
        };
        let (settings, logged) = captured(|| settings(&configured, &FakeSettingsStore::empty()));
        assert_eq!((settings.language, settings.item_language), (En, En));
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "Saves folder: saves (given at the start)".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_language_of_the_file_is_english_with_a_warning_naming_the_setting() {
        let store = FakeSettingsStore::holding(StoredSettings {
            language: Some("fraise".to_owned()),
            item_language: Some("DE".to_owned()),
            ..StoredSettings::default()
        });
        // configured in French: an unknown value of the file is still English
        let configured = ConfiguredSettings {
            language: "fr".to_owned(),
            item_language: "fr".to_owned(),
            ..configured("saves")
        };
        let (settings, logged) = captured(|| settings(&configured, &store));
        assert_eq!((settings.language, settings.item_language), (En, En));
        let warning = |text: &str| (Level::WARN, text.to_owned());
        assert_eq!(
            logged,
            [
                warning(
                    "Unknown language 'fraise' for the setting language of the settings file, English used"
                ),
                warning(
                    "Unknown language 'DE' for the setting itemLanguage of the settings file, English used"
                ),
                (
                    Level::INFO,
                    "Saves folder: saves (given at the start)".to_owned()
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_language_of_the_file_is_read_regardless_of_case_surrounding_spaces_and_region() {
        let store = FakeSettingsStore::holding(StoredSettings {
            language: Some(" FR-ca ".to_owned()),
            item_language: Some("En_us".to_owned()),
            ..StoredSettings::default()
        });
        let configured = ConfiguredSettings {
            language: "en".to_owned(),
            item_language: "fr".to_owned(),
            ..configured("saves")
        };
        let (settings, logged) = captured(|| settings(&configured, &store));
        assert_eq!((settings.language, settings.item_language), (Fr, En));
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "Saves folder: saves (given at the start)".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_configured_values_are_the_settings_without_file_and_nothing_is_written() {
        let store = FakeSettingsStore::empty();
        assert_eq!(
            settings(&configured("saves"), &store),
            Settings {
                saves_dir: PathBuf::from("saves"),
                language: Fr,
                item_language: En,
                scan_interval_minutes: 10,
                live_scan_seconds: 2,
                mule_regex: "^(Mule|Toto)".to_owned(),
                show_misc_items: false,
                dated_collections: true,
                log_level: LogLevel::Info,
                game_mode: GameMode::new(Warlock, false),
                game_mode_locked: false,
                max_floating_cards: 10,
                overlay_opacity: 50,
                overlay_start_with_game: true,
                overlay_place: OverlayPlace::Centre,
                overlay_shortcut: shortcut("Ctrl+Space"),
                backup: default_backup(),
            }
        );
        assert_eq!(store.saved(), []);
    }

    #[tag(unit)]
    #[test]
    fn invalid_configured_values_fall_back_to_the_defaults() {
        let configured = ConfiguredSettings {
            language: "de".to_owned(),
            item_language: " ".to_owned(),
            scan_interval_minutes: 99999,
            mule_regex: "(".to_owned(),
            live_scan_seconds: -5,
            backup_game_interval_minutes: -1,
            backup_daily_time: "25:00".to_owned(),
            backup_git_message: "two\nlines".to_owned(),
            ..configured("saves")
        };
        let settings = settings(&configured, &FakeSettingsStore::empty());
        assert_eq!(settings.language, En);
        assert_eq!(settings.item_language, En);
        assert_eq!(settings.scan_interval_minutes, MAX_SCAN_INTERVAL);
        assert_eq!(settings.live_scan_seconds, 0);
        assert_eq!(settings.mule_regex, DEFAULT_MULE_REGEX);
        assert_eq!(settings.backup.game_interval_minutes, 0);
        assert_eq!(settings.backup.daily_time, at(22, 0));
        // the default message of the language, English here
        assert_eq!(settings.backup.git_message, ENGLISH_MESSAGE);
    }

    #[tag(unit)]
    #[test]
    fn valid_configured_values_are_kept_trimmed_and_the_daily_time_normalized() {
        let configured = ConfiguredSettings {
            saves_dir: "dir/saves/".to_owned(),
            language: "en".to_owned(),
            item_language: "fr".to_owned(),
            scan_interval_minutes: MAX_SCAN_INTERVAL,
            mule_regex: " ^Stock ".to_owned(),
            live_scan_seconds: MAX_LIVE_SECONDS,
            backup_enabled: true,
            backup_dir: " /copies ".to_owned(),
            backup_on_startup: false,
            backup_game_interval_minutes: 45,
            backup_daily_time: " 7:05 ".to_owned(),
            backup_git: true,
            backup_git_message: " Copie {date} ".to_owned(),
        };
        assert_eq!(
            settings(&configured, &FakeSettingsStore::empty()),
            Settings {
                saves_dir: PathBuf::from("dir").join("saves"),
                language: En,
                item_language: Fr,
                scan_interval_minutes: MAX_SCAN_INTERVAL,
                live_scan_seconds: MAX_LIVE_SECONDS,
                mule_regex: "^Stock".to_owned(),
                show_misc_items: false,
                dated_collections: true,
                log_level: LogLevel::Info,
                game_mode: GameMode::new(Warlock, false),
                game_mode_locked: false,
                max_floating_cards: 10,
                overlay_opacity: 50,
                overlay_start_with_game: true,
                overlay_place: OverlayPlace::Centre,
                overlay_shortcut: shortcut("Ctrl+Space"),
                backup: Backup {
                    enabled: true,
                    dir: "/copies".to_owned(),
                    on_startup: false,
                    game_interval_minutes: 45,
                    daily_time: at(7, 5),
                    git: true,
                    git_message: "Copie {date}".to_owned(),
                    git_ssh_key: String::new(),
                    kept_copies: 10,
                },
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_configured_folder_loses_its_redundant_separators() {
        let settings = settings(&configured("dir//saves/"), &FakeSettingsStore::empty());
        assert_eq!(
            settings.saves_dir.as_os_str(),
            PathBuf::from("dir").join("saves").as_os_str()
        );
    }

    #[tag(unit)]
    #[test]
    fn a_blank_daily_time_disables_the_daily_copy_and_the_limits_are_accepted() {
        let configured = ConfiguredSettings {
            scan_interval_minutes: 0,
            live_scan_seconds: 0,
            backup_game_interval_minutes: MAX_SCAN_INTERVAL,
            backup_daily_time: " ".to_owned(),
            ..configured("saves")
        };
        let settings = settings(&configured, &FakeSettingsStore::empty());
        assert_eq!(settings.scan_interval_minutes, 0);
        assert_eq!(settings.live_scan_seconds, 0);
        assert_eq!(settings.backup.game_interval_minutes, MAX_SCAN_INTERVAL);
        assert_eq!(settings.backup.daily_time, None);
    }

    #[tag(unit)]
    #[test]
    fn without_configured_or_saved_folder_the_detected_one_is_used() {
        let ((), logged) = captured(|| {
            let settings = settings(&configured(" "), &FakeSettingsStore::empty());
            assert_eq!(settings.saves_dir, detected());
        });
        assert_eq!(logged, [(Level::INFO, "Saves folder: detected".to_owned())]);
    }

    #[tag(unit)]
    #[test]
    fn the_values_of_the_file_win_over_the_configured_ones_and_the_daily_time_is_normalized() {
        let store = FakeSettingsStore::holding(StoredSettings {
            saves_dir: Some("saved".to_owned()),
            language: Some("en".to_owned()),
            item_language: Some("fr".to_owned()),
            scan_interval_minutes: Some(0),
            live_scan_seconds: Some(30),
            mule_regex: Some(" ^Stock ".to_owned()),
            show_misc_items: Some(true),
            dated_collections: Some(false),
            log_level: Some("debug".to_owned()),
            game_kind: Some("expansion".to_owned()),
            hardcore: Some(true),
            game_mode_locked: Some(true),
            max_floating_cards: Some(4),
            overlay_opacity: Some(80),
            overlay_start_with_game: Some(false),
            overlay_place: Some("right".to_owned()),
            overlay_shortcut: Some("Ctrl+Alt+F5".to_owned()),
            backup_enabled: Some(true),
            backup_dir: Some(" /copies ".to_owned()),
            backup_on_startup: Some(false),
            backup_game_interval_minutes: Some(45),
            backup_daily_time: Some(" 7:05 ".to_owned()),
            backup_git: Some(true),
            backup_git_message: Some(" Copie du {date} ".to_owned()),
            backup_git_ssh_key: Some(" C:\\Users\\Me\\.ssh\\id_ed25519 ".to_owned()),
            backup_kept_copies: Some(3),
        });
        assert_eq!(
            settings(&configured(""), &store),
            Settings {
                saves_dir: PathBuf::from("saved"),
                language: En,
                item_language: Fr,
                scan_interval_minutes: 0,
                live_scan_seconds: 30,
                mule_regex: "^Stock".to_owned(),
                show_misc_items: true,
                dated_collections: false,
                log_level: LogLevel::Debug,
                game_mode: GameMode::new(Expansion, true),
                game_mode_locked: true,
                max_floating_cards: 4,
                overlay_opacity: 80,
                overlay_start_with_game: false,
                overlay_place: OverlayPlace::Right,
                overlay_shortcut: shortcut("Ctrl+Alt+F5"),
                backup: Backup {
                    enabled: true,
                    dir: "/copies".to_owned(),
                    on_startup: false,
                    game_interval_minutes: 45,
                    daily_time: at(7, 5),
                    git: true,
                    git_message: "Copie du {date}".to_owned(),
                    git_ssh_key: "C:\\Users\\Me\\.ssh\\id_ed25519".to_owned(),
                    kept_copies: 3,
                },
            }
        );
        assert_eq!(store.saved(), []);
    }

    #[tag(unit)]
    #[test]
    fn without_message_the_default_one_is_that_of_the_language_of_the_file() {
        let store = FakeSettingsStore::holding(StoredSettings {
            language: Some("en".to_owned()),
            ..StoredSettings::default()
        });
        let settings = settings(&configured(""), &store);
        assert_eq!(settings.backup.git_message, ENGLISH_MESSAGE);
    }

    #[tag(unit)]
    #[test]
    fn a_saved_default_message_of_another_language_becomes_that_of_the_language() {
        let saved = |language: &str, message: &str| {
            let store = FakeSettingsStore::holding(StoredSettings {
                language: Some(language.to_owned()),
                backup_git_message: Some(message.to_owned()),
                ..StoredSettings::default()
            });
            let settings = AppSettings::new(&configured(""), store.clone(), detected);
            (settings.current().backup.git_message, store.saved())
        };
        // in memory only: the file is written by the next change
        assert_eq!(
            saved("en", FRENCH_MESSAGE),
            (ENGLISH_MESSAGE.to_owned(), vec![])
        );
        assert_eq!(
            saved("fr", ENGLISH_MESSAGE),
            (FRENCH_MESSAGE.to_owned(), vec![])
        );
        assert_eq!(saved("fr", FRENCH_MESSAGE).0, FRENCH_MESSAGE);
        assert_eq!(saved("en", "Copie {date}").0, "Copie {date}");
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_language_replaces_the_default_message_but_never_a_custom_one() {
        let (settings, _) = app_settings();
        let language = |language| SettingsUpdate {
            language: Some(language),
            ..SettingsUpdate::default()
        };
        let message =
            |settings: &AppSettings<FakeSettingsStore>| settings.current().backup.git_message;
        assert_eq!(settings.update(&language(En)), Ok(()));
        assert_eq!(message(&settings), ENGLISH_MESSAGE);
        assert_eq!(settings.update(&language(Fr)), Ok(()));
        assert_eq!(message(&settings), FRENCH_MESSAGE);
        // the default of the other language, typed by the user: kept
        let typed = BackupUpdate {
            git_message: Some(ENGLISH_MESSAGE.to_owned()),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&typed), Ok(()));
        assert_eq!(settings.update(&language(Fr)), Ok(()));
        assert_eq!(message(&settings), ENGLISH_MESSAGE);
        let custom = BackupUpdate {
            git_message: Some("Copie du {date}".to_owned()),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&custom), Ok(()));
        assert_eq!(settings.update(&language(En)), Ok(()));
        assert_eq!(message(&settings), "Copie du {date}");
        // a blank message: the default one of the language of the moment
        let blank = BackupUpdate {
            git_message: Some(" ".to_owned()),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&blank), Ok(()));
        assert_eq!(message(&settings), ENGLISH_MESSAGE);
    }

    #[tag(unit)]
    #[test]
    fn a_configured_folder_wins_over_the_saved_one() {
        let store = FakeSettingsStore::holding(StoredSettings {
            saves_dir: Some("saved".to_owned()),
            ..StoredSettings::default()
        });
        assert_eq!(
            settings(&configured("variable"), &store).saves_dir,
            PathBuf::from("variable")
        );
    }

    #[tag(unit)]
    #[test]
    fn the_folder_of_the_saves_is_imposed_only_when_it_is_configured() {
        let saved = StoredSettings {
            saves_dir: Some("saved".to_owned()),
            ..StoredSettings::default()
        };
        for (dir, store, folder, imposed) in [
            ("variable", FakeSettingsStore::empty(), "variable", true),
            (
                "variable",
                FakeSettingsStore::holding(saved.clone()),
                "variable",
                true,
            ),
            (" ", FakeSettingsStore::holding(saved), "saved", false),
            ("", FakeSettingsStore::empty(), "detected", false),
        ] {
            let settings = AppSettings::new(&configured(dir), store, detected);
            let update = SettingsUpdate {
                scan_interval_minutes: Some(25),
                ..SettingsUpdate::default()
            };
            // at start-up, then after a change and after a new reading of the file
            let start_up = settings.versioned();
            assert_eq!(settings.update(&update), Ok(()));
            let changed = settings.versioned();
            settings.reloaded_after(|| ());
            for read in [start_up, changed, settings.versioned()] {
                assert_eq!(read.settings.saves_dir, PathBuf::from(folder), "{dir:?}");
                assert_eq!(read.saves_dir_imposed, imposed, "{dir:?}");
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_start_up_logs_whether_the_folder_of_the_saves_is_imposed() {
        for (dir, line) in [
            ("saves", "Saves folder: saves (given at the start)"),
            ("", "Saves folder: detected"),
        ] {
            let (_, logged) = captured(|| settings(&configured(dir), &FakeSettingsStore::empty()));
            assert_eq!(logged, [(Level::INFO, line.to_owned())], "{dir:?}");
        }
    }

    /// A store whose file holds the folder of the saves `saved`.
    fn holding_saves_dir(saved: &str) -> FakeSettingsStore {
        FakeSettingsStore::holding(StoredSettings {
            saves_dir: Some(saved.to_owned()),
            ..StoredSettings::default()
        })
    }

    /// The folder of the saves of the last write of `store`.
    fn written_saves_dir(store: &FakeSettingsStore) -> Option<PathBuf> {
        store
            .saved()
            .last()
            .map(|written| written.saves_dir.clone())
    }

    #[tag(unit)]
    #[test]
    fn another_folder_sent_while_one_is_imposed_is_ignored_and_the_other_settings_are_saved() {
        let store = holding_saves_dir("saved");
        let settings = AppSettings::new(&configured("variable"), store.clone(), detected);
        let update = SettingsUpdate {
            saves_dir: Some("other".to_owned()),
            scan_interval_minutes: Some(25),
            ..SettingsUpdate::default()
        };
        let (result, logged) = captured(|| settings.update(&update));
        assert_eq!(result, Ok(()));
        let read = settings.versioned();
        assert_eq!(read.settings.saves_dir, PathBuf::from("variable"));
        assert!(read.saves_dir_imposed);
        assert_eq!(read.settings.scan_interval_minutes, 25);
        assert_eq!(written_saves_dir(&store), Some(PathBuf::from("saved")));
        assert_eq!(store.saved()[0].scan_interval_minutes, 25);
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "Change of the saves folder ignored: it was given at the start".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_imposed_folder_sent_back_with_the_other_settings_is_not_logged() {
        let settings = AppSettings::new(
            &configured("variable"),
            holding_saves_dir("saved"),
            detected,
        );
        let update = SettingsUpdate {
            saves_dir: Some(" variable ".to_owned()),
            ..SettingsUpdate::default()
        };
        let (result, logged) = captured(|| settings.update(&update));
        assert_eq!(result, Ok(()));
        assert_eq!(logged, []);
    }

    #[tag(unit)]
    #[test]
    fn a_save_of_the_other_settings_keeps_the_folder_of_the_file_as_it_is_while_one_is_imposed() {
        // the text of the file is kept, even with redundant separators
        let store = holding_saves_dir("D:\\saved\\\\");
        let settings = AppSettings::new(&configured("variable"), store.clone(), detected);
        for minutes in [25, 30] {
            let update = SettingsUpdate {
                scan_interval_minutes: Some(minutes),
                ..SettingsUpdate::default()
            };
            assert_eq!(settings.update(&update), Ok(()));
            let written = written_saves_dir(&store).expect("written");
            assert_eq!(written.as_os_str(), "D:\\saved\\\\");
        }
        assert_eq!(settings.current().saves_dir, PathBuf::from("variable"));
    }

    #[tag(unit)]
    #[test]
    fn a_save_of_the_copy_keeps_the_folder_of_the_file_while_one_is_imposed() {
        let store = holding_saves_dir("saved");
        let settings = AppSettings::new(&configured("variable"), store.clone(), detected);
        let update = BackupUpdate {
            kept_copies: Some(5),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&update), Ok(()));
        assert_eq!(settings.current().saves_dir, PathBuf::from("variable"));
        assert_eq!(written_saves_dir(&store), Some(PathBuf::from("saved")));
        assert_eq!(store.saved()[0].backup.kept_copies, 5);
    }

    #[tag(unit)]
    #[test]
    fn the_imposed_folder_is_written_when_the_file_gives_none() {
        for store in [
            FakeSettingsStore::empty(),
            FakeSettingsStore::holding(StoredSettings::default()),
            holding_saves_dir(" "),
            FakeSettingsStore::unreadable("settings.json: expected value"),
        ] {
            let settings = AppSettings::new(&configured("variable"), store.clone(), detected);
            assert_eq!(settings.update(&SettingsUpdate::default()), Ok(()));
            assert_eq!(written_saves_dir(&store), Some(PathBuf::from("variable")));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_save_after_an_import_keeps_the_imported_folder_in_the_file_while_one_is_imposed() {
        let store = holding_saves_dir("saved");
        let settings = AppSettings::new(&configured("variable"), store.clone(), detected);
        settings.reloaded_after(|| {
            store.replace(StoredSettings {
                saves_dir: Some("imported".to_owned()),
                ..StoredSettings::default()
            });
        });
        assert_eq!(settings.update(&SettingsUpdate::default()), Ok(()));
        assert_eq!(settings.current().saves_dir, PathBuf::from("variable"));
        assert_eq!(written_saves_dir(&store), Some(PathBuf::from("imported")));
    }

    #[tag(unit)]
    #[test]
    fn without_an_imposed_folder_the_folder_in_use_is_written_whatever_the_file_holds() {
        let store = holding_saves_dir("saved");
        let settings = AppSettings::new(&configured(""), store.clone(), detected);
        // changed in the file while the application runs
        store.replace(StoredSettings {
            saves_dir: Some("typed".to_owned()),
            ..StoredSettings::default()
        });
        assert_eq!(settings.update(&SettingsUpdate::default()), Ok(()));
        assert_eq!(written_saves_dir(&store), Some(PathBuf::from("saved")));
        let update = SettingsUpdate {
            saves_dir: Some("other".to_owned()),
            ..SettingsUpdate::default()
        };
        let (result, logged) = captured(|| settings.update(&update));
        assert_eq!(result, Ok(()));
        assert_eq!(logged, []);
        assert_eq!(settings.current().saves_dir, PathBuf::from("other"));
        assert_eq!(written_saves_dir(&store), Some(PathBuf::from("other")));
    }

    #[tag(unit)]
    #[test]
    fn the_values_absent_from_the_file_are_the_configured_ones() {
        let store = FakeSettingsStore::holding(StoredSettings::default());
        let expected = settings(&configured(""), &FakeSettingsStore::empty());
        assert_eq!(settings(&configured(""), &store), expected);
    }

    #[tag(unit)]
    #[test]
    fn invalid_values_of_the_file_are_ignored_or_brought_within_the_limits() {
        let store = FakeSettingsStore::holding(StoredSettings {
            saves_dir: Some(" ".to_owned()),
            language: Some(String::new()),
            item_language: Some(" ".to_owned()),
            scan_interval_minutes: Some(99999),
            live_scan_seconds: Some(-4),
            mule_regex: Some("(".to_owned()),
            backup_game_interval_minutes: Some(-1),
            backup_daily_time: Some("not a time".to_owned()),
            backup_git_message: Some(String::new()),
            backup_kept_copies: Some(-2),
            ..StoredSettings::default()
        });
        let configured = ConfiguredSettings {
            item_language: "fr".to_owned(),
            mule_regex: "^Stock".to_owned(),
            backup_game_interval_minutes: 5,
            backup_daily_time: "08:00".to_owned(),
            backup_git_message: "Copie".to_owned(),
            ..configured("")
        };
        let (settings, logged) = captured(|| settings(&configured, &store));
        assert_eq!(settings.saves_dir, detected());
        // a blank language keeps the configured one, like an absent one
        assert_eq!(settings.language, Fr);
        assert_eq!(settings.item_language, Fr);
        assert_eq!(settings.scan_interval_minutes, MAX_SCAN_INTERVAL);
        assert_eq!(settings.live_scan_seconds, 0);
        assert_eq!(settings.mule_regex, "^Stock");
        assert_eq!(settings.backup.game_interval_minutes, 0);
        assert_eq!(settings.backup.daily_time, at(8, 0));
        assert_eq!(settings.backup.git_message, "Copie");
        // a negative number of backups kept: every backup kept
        assert_eq!(settings.backup.kept_copies, 0);
        assert_eq!(
            logged,
            [
                (Level::WARN, "Invalid mule pattern ignored: (".to_owned()),
                (Level::INFO, "Saves folder: detected".to_owned())
            ]
        );
    }

    /// The store of a file whose only key is `maxFloatingCards`, of value `cards`.
    fn holding_floating_cards(cards: i32) -> FakeSettingsStore {
        FakeSettingsStore::holding(StoredSettings {
            max_floating_cards: Some(cards),
            ..StoredSettings::default()
        })
    }

    #[tag(unit)]
    #[test]
    fn the_highest_number_of_floating_cards_is_at_least_one() {
        for (stored, read) in [(-3, 1), (0, 1), (1, 1), (2, 2), (500, 500)] {
            let store = holding_floating_cards(stored);
            let settings = settings(&configured(""), &store);
            assert_eq!(settings.max_floating_cards, read, "{stored}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_opacity_of_the_overlay_of_the_file_is_brought_within_the_limits() {
        for (stored, read) in [
            (i32::MIN, 10),
            (9, 10),
            (10, 10),
            (100, 100),
            (101, 100),
            (i32::MAX, 100),
        ] {
            let store = FakeSettingsStore::holding(StoredSettings {
                overlay_opacity: Some(stored),
                ..StoredSettings::default()
            });
            let settings = settings(&configured(""), &store);
            assert_eq!(settings.overlay_opacity, read, "{stored}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_change_from_the_interface_keeps_the_number_of_floating_cards_of_the_file() {
        for (store, kept) in [
            (holding_floating_cards(4), 4),
            // absent from the file: written with its default value
            (FakeSettingsStore::holding(StoredSettings::default()), 10),
        ] {
            let settings = AppSettings::new(&configured(""), store.clone(), detected);
            let update = SettingsUpdate {
                live_scan_seconds: Some(30),
                ..SettingsUpdate::default()
            };
            assert_eq!(settings.update(&update), Ok(()));
            let backup = BackupUpdate {
                kept_copies: Some(5),
                ..BackupUpdate::default()
            };
            assert_eq!(settings.update_backup(&backup), Ok(()));
            let written: Vec<u32> = store
                .saved()
                .iter()
                .map(|settings| settings.max_floating_cards)
                .collect();
            assert_eq!(written, [kept, kept]);
            let reloaded = AppSettings::new(&configured(""), store, detected).current();
            assert_eq!(reloaded.max_floating_cards, kept);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_file_keeps_the_configured_values_with_a_warning() {
        let store = FakeSettingsStore::unreadable("settings.json: expected value");
        let expected = settings(&configured("saves"), &FakeSettingsStore::empty());
        let (settings, logged) = captured(|| settings(&configured("saves"), &store));
        assert_eq!(settings, expected);
        assert_eq!(
            logged,
            [
                (
                    Level::WARN,
                    "Unreadable settings: settings.json: expected value".to_owned()
                ),
                (
                    Level::INFO,
                    "Saves folder: saves (given at the start)".to_owned()
                )
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_commit_message_is_one_non_blank_line_of_at_most_200_units() {
        assert!(is_valid_git_message("Sauvegarde du {date}"));
        assert!(!is_valid_git_message(""));
        assert!(!is_valid_git_message(" \t"));
        assert!(!is_valid_git_message("a\rb"));
        assert!(!is_valid_git_message("a\nb"));
        // a line break at the start too, although trimmed
        assert!(!is_valid_git_message("\nSauvegarde"));
        assert!(!is_valid_git_message("\rSauvegarde"));
        assert!(!is_valid_git_message(&"x".repeat(MAX_GIT_MESSAGE + 1)));
        assert!(is_valid_git_message(&format!(
            "  {}  ",
            "x".repeat(MAX_GIT_MESSAGE)
        )));
        // counted in UTF-16 units, like the `maxlength` of the interface
        assert!(!is_valid_git_message(&"😀".repeat(MAX_GIT_MESSAGE / 2 + 1)));
        assert!(is_valid_git_message(&"é".repeat(MAX_GIT_MESSAGE)));
    }

    /// Settings configured with `saves` as folder, and their store.
    fn app_settings() -> (AppSettings<FakeSettingsStore>, FakeSettingsStore) {
        let store = FakeSettingsStore::empty();
        (
            AppSettings::new(&configured("saves"), store.clone(), detected),
            store,
        )
    }

    #[tag(unit)]
    #[test]
    fn an_update_changes_the_given_values_writes_them_and_is_reloaded() {
        // no folder imposed: the one sent is used and written
        let store = FakeSettingsStore::empty();
        let settings = AppSettings::new(&configured(""), store.clone(), detected);
        let update = SettingsUpdate {
            saves_dir: Some(" other ".to_owned()),
            language: Some(En),
            item_language: Some(Fr),
            scan_interval_minutes: Some(0),
            mule_regex: Some(" ^Stock ".to_owned()),
            live_scan_seconds: Some(30),
            show_misc_items: Some(true),
            dated_collections: Some(false),
            log_level: Some(LogLevel::Warn),
            game_kind: Some(Expansion),
            hardcore: Some(true),
            // locked, the mode could not change in the same update
            game_mode_locked: Some(false),
            overlay_opacity: Some(80),
            overlay_start_with_game: Some(false),
            overlay_place: Some(OverlayPlace::Left),
            overlay_shortcut: Some(shortcut("Ctrl+Shift+Tab")),
            // the current version: accepted
            settings_version: Some(1),
        };
        assert_eq!(settings.update(&update), Ok(()));
        let expected = Settings {
            saves_dir: PathBuf::from("other"),
            language: En,
            item_language: Fr,
            scan_interval_minutes: 0,
            live_scan_seconds: 30,
            mule_regex: "^Stock".to_owned(),
            show_misc_items: true,
            dated_collections: false,
            log_level: LogLevel::Warn,
            game_mode: GameMode::new(Expansion, true),
            game_mode_locked: false,
            max_floating_cards: 10,
            overlay_opacity: 80,
            overlay_start_with_game: false,
            overlay_place: OverlayPlace::Left,
            overlay_shortcut: shortcut("Ctrl+Shift+Tab"),
            // the default message follows the language
            backup: Backup {
                git_message: ENGLISH_MESSAGE.to_owned(),
                ..default_backup()
            },
        };
        assert_eq!(settings.current(), expected);
        assert_eq!(store.saved(), std::slice::from_ref(&expected));
        let reloaded = AppSettings::new(&configured(""), store, detected).current();
        assert_eq!(reloaded, expected);
    }

    #[tag(unit)]
    #[test]
    fn a_typed_language_is_exactly_a_key_and_a_blank_one_changes_nothing() {
        for language in Language::ALL {
            assert_eq!(language_update(language.key()), Ok(Some(language)));
        }
        assert_eq!(language_update(""), Ok(None));
        assert_eq!(language_update(" \t"), Ok(None));
    }

    #[tag(unit)]
    #[test]
    fn a_typed_language_that_is_not_exactly_a_key_is_refused() {
        for value in ["FR", "fr-CA", "fr_FR", " fr", "en ", "de", "français"] {
            assert_eq!(
                language_update(value),
                Err(SettingsError::UnknownLanguage {
                    value: value.to_owned()
                }),
                "{value:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn by_default_the_logs_are_written_from_info_up() {
        let settings = settings(&ConfiguredSettings::default(), &FakeSettingsStore::empty());
        assert_eq!(settings.log_level, LogLevel::Info);
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_level_of_the_logs_of_the_file_is_ignored_with_a_warning() {
        let store = FakeSettingsStore::holding(StoredSettings {
            log_level: Some("verbose".to_owned()),
            ..StoredSettings::default()
        });
        let (settings, logged) = captured(|| settings(&configured(""), &store));
        assert_eq!(settings.log_level, LogLevel::Info);
        assert_eq!(
            logged,
            [
                (Level::WARN, "Unknown log level ignored: verbose".to_owned()),
                (Level::INFO, "Saves folder: detected".to_owned())
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_place_or_shortcut_of_the_overlay_of_the_file_is_ignored_with_a_warning() {
        for unknown in ["ctrl+space", "Shift+A", "Alt+Tab"] {
            let store = FakeSettingsStore::holding(StoredSettings {
                overlay_place: Some("top".to_owned()),
                overlay_shortcut: Some(unknown.to_owned()),
                ..StoredSettings::default()
            });
            let (settings, logged) = captured(|| settings(&configured(""), &store));
            assert_eq!(settings.overlay_place, OverlayPlace::Centre);
            assert_eq!(settings.overlay_shortcut, shortcut("Ctrl+Space"));
            let warning = |text: &str| (Level::WARN, text.to_owned());
            assert_eq!(
                logged,
                [
                    warning("Unknown overlay place ignored: top"),
                    warning(&format!("Unknown overlay shortcut ignored: {unknown}")),
                    (Level::INFO, "Saves folder: detected".to_owned())
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_typed_log_level_is_exactly_a_key_and_a_blank_one_changes_nothing() {
        for level in LogLevel::ALL {
            assert_eq!(log_level_update(level.key()), Ok(Some(level)));
        }
        assert_eq!(log_level_update(""), Ok(None));
        assert_eq!(log_level_update(" \t"), Ok(None));
    }

    #[tag(unit)]
    #[test]
    fn a_typed_log_level_that_is_not_exactly_a_key_is_refused() {
        for value in ["DEBUG", " info", "warning", "trace"] {
            assert_eq!(
                log_level_update(value),
                Err(SettingsError::UnknownLogLevel {
                    value: value.to_owned()
                }),
                "{value:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_typed_place_of_the_overlay_is_exactly_a_key_and_a_blank_one_changes_nothing() {
        for place in OverlayPlace::ALL {
            assert_eq!(overlay_place_update(place.key()), Ok(Some(place)));
        }
        assert_eq!(overlay_place_update(""), Ok(None));
        assert_eq!(overlay_place_update(" \t"), Ok(None));
        for value in ["CENTRE", " left", "center", "top"] {
            assert_eq!(
                overlay_place_update(value),
                Err(SettingsError::UnknownOverlayPlace {
                    value: value.to_owned()
                }),
                "{value:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_typed_shortcut_of_the_overlay_is_exactly_its_text_and_a_blank_one_changes_nothing() {
        for text in ["Ctrl+Space", "Ctrl+Alt+Shift+F12"] {
            assert_eq!(overlay_shortcut_update(text), Ok(Some(shortcut(text))));
        }
        assert_eq!(overlay_shortcut_update(""), Ok(None));
        assert_eq!(overlay_shortcut_update(" \t"), Ok(None));
        for value in [
            "ctrl+space",
            "Shift+Ctrl+A",
            "Space",
            "Ctrl+Esc",
            "Shift+A",
            "Alt+F4",
        ] {
            assert_eq!(
                overlay_shortcut_update(value),
                Err(SettingsError::InvalidOverlayShortcut {
                    value: value.to_owned()
                }),
                "{value:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_game_kind_of_the_file_is_ignored_with_a_warning() {
        // Classic is no longer a kind of game: the application does not support it
        for kind in ["lod", "classic"] {
            let store = FakeSettingsStore::holding(StoredSettings {
                game_kind: Some(kind.to_owned()),
                hardcore: Some(true),
                ..StoredSettings::default()
            });
            let (settings, logged) = captured(|| settings(&configured(""), &store));
            assert_eq!(settings.game_mode, GameMode::new(Warlock, true));
            assert_eq!(
                logged,
                [
                    (Level::WARN, format!("Unknown game kind ignored: {kind}")),
                    (Level::INFO, "Saves folder: detected".to_owned())
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_old_key_of_reign_of_the_warlock_in_the_file_is_read_as_its_kind() {
        let store = FakeSettingsStore::holding(StoredSettings {
            game_kind: Some("warlock".to_owned()),
            hardcore: Some(true),
            ..StoredSettings::default()
        });
        let (settings, logged) = captured(|| settings(&configured(""), &store));
        assert_eq!(settings.game_mode, GameMode::new(Warlock, true));
        assert_eq!(
            logged,
            [
                (
                    Level::INFO,
                    "The old game kind warlock of the settings is read as rotw".to_owned()
                ),
                (Level::INFO, "Saves folder: detected".to_owned())
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_typed_game_kind_is_exactly_a_key_and_a_blank_one_changes_nothing() {
        for kind in GameKind::ALL {
            assert_eq!(game_kind_update(kind.key()), Ok(Some(kind)));
        }
        assert_eq!(game_kind_update(""), Ok(None));
        assert_eq!(game_kind_update(" \t"), Ok(None));
        for value in [
            "Expansion",
            " rotw",
            "warlock",
            "lod",
            "hardcore",
            "classic",
        ] {
            assert_eq!(
                game_kind_update(value),
                Err(SettingsError::UnknownGameKind {
                    value: value.to_owned()
                }),
                "{value:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_the_mode_is_logged_and_an_unchanged_mode_is_not() {
        let (settings, _) = app_settings();
        let update = |game_kind, hardcore| {
            let update = SettingsUpdate {
                game_kind,
                hardcore,
                ..SettingsUpdate::default()
            };
            captured(|| settings.update(&update)).1
        };
        let info = |text: &str| vec![(Level::INFO, text.to_owned())];
        assert_eq!(
            update(Some(Expansion), None),
            info("Game mode: Expansion, softcore")
        );
        assert_eq!(
            update(None, Some(true)),
            info("Game mode: Expansion, hardcore")
        );
        assert_eq!(update(Some(Expansion), Some(true)), []);
        assert_eq!(update(None, None), []);
        assert_eq!(settings.current().game_mode, GameMode::new(Expansion, true));
    }

    #[tag(unit)]
    #[test]
    fn a_locked_mode_refuses_a_change_of_it_before_anything_changes() {
        let (settings, store) = app_settings();
        let lock = |locked| SettingsUpdate {
            game_mode_locked: Some(locked),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&lock(true)), Ok(()));
        let locked = settings.current();
        let saved = store.saved().len();
        let change = |game_kind, hardcore, game_mode_locked| SettingsUpdate {
            game_kind,
            hardcore,
            game_mode_locked,
            show_misc_items: Some(true),
            ..SettingsUpdate::default()
        };
        for refused in [
            change(Some(Expansion), None, None),
            change(None, Some(true), None),
            change(Some(Warlock), Some(true), Some(true)),
        ] {
            assert_eq!(
                settings.update(&refused),
                Err(SettingsError::GameModeLocked),
                "{refused:?}"
            );
        }
        assert_eq!(settings.current(), locked);
        assert_eq!(store.saved().len(), saved);
        // the same mode is accepted
        assert_eq!(
            settings.update(&change(Some(Warlock), Some(false), None)),
            Ok(())
        );
        // the lock of the update applies first: unlocked and changed at once
        assert_eq!(
            settings.update(&change(Some(Expansion), Some(true), Some(false))),
            Ok(())
        );
        let current = settings.current();
        assert_eq!(
            (current.game_mode, current.game_mode_locked),
            (GameMode::new(Expansion, true), false)
        );
        // locked and changed at once is refused
        assert_eq!(
            settings.update(&change(Some(Warlock), None, Some(true))),
            Err(SettingsError::GameModeLocked)
        );
        assert!(!settings.current().game_mode_locked);
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_the_lock_of_the_mode_is_logged_and_an_unchanged_lock_is_not() {
        let (settings, _) = app_settings();
        let update = |game_mode_locked| {
            let update = SettingsUpdate {
                game_mode_locked,
                ..SettingsUpdate::default()
            };
            captured(|| settings.update(&update)).1
        };
        let info = |text: &str| vec![(Level::INFO, text.to_owned())];
        assert_eq!(update(Some(false)), []);
        assert_eq!(update(Some(true)), info("Game mode locked"));
        assert_eq!(update(Some(true)), []);
        assert_eq!(update(None), []);
        assert_eq!(update(Some(false)), info("Game mode unlocked"));
    }

    #[tag(unit)]
    #[test]
    fn turning_the_dated_collections_off_or_on_is_logged_and_an_unchanged_value_is_not() {
        let (settings, _) = app_settings();
        let update = |dated_collections| {
            let update = SettingsUpdate {
                dated_collections,
                ..SettingsUpdate::default()
            };
            captured(|| settings.update(&update)).1
        };
        let info = |text: &str| vec![(Level::INFO, text.to_owned())];
        assert_eq!(update(Some(true)), []);
        assert_eq!(
            update(Some(false)),
            info(
                "Dated collections turned off: the dated collection in progress records nothing \
                 until they are turned on again"
            )
        );
        assert!(!settings.current().dated_collections);
        assert_eq!(update(None), []);
        assert_eq!(update(Some(false)), []);
        assert_eq!(update(Some(true)), info("Dated collections turned on"));
        assert!(settings.current().dated_collections);
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_the_opacity_of_the_overlay_is_logged_and_an_unchanged_one_is_not() {
        let (settings, _) = app_settings();
        let update = |overlay_opacity| {
            let update = SettingsUpdate {
                overlay_opacity,
                ..SettingsUpdate::default()
            };
            captured(|| settings.update(&update)).1
        };
        let info = |text: &str| vec![(Level::INFO, text.to_owned())];
        assert_eq!(update(Some(50)), []);
        assert_eq!(update(Some(10)), info("Overlay opacity: 10%"));
        assert_eq!(settings.current().overlay_opacity, 10);
        assert_eq!(update(None), []);
        assert_eq!(update(Some(10)), []);
        assert_eq!(update(Some(100)), info("Overlay opacity: 100%"));
        assert_eq!(settings.current().overlay_opacity, 100);
    }

    #[tag(unit)]
    #[test]
    fn turning_the_start_of_the_overlay_with_the_game_off_or_on_is_logged_and_an_unchanged_value_is_not()
     {
        let (settings, _) = app_settings();
        let update = |overlay_start_with_game| {
            let update = SettingsUpdate {
                overlay_start_with_game,
                ..SettingsUpdate::default()
            };
            captured(|| settings.update(&update)).1
        };
        let info = |text: &str| vec![(Level::INFO, text.to_owned())];
        assert_eq!(update(Some(true)), []);
        assert_eq!(
            update(Some(false)),
            info("Start of the overlay with the game turned off")
        );
        assert!(!settings.current().overlay_start_with_game);
        assert_eq!(update(None), []);
        assert_eq!(update(Some(false)), []);
        assert_eq!(
            update(Some(true)),
            info("Start of the overlay with the game turned on")
        );
        assert!(settings.current().overlay_start_with_game);
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_the_place_of_the_overlay_is_logged_and_an_unchanged_one_is_not() {
        let (settings, _) = app_settings();
        let update = |overlay_place| {
            let update = SettingsUpdate {
                overlay_place,
                ..SettingsUpdate::default()
            };
            captured(|| settings.update(&update)).1
        };
        assert_eq!(update(Some(OverlayPlace::Centre)), []);
        assert_eq!(
            update(Some(OverlayPlace::Right)),
            [(Level::INFO, "Overlay place: right".to_owned())]
        );
        assert_eq!(settings.current().overlay_place, OverlayPlace::Right);
        assert_eq!(update(None), []);
        assert_eq!(update(Some(OverlayPlace::Right)), []);
        assert_eq!(settings.current().overlay_place, OverlayPlace::Right);
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_the_shortcut_of_the_overlay_is_logged_and_an_unchanged_one_is_not() {
        let (settings, _) = app_settings();
        let update = |overlay_shortcut| {
            let update = SettingsUpdate {
                overlay_shortcut,
                ..SettingsUpdate::default()
            };
            captured(|| settings.update(&update)).1
        };
        let chosen = shortcut("Ctrl+Alt+F5");
        assert_eq!(update(Some(shortcut("Ctrl+Space"))), []);
        assert_eq!(
            update(Some(chosen)),
            [(Level::INFO, "Overlay shortcut: Ctrl+Alt+F5".to_owned())]
        );
        assert_eq!(settings.current().overlay_shortcut, chosen);
        assert_eq!(update(None), []);
        assert_eq!(update(Some(chosen)), []);
        assert_eq!(settings.current().overlay_shortcut, chosen);
    }

    #[tag(unit)]
    #[test]
    fn an_opacity_of_the_overlay_out_of_its_range_is_refused_before_anything_changes() {
        let (settings, store) = app_settings();
        for overlay_opacity in [i32::MIN, 0, 9, 101, i32::MAX] {
            // the other values of the request are valid
            let update = SettingsUpdate {
                scan_interval_minutes: Some(5),
                live_scan_seconds: Some(30),
                overlay_start_with_game: Some(false),
                overlay_opacity: Some(overlay_opacity),
                ..SettingsUpdate::default()
            };
            assert_eq!(
                settings.update(&update),
                Err(SettingsError::OverlayOpacityOutOfRange { min: 10, max: 100 }),
                "{overlay_opacity}"
            );
        }
        assert_eq!(settings.current(), configured_settings());
        assert_eq!(settings.versioned().version, 1);
        assert_eq!(store.saved(), []);
    }

    #[tag(unit)]
    #[test]
    fn the_level_of_the_logs_is_applied_once_read_then_after_each_change() {
        let store = FakeSettingsStore::holding(StoredSettings {
            log_level: Some("warn".to_owned()),
            ..StoredSettings::default()
        });
        let levels = FakeLogLevels::default();
        let settings =
            AppSettings::new(&configured(""), store, detected).applying_log_level(levels.clone());
        assert_eq!(levels.applied(), [LogLevel::Warn]);
        let debug = SettingsUpdate {
            log_level: Some(LogLevel::Debug),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&debug), Ok(()));
        assert_eq!(settings.update(&SettingsUpdate::default()), Ok(()));
        assert_eq!(
            levels.applied(),
            [LogLevel::Warn, LogLevel::Debug, LogLevel::Debug]
        );
        // a refused change applies nothing
        let refused = SettingsUpdate {
            scan_interval_minutes: Some(-1),
            log_level: Some(LogLevel::Error),
            ..SettingsUpdate::default()
        };
        assert!(settings.update(&refused).is_err());
        assert_eq!(settings.current().log_level, LogLevel::Debug);
        assert_eq!(levels.applied().len(), 3);
    }

    #[tag(unit)]
    #[test]
    fn the_settings_read_again_after_a_write_replace_the_current_ones() {
        let store = FakeSettingsStore::holding(StoredSettings {
            saves_dir: Some("D:\\first".to_owned()),
            mule_regex: Some("^Ane".to_owned()),
            ..StoredSettings::default()
        });
        let levels = FakeLogLevels::default();
        let settings = AppSettings::new(&configured(""), store.clone(), detected)
            .applying_log_level(levels.clone());
        let before = settings.versioned();

        let written = settings.reloaded_after(|| {
            store.replace(StoredSettings {
                language: Some("en".to_owned()),
                scan_interval_minutes: Some(30),
                log_level: Some("debug".to_owned()),
                backup_dir: Some("E:\\copies".to_owned()),
                ..StoredSettings::default()
            });
            "written"
        });

        assert_eq!(written, "written");
        let after = settings.versioned();
        assert_eq!(after.version, before.version + 1);
        assert_eq!(
            after.settings,
            Settings {
                language: Language::En,
                scan_interval_minutes: 30,
                log_level: LogLevel::Debug,
                // absent from the file: the configured value
                mule_regex: "^(Mule|Toto)".to_owned(),
                // absent from the file: the current folder
                saves_dir: PathBuf::from("D:\\first"),
                backup: Backup {
                    dir: "E:\\copies".to_owned(),
                    git_message: ENGLISH_MESSAGE.to_owned(),
                    ..before.settings.backup.clone()
                },
                ..before.settings
            }
        );
        assert_eq!(levels.applied(), [LogLevel::Info, LogLevel::Debug]);
        // read again unchanged: same version
        settings.reloaded_after(|| ());
        assert_eq!(settings.versioned().version, after.version);
    }

    #[tag(unit)]
    #[test]
    fn the_folder_of_the_saves_read_again_comes_after_a_configured_one() {
        let store = FakeSettingsStore::empty();
        let settings = AppSettings::new(&configured("saves"), store.clone(), detected);
        settings.reloaded_after(|| {
            store.replace(StoredSettings {
                saves_dir: Some("D:\\imported".to_owned()),
                ..StoredSettings::default()
            });
        });
        assert_eq!(settings.current().saves_dir, PathBuf::from("saves"));
        let unconfigured = AppSettings::new(&configured(""), store.clone(), detected);
        store.replace(StoredSettings {
            saves_dir: Some("D:\\other".to_owned()),
            ..StoredSettings::default()
        });
        unconfigured.reloaded_after(|| ());
        assert_eq!(unconfigured.current().saves_dir, PathBuf::from("D:\\other"));
    }

    #[tag(unit)]
    #[test]
    fn absent_or_blank_values_are_unchanged_but_the_settings_are_written() {
        let (settings, store) = app_settings();
        let before = settings.current();
        let update = SettingsUpdate {
            saves_dir: Some(" ".to_owned()),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&update), Ok(()));
        assert_eq!(settings.current(), before);
        assert_eq!(store.saved(), [before]);
    }

    #[tag(unit)]
    #[test]
    fn an_update_accepts_the_limits() {
        let (settings, _) = app_settings();
        let limits = |minutes, seconds| SettingsUpdate {
            scan_interval_minutes: Some(minutes),
            live_scan_seconds: Some(seconds),
            ..SettingsUpdate::default()
        };
        assert_eq!(
            settings.update(&limits(MAX_SCAN_INTERVAL, MAX_LIVE_SECONDS)),
            Ok(())
        );
        assert_eq!(settings.current().scan_interval_minutes, MAX_SCAN_INTERVAL);
        assert_eq!(settings.current().live_scan_seconds, MAX_LIVE_SECONDS);
        assert_eq!(settings.update(&limits(0, 0)), Ok(()));
        assert_eq!(settings.current().scan_interval_minutes, 0);
        assert_eq!(settings.current().live_scan_seconds, 0);
    }

    #[tag(unit)]
    #[test]
    fn an_update_is_validated_before_anything_changes() {
        let (settings, store) = app_settings();
        let refused = |update: SettingsUpdate| settings.update(&update).unwrap_err();
        let live = SettingsError::LiveScanOutOfRange {
            max: MAX_LIVE_SECONDS,
        };
        let interval = SettingsError::ScanIntervalOutOfRange {
            max: MAX_SCAN_INTERVAL,
        };
        assert_eq!(
            refused(SettingsUpdate {
                scan_interval_minutes: Some(5),
                live_scan_seconds: Some(MAX_LIVE_SECONDS + 1),
                ..SettingsUpdate::default()
            }),
            live
        );
        assert_eq!(
            refused(SettingsUpdate {
                live_scan_seconds: Some(-1),
                ..SettingsUpdate::default()
            }),
            live
        );
        assert_eq!(
            refused(SettingsUpdate {
                scan_interval_minutes: Some(MAX_SCAN_INTERVAL + 1),
                mule_regex: Some("ok".to_owned()),
                ..SettingsUpdate::default()
            }),
            interval
        );
        assert_eq!(
            refused(SettingsUpdate {
                scan_interval_minutes: Some(-1),
                ..SettingsUpdate::default()
            }),
            interval
        );
        assert_eq!(settings.current(), configured_settings());
        assert_eq!(store.saved(), []);
    }

    /// The settings of [`app_settings`].
    fn configured_settings() -> Settings {
        settings(&configured("saves"), &FakeSettingsStore::empty())
    }

    #[tag(unit)]
    #[test]
    fn the_continuous_scan_is_checked_first_then_the_pattern_then_the_interval() {
        let (settings, _) = app_settings();
        let mut update = SettingsUpdate {
            scan_interval_minutes: Some(-1),
            mule_regex: Some(" [ ".to_owned()),
            live_scan_seconds: Some(-1),
            ..SettingsUpdate::default()
        };
        assert_eq!(
            settings.update(&update),
            Err(SettingsError::LiveScanOutOfRange {
                max: MAX_LIVE_SECONDS
            })
        );
        update.live_scan_seconds = None;
        // the description of the error is that of the regex crate, for the trimmed pattern
        let pattern = String::from("[");
        let description = regex::Regex::new(&pattern).unwrap_err().to_string();
        assert!(
            description.contains("unclosed character class"),
            "{description}"
        );
        assert_eq!(
            settings.update(&update),
            Err(SettingsError::InvalidMuleRegex { description })
        );
        // the pattern is validated trimmed and regardless of case
        update.mule_regex = Some(" (?-i)^Mule ".to_owned());
        assert_eq!(
            settings.update(&update),
            Err(SettingsError::ScanIntervalOutOfRange {
                max: MAX_SCAN_INTERVAL
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_pattern_with_a_lookaround_or_a_back_reference_is_refused() {
        let (settings, _) = app_settings();
        for pattern in ["^(?!Mule)", "(a)\\1"] {
            let update = SettingsUpdate {
                mule_regex: Some(pattern.to_owned()),
                ..SettingsUpdate::default()
            };
            assert!(
                matches!(
                    settings.update(&update),
                    Err(SettingsError::InvalidMuleRegex { .. })
                ),
                "{pattern}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_file_does_not_prevent_a_change_from_being_written() {
        let store = FakeSettingsStore::unreadable("settings.json: expected value");
        let settings = AppSettings::new(&configured("saves"), store.clone(), detected);
        let update = SettingsUpdate {
            scan_interval_minutes: Some(20),
            ..SettingsUpdate::default()
        };
        let (result, logged) = captured(|| settings.update(&update));
        assert_eq!(result, Ok(()));
        assert_eq!(store.saved(), [settings.current()]);
        assert_eq!(settings.current().max_floating_cards, 10);
        assert_eq!(
            logged,
            [(
                Level::WARN,
                "Settings unreadable before their save, maxFloatingCards kept from memory: \
                 settings.json: expected value"
                    .to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failed_write_keeps_the_changes_in_memory_with_a_warning() {
        let store = FakeSettingsStore::empty().read_only();
        let settings = AppSettings::new(&configured("saves"), store.clone(), detected);
        let update = SettingsUpdate {
            scan_interval_minutes: Some(20),
            ..SettingsUpdate::default()
        };
        let (result, logged) = captured(|| settings.update(&update));
        assert_eq!(result, Ok(()));
        assert_eq!(settings.current().scan_interval_minutes, 20);
        assert_eq!(
            logged,
            [(
                Level::WARN,
                "Could not save the settings: read-only".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failed_write_of_the_copy_keeps_the_changes_in_memory_with_a_warning() {
        let store = FakeSettingsStore::empty().read_only();
        let settings = AppSettings::new(&configured("saves"), store, detected);
        let update = BackupUpdate {
            on_startup: Some(false),
            ..BackupUpdate::default()
        };
        let (result, logged) = captured(|| settings.update_backup(&update));
        assert_eq!(result, Ok(()));
        assert!(!settings.current().backup.on_startup);
        assert_eq!(
            logged,
            [(
                Level::WARN,
                "Could not save the settings: read-only".to_owned()
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn entered_values_are_trimmed_of_the_unicode_whitespace() {
        let settings = AppSettings::new(&configured(""), FakeSettingsStore::empty(), detected);
        let update = SettingsUpdate {
            saves_dir: Some("\u{A0}other\u{3000}".to_owned()),
            mule_regex: Some("\u{202F}^Stock\u{A0}".to_owned()),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&update), Ok(()));
        assert_eq!(settings.current().saves_dir, PathBuf::from("other"));
        assert_eq!(settings.current().mule_regex, "^Stock");
        let backup = BackupUpdate {
            daily_time: Some("\u{A0}7:05\u{2007}".to_owned()),
            git_message: Some("\u{A0}Copie {date}\u{85}".to_owned()),
            git_ssh_key: Some("\u{3000}C:/key\u{A0}".to_owned()),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&backup), Ok(()));
        let current = settings.current().backup;
        assert_eq!(
            (current.daily_time, current.git_message, current.git_ssh_key),
            (at(7, 5), "Copie {date}".to_owned(), "C:/key".to_owned())
        );
        // only non-breaking spaces: blank, the default message
        let blank = BackupUpdate {
            git_message: Some("\u{A0}\u{202F}".to_owned()),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&blank), Ok(()));
        assert_eq!(settings.current().backup.git_message, FRENCH_MESSAGE);
    }

    #[tag(unit)]
    #[test]
    fn a_control_character_at_an_end_of_an_entered_value_is_kept() {
        let (settings, _) = app_settings();
        let update = SettingsUpdate {
            mule_regex: Some("^Stock\u{1}".to_owned()),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&update), Ok(()));
        assert_eq!(settings.current().mule_regex, "^Stock\u{1}");
        let time = BackupUpdate {
            daily_time: Some("\u{1}7:05".to_owned()),
            ..BackupUpdate::default()
        };
        assert_eq!(
            settings.update_backup(&time),
            Err(SettingsError::InvalidDailyTime {
                time: "\u{1}7:05".to_owned()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_folder_typed_stays_as_it_is_trimmed() {
        assert_eq!(
            local_path(" F:\\OneDrive ").as_os_str(),
            PathBuf::from("F:\\OneDrive").as_os_str()
        );
    }

    /// The folder of the saves of the game under `folder`, relative to the fake store.
    fn game(folder: &str) -> PathBuf {
        saves(folder)
            .join("Saved Games")
            .join("Diablo II Resurrected")
    }

    /// Fake store with the user folders `folders` and the game folder under `with_saves`.
    fn users(folders: &[&str], with_saves: &[&str]) -> FakeStore {
        let mut directories: Vec<String> = folders.iter().map(|f| (*f).to_owned()).collect();
        for folder in with_saves {
            directories.push(format!("{folder}/Saved Games"));
            directories.push(format!("{folder}/Saved Games/Diablo II Resurrected"));
        }
        let directories: Vec<&str> = directories.iter().map(String::as_str).collect();
        FakeStore::new(&[], &directories)
    }

    #[tag(unit)]
    #[test]
    fn the_windows_profile_is_looked_at_first() {
        let store = users(&["profile", "home"], &["profile", "home"]);
        let profile = saves("profile");
        assert_eq!(
            detect_saves_dir(&store, Some(&profile), &saves("home")),
            game("profile")
        );
    }

    #[tag(unit)]
    #[test]
    fn the_home_folder_is_used_when_the_profile_has_no_saves_or_there_is_none() {
        let store = users(&["profile", "home"], &["home"]);
        let profile = saves("profile");
        for user_profile in [Some(profile.as_path()), None] {
            assert_eq!(
                detect_saves_dir(&store, user_profile, &saves("home")),
                game("home")
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_home_folder_is_the_fallback_when_nothing_is_found() {
        let store = users(&["profile", "home"], &[]);
        let profile = saves("profile");
        assert_eq!(
            detect_saves_dir(&store, Some(&profile), &saves("home")),
            game("home")
        );
    }

    #[tag(unit)]
    #[test]
    fn the_intervals_are_bounded_by_one_day_and_one_hour() {
        let (settings, _) = app_settings();
        let update = |minutes, seconds| SettingsUpdate {
            scan_interval_minutes: Some(minutes),
            live_scan_seconds: Some(seconds),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&update(1440, 3600)), Ok(()));
        assert_eq!(
            settings.update(&update(1441, 3600)),
            Err(SettingsError::ScanIntervalOutOfRange { max: 1440 })
        );
        assert_eq!(
            settings.update(&update(1440, 3601)),
            Err(SettingsError::LiveScanOutOfRange { max: 3600 })
        );
        let store = FakeSettingsStore::holding(StoredSettings {
            scan_interval_minutes: Some(1441),
            live_scan_seconds: Some(3601),
            backup_game_interval_minutes: Some(1441),
            ..StoredSettings::default()
        });
        let loaded = AppSettings::new(&configured("saves"), store, detected).current();
        assert_eq!(loaded.scan_interval_minutes, 1440);
        assert_eq!(loaded.live_scan_seconds, 3600);
        assert_eq!(loaded.backup.game_interval_minutes, 1440);
    }

    #[tag(unit)]
    #[test]
    fn the_copy_is_active_when_enabled_with_a_folder_and_git_follows_it() {
        let backup = |enabled, dir: &str, git| Backup {
            enabled,
            dir: dir.to_owned(),
            git,
            ..default_backup()
        };
        assert!(backup(true, "C:\\copies", false).active());
        assert!(!backup(true, " ", false).active());
        assert!(!backup(false, "C:\\copies", false).active());
        assert!(backup(true, "", true).git_active());
        assert!(!backup(true, "", false).git_active());
        assert!(!backup(false, "", true).git_active());
    }

    #[tag(unit)]
    #[test]
    fn a_time_of_day_is_read_from_its_text_and_written_as_hh_mm() {
        assert_eq!(TimeOfDay::parse(" 7:05 "), at(7, 5));
        assert_eq!(TimeOfDay::parse("23:59"), at(23, 59));
        assert_eq!(TimeOfDay::parse(" "), None);
        assert_eq!(TimeOfDay::parse("24:00"), None);
        assert_eq!(daily_time_text(at(7, 5)), "07:05");
        assert_eq!(daily_time_text(at(23, 59)), "23:59");
        assert_eq!(daily_time_text(None), "");
    }

    /// Settings whose folder of the saves is `C:\\D2R\\saves`, and their store.
    fn windows_settings() -> (AppSettings<FakeSettingsStore>, FakeSettingsStore) {
        let store = FakeSettingsStore::empty();
        (
            AppSettings::new(&configured("C:\\D2R\\saves"), store.clone(), detected),
            store,
        )
    }

    #[tag(unit)]
    #[test]
    fn an_update_of_the_copy_changes_the_given_values_and_writes_them() {
        let (settings, store) = windows_settings();
        let update = BackupUpdate {
            enabled: Some(true),
            dir: Some(" C:\\D2R\\copies ".to_owned()),
            on_startup: Some(false),
            game_interval_minutes: Some(MAX_SCAN_INTERVAL),
            daily_time: Some(" 7:05 ".to_owned()),
            git: Some(true),
            git_message: Some("  Copie du {date}  ".to_owned()),
            git_ssh_key: Some(" C:\\keys\\id ".to_owned()),
            kept_copies: Some(0),
            // the current version: accepted
            settings_version: Some(1),
        };
        assert_eq!(settings.update_backup(&update), Ok(()));
        let expected = Backup {
            enabled: true,
            dir: "C:\\D2R\\copies".to_owned(),
            on_startup: false,
            game_interval_minutes: MAX_SCAN_INTERVAL,
            daily_time: at(7, 5),
            git: true,
            git_message: "Copie du {date}".to_owned(),
            git_ssh_key: "C:\\keys\\id".to_owned(),
            kept_copies: 0,
        };
        assert_eq!(settings.current().backup, expected);
        assert_eq!(store.saved().last().map(|s| &s.backup), Some(&expected));
    }

    #[tag(unit)]
    #[test]
    fn absent_values_of_the_copy_are_unchanged_and_blank_ones_reset() {
        let (settings, store) = windows_settings();
        let configured = settings.current().backup;
        assert_eq!(settings.update_backup(&BackupUpdate::default()), Ok(()));
        assert_eq!(settings.current().backup, configured);
        assert_eq!(store.saved().len(), 1);
        let reset = BackupUpdate {
            enabled: Some(false),
            dir: Some(" ".to_owned()),
            game_interval_minutes: Some(0),
            daily_time: Some(" ".to_owned()),
            git_message: Some(" ".to_owned()),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&reset), Ok(()));
        let backup = settings.current().backup;
        assert_eq!((backup.dir.as_str(), backup.daily_time), ("", None));
        assert_eq!(backup.game_interval_minutes, 0);
        // a blank message: back to the default one of the language
        assert_eq!(backup.git_message, FRENCH_MESSAGE);
        assert!(!backup.active());
    }

    #[tag(unit)]
    #[test]
    fn an_update_of_the_copy_is_validated_field_by_field_in_a_fixed_order() {
        let (settings, store) = windows_settings();
        let refused = |update: BackupUpdate| settings.update_backup(&update).unwrap_err();
        let interval = SettingsError::BackupIntervalOutOfRange {
            max: MAX_SCAN_INTERVAL,
        };
        assert_eq!(
            refused(BackupUpdate {
                game_interval_minutes: Some(-1),
                daily_time: Some("25:00".to_owned()),
                ..BackupUpdate::default()
            }),
            interval
        );
        assert_eq!(
            refused(BackupUpdate {
                game_interval_minutes: Some(MAX_SCAN_INTERVAL + 1),
                kept_copies: Some(-1),
                ..BackupUpdate::default()
            }),
            interval
        );
        assert_eq!(
            refused(BackupUpdate {
                kept_copies: Some(-1),
                daily_time: Some("25:00".to_owned()),
                ..BackupUpdate::default()
            }),
            SettingsError::NegativeKeptCopies
        );
        assert_eq!(
            refused(BackupUpdate {
                daily_time: Some("25:00".to_owned()),
                git_message: Some("two\nlines".to_owned()),
                ..BackupUpdate::default()
            }),
            SettingsError::InvalidDailyTime {
                time: "25:00".to_owned()
            }
        );
        assert_eq!(
            refused(BackupUpdate {
                enabled: Some(true),
                git_message: Some("two\nlines".to_owned()),
                ..BackupUpdate::default()
            }),
            SettingsError::InvalidGitMessage {
                max: MAX_GIT_MESSAGE
            }
        );
        assert_eq!(
            refused(BackupUpdate {
                enabled: Some(true),
                dir: Some(" ".to_owned()),
                ..BackupUpdate::default()
            }),
            SettingsError::MissingBackupDir
        );
        // the configured folder is empty
        assert_eq!(
            refused(BackupUpdate {
                enabled: Some(true),
                ..BackupUpdate::default()
            }),
            SettingsError::MissingBackupDir
        );
        assert_eq!(
            refused(BackupUpdate {
                dir: Some("copies".to_owned()),
                ..BackupUpdate::default()
            }),
            SettingsError::RelativeBackupDir
        );
        assert_eq!(
            refused(BackupUpdate {
                dir: Some("\\copies".to_owned()),
                ..BackupUpdate::default()
            }),
            SettingsError::RelativeBackupDir
        );
        assert_eq!(settings.current(), settings_of_windows());
        assert_eq!(store.saved(), []);
    }

    /// The settings of [`windows_settings`].
    fn settings_of_windows() -> Settings {
        windows_settings().0.current()
    }

    #[tag(unit)]
    #[test]
    fn the_folder_of_the_copies_is_refused_in_the_folder_of_the_saves_whatever_the_case() {
        let (settings, _) = windows_settings();
        let dir = |dir: &str| {
            settings.update_backup(&BackupUpdate {
                dir: Some(dir.to_owned()),
                ..BackupUpdate::default()
            })
        };
        let inside = Err(SettingsError::BackupDirInsideSaves);
        assert_eq!(dir("C:\\D2R\\saves"), inside);
        assert_eq!(dir("c:\\d2r\\SAVES\\copies"), inside);
        assert_eq!(dir("C:\\D2R\\other\\..\\saves\\copies"), inside);
        assert_eq!(dir("C:\\D2R\\saves copies"), Ok(()));
        assert_eq!(dir("C:\\D2R"), Ok(()));
    }

    /// A settings store without file whose writes panic.
    struct PanickingStore;

    impl SettingsStore for PanickingStore {
        fn load(&self) -> Result<Option<StoredSettings>, String> {
            Ok(None)
        }

        fn save(&self, _: &Settings) -> io::Result<()> {
            panic!("the write panics");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_settings_survive_a_write_that_panics_and_keep_the_changes() {
        let settings = AppSettings::new(&configured("saves"), PanickingStore, detected);
        let update = SettingsUpdate {
            scan_interval_minutes: Some(25),
            ..SettingsUpdate::default()
        };
        let written = panic::catch_unwind(AssertUnwindSafe(|| settings.update(&update)));
        assert!(written.is_err());
        // the lock is poisoned: the settings still answer, with the change kept in memory
        assert_eq!(settings.current().scan_interval_minutes, 25);
    }

    #[tag(unit)]
    #[test]
    fn the_settings_are_at_version_1_at_start_up() {
        let (settings, _) = app_settings();
        assert_eq!(
            settings.versioned(),
            VersionedSettings {
                settings: configured_settings(),
                version: 1,
                saves_dir_imposed: true,
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn each_change_of_the_settings_adds_1_to_their_version() {
        let (settings, _) = windows_settings();
        let scan = SettingsUpdate {
            scan_interval_minutes: Some(20),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&scan), Ok(()));
        assert_eq!(settings.versioned().version, 2);
        let backup = BackupUpdate {
            on_startup: Some(false),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&backup), Ok(()));
        let versioned = settings.versioned();
        assert_eq!(versioned.version, 3);
        assert_eq!(versioned.settings, settings.current());
    }

    #[tag(unit)]
    #[test]
    fn a_change_without_any_new_value_keeps_the_version() {
        let (settings, store) = windows_settings();
        let same = SettingsUpdate {
            scan_interval_minutes: Some(10),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&same), Ok(()));
        assert_eq!(settings.update(&SettingsUpdate::default()), Ok(()));
        let same_backup = BackupUpdate {
            on_startup: Some(true),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&same_backup), Ok(()));
        assert_eq!(settings.versioned().version, 1);
        // still written, as before
        assert_eq!(store.saved().len(), 3);
    }

    #[tag(unit)]
    #[test]
    fn a_refused_change_keeps_the_version() {
        let (settings, _) = windows_settings();
        let refused = SettingsUpdate {
            scan_interval_minutes: Some(-1),
            ..SettingsUpdate::default()
        };
        assert!(settings.update(&refused).is_err());
        let refused_backup = BackupUpdate {
            dir: Some("copies".to_owned()),
            ..BackupUpdate::default()
        };
        assert!(settings.update_backup(&refused_backup).is_err());
        assert_eq!(settings.versioned().version, 1);
    }

    #[tag(unit)]
    #[test]
    fn a_change_made_on_another_version_is_refused_first_logged_and_changes_nothing() {
        let (settings, store) = windows_settings();
        let scan = SettingsUpdate {
            scan_interval_minutes: Some(20),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&scan), Ok(()));
        let before = settings.versioned();
        let saved = store.saved().len();
        // refused before the value out of range
        let stale = SettingsUpdate {
            live_scan_seconds: Some(-1),
            show_misc_items: Some(true),
            settings_version: Some(1),
            ..SettingsUpdate::default()
        };
        let (refused, logged) = captured(|| settings.update(&stale));
        assert_eq!(
            refused,
            Err(SettingsError::SettingsChanged {
                sent: 1,
                current: 2
            })
        );
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "Settings change refused: the settings changed since they were read (version 1 \
                 sent, version 2 current)"
                    .to_owned()
            )]
        );
        let stale_backup = BackupUpdate {
            game_interval_minutes: Some(-1),
            on_startup: Some(false),
            settings_version: Some(3),
            ..BackupUpdate::default()
        };
        let (refused, logged) = captured(|| settings.update_backup(&stale_backup));
        assert_eq!(
            refused,
            Err(SettingsError::SettingsChanged {
                sent: 3,
                current: 2
            })
        );
        assert_eq!(
            logged,
            [(
                Level::INFO,
                "Settings change refused: the settings changed since they were read (version 3 \
                 sent, version 2 current)"
                    .to_owned()
            )]
        );
        assert_eq!(settings.versioned(), before);
        assert_eq!(store.saved().len(), saved);
    }

    #[tag(unit)]
    #[test]
    fn a_change_made_on_the_current_version_is_accepted() {
        let (settings, _) = windows_settings();
        let scan = SettingsUpdate {
            scan_interval_minutes: Some(20),
            settings_version: Some(1),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&scan), Ok(()));
        let backup = BackupUpdate {
            on_startup: Some(false),
            settings_version: Some(2),
            ..BackupUpdate::default()
        };
        assert_eq!(settings.update_backup(&backup), Ok(()));
        assert_eq!(settings.versioned().version, 3);
    }

    #[tag(unit)]
    #[test]
    fn every_refusal_has_an_english_text_for_the_logs() {
        let texts = [
            (
                SettingsError::LiveScanOutOfRange { max: 3600 },
                "continuous scan must be between 0 and 3600 seconds",
            ),
            (
                SettingsError::InvalidMuleRegex {
                    description: "unclosed group".to_owned(),
                },
                "invalid mule pattern: unclosed group",
            ),
            (
                SettingsError::ScanIntervalOutOfRange { max: 1440 },
                "scan interval must be between 0 and 1440 minutes",
            ),
            (
                SettingsError::OverlayOpacityOutOfRange { min: 10, max: 100 },
                "overlay opacity must be between 10 and 100 percent",
            ),
            (
                SettingsError::BackupIntervalOutOfRange { max: 1440 },
                "backup interval while the game runs must be between 0 and 1440 minutes",
            ),
            (
                SettingsError::InvalidDailyTime {
                    time: "25:00".to_owned(),
                },
                "invalid daily backup time '25:00' (HH:mm expected)",
            ),
            (
                SettingsError::InvalidGitMessage { max: 200 },
                "the commit message must be one line of at most 200 characters",
            ),
            (
                SettingsError::NegativeKeptCopies,
                "the number of backups kept cannot be negative",
            ),
            (
                SettingsError::MissingBackupDir,
                "automatic backup enabled without a backup folder",
            ),
            (
                SettingsError::RelativeBackupDir,
                "the backup folder is not an absolute path",
            ),
            (
                SettingsError::BackupDirInsideSaves,
                "the backup folder is inside the saves folder",
            ),
            (
                SettingsError::UnknownLanguage {
                    value: "de".to_owned(),
                },
                "unknown language 'de' (accepted codes: en, fr)",
            ),
            (
                SettingsError::UnknownOverlayPlace {
                    value: "top".to_owned(),
                },
                "unknown overlay place 'top' (accepted values: left, centre, right)",
            ),
            (
                SettingsError::InvalidOverlayShortcut {
                    value: "Space".to_owned(),
                },
                "invalid overlay shortcut 'Space'",
            ),
            (SettingsError::GameModeLocked, "the game mode is locked"),
            (
                SettingsError::SettingsChanged {
                    sent: 3,
                    current: 5,
                },
                "the settings changed since they were read (version 3 sent, version 5 current)",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
            assert!(std::error::Error::source(&error).is_none());
        }
    }
}
