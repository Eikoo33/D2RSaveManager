//! Settings of the application (port of the Java `AppSettings`): folder of the saves, language
//! of the interface and of the items, interval of the scan, continuous scan, pattern of the
//! mules and copy of the saves. The configured values (environment) are the defaults, the
//! file of the settings (`SettingsStore` port) wins over them, except for the folder of the
//! saves, where a configured folder wins over the file (`RG-REG-01`).
//!
//! Unlike Java, there is no current language: setting the language of the interface changes
//! no global state, the language is passed as an argument to the use cases.

use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use d2r_core::language::Language;
use regex::{Regex, RegexBuilder};

use crate::java_text::{is_blank, trim as java_trim};
use crate::save_store::SaveStore;
use crate::settings_store::{SettingsStore, StoredSettings};

/// Highest interval of the automatic scan and of the copies while the game runs, in minutes.
pub const MAX_SCAN_INTERVAL: i32 = 24 * 60;
/// Highest interval of the continuous scan, in seconds.
pub const MAX_LIVE_SECONDS: i32 = 3600;
/// Names starting with « Mule » or « Toto ».
pub const DEFAULT_MULE_REGEX: &str = "^(Mule|Toto)";
/// Template of the commit message: « Sauvegarde D2R du 07/12/2026 à 22:00:00 (Quotidienne) ».
pub const DEFAULT_GIT_MESSAGE: &str = "Sauvegarde D2R du {date} à {time} ({trigger})";
/// Longest commit message, in UTF-16 units like a Java `String`.
pub const MAX_GIT_MESSAGE: usize = 200;
/// Time of the daily copy when the configured one is invalid.
const DEFAULT_DAILY_TIME: &str = "22:00";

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
    /// Copy of the saves to a dated folder.
    pub backup: Backup,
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
    /// Time of the daily copy (`HH:mm`, local time), empty = none.
    pub daily_time: String,
    /// After each copy: commit of the saves folder, then push (see the business rules).
    pub git: bool,
    /// Template of the commit message: `{date}`, `{time}`, `{trigger}` are replaced.
    pub git_message: String,
    /// Private SSH key of the push (path as typed), empty = the ssh of the machine.
    pub git_ssh_key: String,
}

/// Values configured by the environment (`D2R_…` variables), the defaults of the settings.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfiguredSettings {
    /// Folder of the saves, blank = the saved one, else detection.
    pub saves_dir: String,
    /// Language of the interface.
    pub language: String,
    /// Language of the items, blank = English.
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
    /// The defaults of the Java `application.properties`.
    fn default() -> Self {
        ConfiguredSettings {
            saves_dir: String::new(),
            language: "fr".to_owned(),
            item_language: "en".to_owned(),
            scan_interval_minutes: 10,
            mule_regex: DEFAULT_MULE_REGEX.to_owned(),
            live_scan_seconds: 2,
            backup_enabled: false,
            backup_dir: String::new(),
            backup_on_startup: true,
            backup_game_interval_minutes: 30,
            backup_daily_time: DEFAULT_DAILY_TIME.to_owned(),
            backup_git: false,
            backup_git_message: String::new(),
        }
    }
}

