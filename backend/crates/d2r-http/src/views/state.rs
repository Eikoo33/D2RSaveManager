//! State of the manager and of the copy of the saves (`/api/status`, `/api/settings`,
//! `/api/backup`), as served.

use d2r_app::backup::git_sync::GitRepo;
use d2r_app::scan::library::ScanTrigger;
use d2r_core::game_mode::GameMode;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use serde::Serialize;

use super::history::BackupRunRow;

/// State of the manager (`GET /api/status`).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Status {
    /// The save folder.
    pub saves_dir: String,
    /// The save folder exists.
    pub saves_dir_exists: bool,
    /// Language of the interface.
    pub language: Language,
    /// Language of the items.
    pub item_language: Language,
    /// The game is running.
    pub game_running: bool,
    /// Active characters.
    pub character_count: usize,
    /// Archived characters.
    pub archived_count: usize,
    /// Listed items.
    pub item_count: usize,
    /// End of the last scan, in milliseconds since 1970.
    pub scanned_at: i64,
    /// Fingerprint of the saves: its 64 bits in lower case hexadecimal, without leading zeros.
    pub revision: String,
    /// The mode shown: the one of the settings, even when no save of it exists.
    pub game_mode: GameMode,
    /// The modes of all the saves found, in the order of `GameMode::ALL`.
    pub game_modes: Vec<GameMode>,
    /// What started the last scan.
    pub last_scan_trigger: Option<ScanTrigger>,
    /// Interval of the automatic scan, in minutes.
    pub scan_interval_minutes: i32,
    /// Next automatic scan, in milliseconds since 1970; 0 if none.
    pub next_scan_at: i64,
    /// Expression recognizing a mule.
    pub mule_regex: String,
    /// The continuous scan is active (the game runs).
    pub live_scan: bool,
    /// Version of the application (`1.2.0`).
    pub version: &'static str,
    /// Version of the settings (1 at start-up, 1 more at each change): a change sent with
    /// another version is refused.
    pub settings_version: u64,
    /// Novelties of the collection of the mode shown: 0 when it is not started.
    pub collection_novelties: usize,
}

/// The settings (`GET /api/settings`).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SettingsView {
    /// The save folder.
    pub saves_dir: String,
    /// Whether the save folder is imposed at start-up by the configuration.
    pub saves_dir_imposed: bool,
    /// Language of the interface.
    pub language: Language,
    /// Language of the items.
    pub item_language: Language,
    /// Interval of the automatic scan, in minutes.
    pub scan_interval_minutes: i32,
    /// Expression recognizing a mule.
    pub mule_regex: String,
    /// Continuous scan while the game runs, in seconds.
    pub live_scan_seconds: i32,
    /// Whether the miscellaneous items are listed.
    pub show_misc_items: bool,
    /// Whether the dated collections are used.
    pub dated_collections: bool,
    /// Lowest level of the events written to the logs: `error`, `warn`, `info` or `debug`.
    pub log_level: &'static str,
    /// Kind of game of the mode chosen.
    pub game_kind: GameKind,
    /// Hardcore mode chosen (otherwise softcore).
    pub hardcore: bool,
    /// The mode chosen is locked: a change of it is refused.
    pub game_mode_locked: bool,
    /// Highest number of item cards shown at once: set only in the file of the settings.
    pub max_floating_cards: u32,
    /// Opacity of the overlay, in percent.
    pub overlay_opacity: i32,
    /// Whether the overlay starts and stops with the game.
    pub overlay_start_with_game: bool,
    /// Place of the overlay at the top of the screen: `left`, `centre` or `right`.
    pub overlay_place: &'static str,
    /// Shortcut that opens and folds the overlay: `Ctrl+Space`.
    pub overlay_shortcut: String,
    /// Version of the settings (1 at start-up, 1 more at each change): a change sent with
    /// another version is refused.
    pub settings_version: u64,
}

/// Settings and state of the copy of the saves (`GET /api/backup`).
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BackupOverview {
    /// Copy enabled.
    pub enabled: bool,
    /// Target folder, empty = none.
    pub dir: String,
    /// The target folder is set and exists.
    pub dir_exists: bool,
    /// A copy when the backend starts.
    pub on_startup: bool,
    /// Interval of the copies while the game runs, in minutes.
    pub game_interval_minutes: i32,
    /// Time of the daily copy (`HH:mm`), empty = none.
    pub daily_time: String,
    /// Commit and push after each copy.
    pub git: bool,
    /// Template of the commit message.
    pub git_message: String,
    /// Default template of the commit message, in the interface language.
    pub default_git_message: &'static str,
    /// Private SSH key of the push, empty = the ssh of the machine.
    pub git_ssh_key: String,
    /// Number of dated backups kept of each game mode after a copy, 0 = all.
    pub kept_copies: u32,
    /// A copy is running.
    pub running: bool,
    /// The game is running.
    pub game_running: bool,
    /// Next daily copy, in milliseconds since 1970; 0 if none.
    pub next_daily_at: i64,
    /// Next copy while the game runs, in milliseconds since 1970; 0 if none.
    pub next_game_at: i64,
    /// The last copy, none before the first one.
    pub last_run: Option<BackupRunRow>,
    /// The git repository that holds the save folder.
    pub git_repo: GitRepo,
    /// Version of the settings (1 at start-up, 1 more at each change): a change sent with
    /// another version is refused.
    pub settings_version: u64,
}