/// The settings, shared between threads, and their file.
pub struct AppSettings<S> {
    store: S,
    current: Mutex<Settings>,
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
            (!is_blank(&configured.saves_dir)).then(|| path_of(&configured.saves_dir));
        let mut settings = Settings {
            saves_dir: PathBuf::new(),
            language: Language::parse(&configured.language),
            // by default: interface in French, items in English
            item_language: if is_blank(&configured.item_language) {
                Language::En
            } else {
                Language::parse(&configured.item_language)
            },
            scan_interval_minutes: clamp_interval(configured.scan_interval_minutes),
            live_scan_seconds: clamp_live(configured.live_scan_seconds),
            mule_regex: if is_valid_regex(&configured.mule_regex) {
                java_trim(&configured.mule_regex).to_owned()
            } else {
                DEFAULT_MULE_REGEX.to_owned()
            },
            backup: Backup {
                enabled: configured.backup_enabled,
                dir: java_trim(&configured.backup_dir).to_owned(),
                on_startup: configured.backup_on_startup,
                game_interval_minutes: clamp_interval(configured.backup_game_interval_minutes),
                daily_time: if is_valid_daily_time(&configured.backup_daily_time) {
                    java_trim(&configured.backup_daily_time).to_owned()
                } else {
                    DEFAULT_DAILY_TIME.to_owned()
                },
                git: configured.backup_git,
                git_message: if is_valid_git_message(&configured.backup_git_message) {
                    java_trim(&configured.backup_git_message).to_owned()
                } else {
                    DEFAULT_GIT_MESSAGE.to_owned()
                },
                git_ssh_key: String::new(),
            },
        };
        let saved_dir = match store.load() {
            Ok(Some(stored)) => apply(&mut settings, stored),
            Ok(None) => None,
            Err(reason) => {
                tracing::warn!("Unreadable settings: {reason}");
                None
            }
        };
        settings.saves_dir = configured_dir
            .or(saved_dir)
            .unwrap_or_else(detect_saves_dir);
        tracing::info!("Saves folder: {}", settings.saves_dir.display());
        AppSettings {
            store,
            current: Mutex::new(settings),
        }
    }

    /// The current settings.
    pub fn current(&self) -> Settings {
        self.current.lock().expect("settings").clone()
    }

    /// Changes the settings given by `update` (absent = unchanged; a blank folder or language
    /// too) and writes them. Nothing changes if a value is refused. A write that fails is
    /// logged, and the changes are kept in memory.
    pub fn update(&self, update: &SettingsUpdate) -> Result<(), SettingsError> {
        let mut settings = self.current.lock().expect("settings");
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
        if let Some(minutes) = update.scan_interval_minutes {
            if !(0..=MAX_SCAN_INTERVAL).contains(&minutes) {
                return Err(SettingsError::ScanIntervalOutOfRange {
                    max: MAX_SCAN_INTERVAL,
                });
            }
            settings.scan_interval_minutes = minutes;
        }
        if let Some(regex) = &update.mule_regex {
            settings.mule_regex = java_trim(regex).to_owned();
        }
        if let Some(seconds) = update.live_scan_seconds {
            settings.live_scan_seconds = seconds;
        }
        if let Some(dir) = update.saves_dir.as_deref().filter(|d| !is_blank(d)) {
            settings.saves_dir = local_path(dir);
        }
        if let Some(language) = update.language.as_deref().filter(|l| !is_blank(l)) {
            settings.language = Language::parse(language);
        }
        if let Some(language) = update.item_language.as_deref().filter(|l| !is_blank(l)) {
            settings.item_language = Language::parse(language);
        }
        if let Err(error) = self.store.save(&settings) {
            tracing::warn!("Could not save the settings: {error}");
        }
        Ok(())
    }
}

/// Changes of the settings of the interface (⚙ Settings and **Scans** tab), absent =
/// unchanged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsUpdate {
    /// Folder of the saves, as typed (see [`local_path`]); blank = unchanged.
    pub saves_dir: Option<String>,
    /// Language of the interface; blank = unchanged.
    pub language: Option<String>,
    /// Language of the items; blank = unchanged.
    pub item_language: Option<String>,
    /// Interval of the automatic scan, 0 to [`MAX_SCAN_INTERVAL`] minutes.
    pub scan_interval_minutes: Option<i32>,
    /// Pattern of the mules, trimmed.
    pub mule_regex: Option<String>,
    /// Continuous scan, 0 to [`MAX_LIVE_SECONDS`] seconds.
    pub live_scan_seconds: Option<i32>,
}

/// A refused change of the settings.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingsError {
    /// The continuous scan is not between 0 and `max` seconds.
    LiveScanOutOfRange {
        /// Highest value.
        max: i32,
    },
    /// The pattern of the mules is not a valid regular expression.
    InvalidMuleRegex {
        /// Description of the error given by the `regex` crate.
        description: String,
    },
    /// The interval of the scan is not between 0 and `max` minutes.
    ScanIntervalOutOfRange {
        /// Highest value.
        max: i32,
    },
}

/// Folder of the saves of the game in `Saved Games`.
const GAME_FOLDER: &str = "Diablo II Resurrected";

/// Looks for the folder of the saves of the game (Windows or WSL): in the Windows profile
/// (`USERPROFILE`, absent outside Windows), in the home folder, then in the folders of the
/// Windows users seen from WSL (`wsl_users`, none if it cannot be listed); failing that, the
/// one of the home folder.
pub fn detect_saves_dir(
    store: &dyn SaveStore,
    user_profile: Option<&Path>,
    user_home: &Path,
    wsl_users: &Path,
) -> PathBuf {
    let game = |user: &Path| user.join("Saved Games").join(GAME_FOLDER);
    let home = game(user_home);
    // the Windows users are listed only if needed
    let users = std::iter::once_with(|| store.list(wsl_users).unwrap_or_default()).flatten();
    user_profile
        .map(game)
        .into_iter()
        .chain([home.clone()])
        .chain(users.map(|user| game(&user)))
        .find(|dir| store.is_directory(dir))
        .unwrap_or(home)
}

/// A path typed by the user. Outside Windows (WSL), a Windows path `F:\folder` becomes
/// `/mnt/f/folder`, where WSL mounts the drives: otherwise it would not be absolute
/// (`RG-REG-02`).
pub fn local_path(path: &str) -> PathBuf {
    local_path_on(path, cfg!(windows))
}

/// [`local_path`] on Windows (`windows`) or elsewhere.
fn local_path_on(path: &str, windows: bool) -> PathBuf {
    let path = java_trim(path);
    if !windows && let Some((drive, rest)) = windows_drive(path) {
        let rest = rest.replace('\\', "/");
        return path_of(&format!("/mnt/{}/{rest}", drive.to_ascii_lowercase()));
    }
    path_of(path)
}

/// The drive letter of a Windows path `F:`, `F:\…` or `F:/…`, and what follows the
/// separator.
fn windows_drive(path: &str) -> Option<(char, &str)> {
    let mut chars = path.chars();
    let drive = chars.next().filter(char::is_ascii_alphabetic)?;
    let after_colon = chars.as_str().strip_prefix(':')?;
    if after_colon.is_empty() {
        return Some((drive, ""));
    }
    after_colon
        .strip_prefix(['\\', '/'])
        .map(|rest| (drive, rest))
}

/// Applies the valid values of the file to `settings`, and returns its non-blank folder of
/// the saves.
fn apply(settings: &mut Settings, stored: StoredSettings) -> Option<PathBuf> {
    if let Some(language) = stored.language {
        settings.language = Language::parse(&language);
    }
    // settings without language of the items: the default one is kept
    if let Some(language) = stored.item_language.filter(|l| !is_blank(l)) {
        settings.item_language = Language::parse(&language);
    }
    if let Some(minutes) = stored.scan_interval_minutes {
        settings.scan_interval_minutes = clamp_interval(minutes);
    }
    if let Some(seconds) = stored.live_scan_seconds {
        settings.live_scan_seconds = clamp_live(seconds);
    }
    let backup = &mut settings.backup;
    if let Some(enabled) = stored.backup_enabled {
        backup.enabled = enabled;
    }
    if let Some(dir) = stored.backup_dir {
        backup.dir = java_trim(&dir).to_owned();
    }
    if let Some(on_startup) = stored.backup_on_startup {
        backup.on_startup = on_startup;
    }
    if let Some(minutes) = stored.backup_game_interval_minutes {
        backup.game_interval_minutes = clamp_interval(minutes);
    }
    if let Some(time) = stored.backup_daily_time.filter(|t| is_valid_daily_time(t)) {
        backup.daily_time = java_trim(&time).to_owned();
    }
    if let Some(git) = stored.backup_git {
        backup.git = git;
    }
    if let Some(message) = stored
        .backup_git_message
        .filter(|m| is_valid_git_message(m))
    {
        backup.git_message = java_trim(&message).to_owned();
    }
    if let Some(key) = stored.backup_git_ssh_key {
        backup.git_ssh_key = java_trim(&key).to_owned();
    }
    if let Some(regex) = stored.mule_regex {
        if is_valid_regex(&regex) {
            settings.mule_regex = java_trim(&regex).to_owned();
        } else {
            tracing::warn!("Invalid mule pattern ignored: {regex}");
        }
    }
    stored
        .saves_dir
        .filter(|dir| !is_blank(dir))
        .map(|dir| path_of(&dir))
}