#[cfg(test)]
mod tests {
    use d2r_app::backup::git_sync::GitRepo;
    use d2r_app::scan::library::ScanTrigger;
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_test_tag::tag;

    use super::{BackupOverview, SettingsView, Status};

    #[tag(unit)]
    #[test]
    fn the_status_is_written_with_the_names_of_the_api() {
        // golden `api/en/status.json`, markers replaced
        let status = Status {
            saves_dir: "C:/saves".to_owned(),
            saves_dir_exists: true,
            language: Language::En,
            item_language: Language::Fr,
            game_running: false,
            character_count: 7,
            archived_count: 1,
            item_count: 439,
            scanned_at: 1_767_225_600_000,
            revision: "-1f".to_owned(),
            game_mode: GameMode::new(GameKind::Expansion, true),
            game_modes: vec![
                GameMode::default(),
                GameMode::new(GameKind::Expansion, true),
            ],
            last_scan_trigger: Some(ScanTrigger::Startup),
            scan_interval_minutes: 0,
            next_scan_at: 0,
            mule_regex: "^(Mule|Toto)".to_owned(),
            live_scan: false,
            version: "1.2.0",
            settings_version: 4,
            collection_novelties: 3,
        };
        assert_eq!(
            serde_json::to_string(&status).expect("serializable"),
            r#"{"savesDir":"C:/saves","savesDirExists":true,"language":"en","itemLanguage":"fr","gameRunning":false,"characterCount":7,"archivedCount":1,"itemCount":439,"scannedAt":1767225600000,"revision":"-1f","gameMode":{"gameKind":"expansion","hardcore":true},"gameModes":[{"gameKind":"rotw","hardcore":false},{"gameKind":"expansion","hardcore":true}],"lastScanTrigger":"STARTUP","scanIntervalMinutes":0,"nextScanAt":0,"muleRegex":"^(Mule|Toto)","liveScan":false,"version":"1.2.0","settingsVersion":4,"collectionNovelties":3}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_settings_are_written_with_the_names_of_the_api() {
        // golden `api/en/settings.json`
        let settings = SettingsView {
            saves_dir: "C:/saves".to_owned(),
            saves_dir_imposed: true,
            language: Language::Fr,
            item_language: Language::En,
            scan_interval_minutes: 5,
            mule_regex: "^Mule".to_owned(),
            live_scan_seconds: 2,
            show_misc_items: true,
            dated_collections: false,
            log_level: "debug",
            game_kind: GameKind::Expansion,
            hardcore: true,
            game_mode_locked: true,
            max_floating_cards: 6,
            overlay_opacity: 80,
            overlay_start_with_game: false,
            overlay_place: "right",
            overlay_shortcut: "Ctrl+Alt+F5".to_owned(),
            settings_version: 3,
        };
        assert_eq!(
            serde_json::to_string(&settings).expect("serializable"),
            r#"{"savesDir":"C:/saves","savesDirImposed":true,"language":"fr","itemLanguage":"en","scanIntervalMinutes":5,"muleRegex":"^Mule","liveScanSeconds":2,"showMiscItems":true,"datedCollections":false,"logLevel":"debug","gameKind":"expansion","hardcore":true,"gameModeLocked":true,"maxFloatingCards":6,"overlayOpacity":80,"overlayStartWithGame":false,"overlayPlace":"right","overlayShortcut":"Ctrl+Alt+F5","settingsVersion":3}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn the_backup_overview_is_written_with_the_names_of_the_api() {
        // golden `api/en/backup.json`
        let overview = BackupOverview {
            enabled: false,
            dir: String::new(),
            dir_exists: false,
            on_startup: true,
            game_interval_minutes: 30,
            daily_time: "22:00".to_owned(),
            git: false,
            git_message: "{date}".to_owned(),
            default_git_message: "D2R backup of {date} at {time} ({trigger})",
            git_ssh_key: String::new(),
            kept_copies: 10,
            running: false,
            game_running: true,
            next_daily_at: 1,
            next_game_at: 2,
            last_run: None,
            git_repo: GitRepo {
                git_found: true,
                repo: Some("C:/saves".to_owned()),
                branch: Some("main".to_owned()),
                upstream: None,
                error: None,
            },
            settings_version: 5,
        };
        assert_eq!(
            serde_json::to_string(&overview).expect("serializable"),
            r#"{"enabled":false,"dir":"","dirExists":false,"onStartup":true,"gameIntervalMinutes":30,"dailyTime":"22:00","git":false,"gitMessage":"{date}","defaultGitMessage":"D2R backup of {date} at {time} ({trigger})","gitSshKey":"","keptCopies":10,"running":false,"gameRunning":true,"nextDailyAt":1,"nextGameAt":2,"lastRun":null,"gitRepo":{"gitFound":true,"repo":"C:/saves","branch":"main","upstream":null,"error":null},"settingsVersion":5}"#
        );
    }
}