/// A path like `Path.of` in Java: redundant and trailing separators removed, the separators
/// of the system.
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
/// Deviation from Java (decision of the user, 2026-12-09): the Java validated the pattern
/// with `java.util.regex`; a pattern with a lookaround or a back-reference, accepted there,
/// is refused here.
fn is_valid_regex(regex: &str) -> bool {
    mule_regex(regex).is_ok()
}

/// The pattern of the mules `regex`, trimmed, case insensitive.
fn mule_regex(regex: &str) -> Result<Regex, regex::Error> {
    RegexBuilder::new(java_trim(regex))
        .case_insensitive(true)
        .build()
}

/// A time `H:mm` or `HH:mm` (ASCII digits, like `\d` in Java), or a blank text (daily copy
/// disabled).
fn is_valid_daily_time(time: &str) -> bool {
    is_blank(time) || DAILY_TIME.is_match(java_trim(time))
}

/// `HH:mm` of a daily copy, the hour on one or two digits.
static DAILY_TIME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^(?:[01]?[0-9]|2[0-3]):[0-5][0-9]$").expect("valid pattern"));

/// Whether a commit message is one non-blank line of at most [`MAX_GIT_MESSAGE`] UTF-16
/// units once trimmed.
pub fn is_valid_git_message(message: &str) -> bool {
    !is_blank(message)
        && java_trim(message).encode_utf16().count() <= MAX_GIT_MESSAGE
        && !message.contains(['\n', '\r'])
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::language::Language::{En, Fr};
    use tracing::Level;

    use super::{
        AppSettings, Backup, ConfiguredSettings, DEFAULT_GIT_MESSAGE, DEFAULT_MULE_REGEX,
        MAX_GIT_MESSAGE, MAX_LIVE_SECONDS, MAX_SCAN_INTERVAL, Settings, SettingsError,
        SettingsUpdate, detect_saves_dir, is_valid_git_message, local_path, local_path_on,
    };
    use crate::fake_settings_store::FakeSettingsStore;
    use crate::fake_store::{FakeStore, saves};
    use crate::log_capture::captured;
    use crate::settings_store::StoredSettings;

    /// Folder found by the detection.
    fn detected() -> PathBuf {
        PathBuf::from("detected")
    }

    /// Configured values like those of the Java `application.properties`, with a folder.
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
            daily_time: "22:00".to_owned(),
            git: false,
            git_message: DEFAULT_GIT_MESSAGE.to_owned(),
            git_ssh_key: String::new(),
        }
    }

    #[test]
    fn the_defaults_are_those_of_the_java_application_properties() {
        assert_eq!(ConfiguredSettings::default(), configured(""));
    }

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
                backup: default_backup(),
            }
        );
        assert_eq!(store.saved(), []);
    }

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
        assert_eq!(settings.backup.daily_time, "22:00");
        assert_eq!(settings.backup.git_message, DEFAULT_GIT_MESSAGE);
    }

    #[test]
    fn valid_configured_values_are_kept_trimmed() {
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
                backup: Backup {
                    enabled: true,
                    dir: "/copies".to_owned(),
                    on_startup: false,
                    game_interval_minutes: 45,
                    daily_time: "7:05".to_owned(),
                    git: true,
                    git_message: "Copie {date}".to_owned(),
                    git_ssh_key: String::new(),
                },
            }
        );
    }

    #[test]
    fn the_configured_folder_is_written_like_a_java_path() {
        let settings = settings(&configured("dir//saves/"), &FakeSettingsStore::empty());
        assert_eq!(
            settings.saves_dir.as_os_str(),
            PathBuf::from("dir").join("saves").as_os_str()
        );
    }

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
        assert_eq!(settings.backup.daily_time, "");
    }

    #[test]
    fn without_configured_or_saved_folder_the_detected_one_is_used() {
        let ((), logged) = captured(|| {
            let settings = settings(&configured(" "), &FakeSettingsStore::empty());
            assert_eq!(settings.saves_dir, detected());
        });
        assert_eq!(logged, [(Level::INFO, "Saves folder: detected".to_owned())]);
    }

    #[test]
    fn the_values_of_the_file_win_over_the_configured_ones() {
        let store = FakeSettingsStore::holding(StoredSettings {
            saves_dir: Some("saved".to_owned()),
            language: Some("en".to_owned()),
            item_language: Some("fr".to_owned()),
            scan_interval_minutes: Some(0),
            live_scan_seconds: Some(30),
            mule_regex: Some(" ^Stock ".to_owned()),
            backup_enabled: Some(true),
            backup_dir: Some(" /copies ".to_owned()),
            backup_on_startup: Some(false),
            backup_game_interval_minutes: Some(45),
            backup_daily_time: Some(" 07:05 ".to_owned()),
            backup_git: Some(true),
            backup_git_message: Some(" Copie du {date} ".to_owned()),
            backup_git_ssh_key: Some(" C:\\Users\\Me\\.ssh\\id_ed25519 ".to_owned()),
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
                backup: Backup {
                    enabled: true,
                    dir: "/copies".to_owned(),
                    on_startup: false,
                    game_interval_minutes: 45,
                    daily_time: "07:05".to_owned(),
                    git: true,
                    git_message: "Copie du {date}".to_owned(),
                    git_ssh_key: "C:\\Users\\Me\\.ssh\\id_ed25519".to_owned(),
                },
            }
        );
        assert_eq!(store.saved(), []);
    }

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

    #[test]
    fn the_values_absent_from_the_file_are_the_configured_ones() {
        let store = FakeSettingsStore::holding(StoredSettings::default());
        let expected = settings(&configured(""), &FakeSettingsStore::empty());
        assert_eq!(settings(&configured(""), &store), expected);
    }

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
        // a blank language is English, like any unknown one
        assert_eq!(settings.language, En);
        assert_eq!(settings.item_language, Fr);
        assert_eq!(settings.scan_interval_minutes, MAX_SCAN_INTERVAL);
        assert_eq!(settings.live_scan_seconds, 0);
        assert_eq!(settings.mule_regex, "^Stock");
        assert_eq!(settings.backup.game_interval_minutes, 0);
        assert_eq!(settings.backup.daily_time, "08:00");
        assert_eq!(settings.backup.git_message, "Copie");
        assert_eq!(
            logged,
            [
                (Level::WARN, "Invalid mule pattern ignored: (".to_owned()),
                (Level::INFO, "Saves folder: detected".to_owned())
            ]
        );
    }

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
                (Level::INFO, "Saves folder: saves".to_owned())
            ]
        );
    }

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
        // counted in UTF-16 units, like a Java string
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

    #[test]
    fn an_update_changes_the_given_values_writes_them_and_is_reloaded() {
        let (settings, store) = app_settings();
        let update = SettingsUpdate {
            saves_dir: Some(" other ".to_owned()),
            language: Some("en".to_owned()),
            item_language: Some("fr".to_owned()),
            scan_interval_minutes: Some(0),
            mule_regex: Some(" ^Stock ".to_owned()),
            live_scan_seconds: Some(30),
        };
        assert_eq!(settings.update(&update), Ok(()));
        let expected = Settings {
            saves_dir: PathBuf::from("other"),
            language: En,
            item_language: Fr,
            scan_interval_minutes: 0,
            live_scan_seconds: 30,
            mule_regex: "^Stock".to_owned(),
            backup: default_backup(),
        };
        assert_eq!(settings.current(), expected);
        assert_eq!(store.saved(), std::slice::from_ref(&expected));
        let reloaded = AppSettings::new(&configured(""), store, detected).current();
        assert_eq!(reloaded, expected);
    }

    #[test]
    fn absent_or_blank_values_are_unchanged_but_the_settings_are_written() {
        let (settings, store) = app_settings();
        let before = settings.current();
        let update = SettingsUpdate {
            saves_dir: Some(" ".to_owned()),
            language: Some(String::new()),
            item_language: Some(" ".to_owned()),
            ..SettingsUpdate::default()
        };
        assert_eq!(settings.update(&update), Ok(()));
        assert_eq!(settings.current(), before);
        assert_eq!(store.saved(), [before]);
    }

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

    #[test]
    fn a_pattern_that_only_java_accepts_is_refused() {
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

    #[test]
    fn a_folder_typed_as_a_windows_path_is_a_wsl_mount_outside_windows() {
        assert_eq!(
            local_path_on("F:\\OneDrive\\D2", false),
            PathBuf::from("/mnt/f/OneDrive/D2")
        );
        assert_eq!(
            local_path_on(" c:/Users/x ", false),
            PathBuf::from("/mnt/c/Users/x")
        );
        assert_eq!(local_path_on("D:", false), PathBuf::from("/mnt/d"));
        assert_eq!(local_path_on("D:\\", false), PathBuf::from("/mnt/d"));
        assert_eq!(local_path_on("/home/a", false), PathBuf::from("/home/a"));
        assert_eq!(local_path_on("relative", false), PathBuf::from("relative"));
        // neither a drive letter nor a separator after the colon
        assert_eq!(local_path_on("1:/x", false), PathBuf::from("1:/x"));
        assert_eq!(local_path_on("é:/x", false), PathBuf::from("é:/x"));
        assert_eq!(local_path_on("F:x", false), PathBuf::from("F:x"));
        assert_eq!(local_path_on("F", false), PathBuf::from("F"));
        assert_eq!(local_path_on("Fx/y", false), PathBuf::from("Fx/y"));
    }

    #[test]
    fn a_folder_typed_on_windows_stays_as_it_is_trimmed() {
        assert_eq!(
            local_path_on(" F:\\OneDrive ", true).as_os_str(),
            PathBuf::from("F:\\OneDrive").as_os_str()
        );
        assert_eq!(
            local_path("F:\\OneDrive"),
            local_path_on("F:\\OneDrive", cfg!(windows))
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

    #[test]
    fn the_windows_profile_is_looked_at_first() {
        let store = users(&["profile", "home"], &["profile", "home"]);
        let profile = saves("profile");
        assert_eq!(
            detect_saves_dir(&store, Some(&profile), &saves("home"), &saves("users")),
            game("profile")
        );
    }

    #[test]
    fn the_home_folder_is_used_when_the_profile_has_no_saves_or_there_is_none() {
        let store = users(&["profile", "home"], &["home"]);
        let profile = saves("profile");
        for user_profile in [Some(profile.as_path()), None] {
            assert_eq!(
                detect_saves_dir(&store, user_profile, &saves("home"), &saves("users")),
                game("home")
            );
        }
    }

    #[test]
    fn the_first_windows_user_with_saves_is_found_under_wsl() {
        let store = users(&["users", "users/Public", "users/alex"], &["users/alex"]);
        assert_eq!(
            detect_saves_dir(&store, None, &saves("home"), &saves("users")),
            game("users/alex")
        );
    }

    #[test]
    fn the_home_folder_is_the_fallback_when_nothing_is_found() {
        // no folder of the Windows users, an unlistable one, users without saves
        let absent = users(&[], &[]);
        let unlistable = users(&["users"], &["users/alex"]).with_unlistable("users");
        let without_saves = users(&["users", "users/Public"], &[]);
        for store in [absent, unlistable, without_saves] {
            assert_eq!(
                detect_saves_dir(&store, None, &saves("home"), &saves("users")),
                game("home")
            );
        }
    }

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
}
