//! The file of the settings, `settings.json` (`SettingsStore` port).

use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};

use d2r_app::settings::settings_store::{SettingsStore, StoredSettings};
use d2r_app::settings::{Settings, daily_time_text};
use serde_json::{Map, Value};

use crate::json_file;

/// Line separator of Windows (the backend runs on Windows only).
const LINE_SEPARATOR: &str = "\r\n";

/// `settings.json`, in the format written by earlier versions (one key per line, `" : "`
/// between a key and its value, two spaces of indent, `\r\n`), which the installers read back.
#[derive(Clone, Debug)]
pub struct JsonSettingsStore {
    file: PathBuf,
}

impl JsonSettingsStore {
    /// The settings in `file`.
    pub fn new(file: PathBuf) -> Self {
        JsonSettingsStore { file }
    }

    /// Folder of the data of the application: the one of the file of the settings, or the
    /// current folder if it has none (the file is a root).
    pub fn data_dir(&self) -> PathBuf {
        std::path::absolute(&self.file)
            .ok()
            .and_then(|file| file.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

impl SettingsStore for JsonSettingsStore {
    fn load(&self) -> Result<Option<StoredSettings>, String> {
        json_file::load(&self.file, parse)
    }

    /// Writes into a temporary file of the same folder, then renames it over the file.
    fn save(&self, settings: &Settings) -> io::Result<()> {
        json_file::replace(&self.file, json(settings).as_bytes())
    }
}

/// The settings of the file text `text` (a byte order mark ignored); why it cannot be read
/// otherwise (not JSON, not an object).
pub(crate) fn parse(text: &str) -> Result<StoredSettings, String> {
    let value: Value = serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(text))
        .map_err(|e| e.to_string())?;
    let Value::Object(map) = value else {
        return Err("not a JSON object".to_owned());
    };
    Ok(StoredSettings {
        saves_dir: string(&map, "savesDir"),
        language: string(&map, "language"),
        item_language: string(&map, "itemLanguage"),
        scan_interval_minutes: int(&map, "scanIntervalMinutes"),
        live_scan_seconds: int(&map, "liveScanSeconds"),
        mule_regex: string(&map, "muleRegex"),
        show_misc_items: boolean(&map, "showMiscItems"),
        dated_collections: boolean(&map, "datedCollections"),
        log_level: string(&map, "logLevel"),
        game_kind: string(&map, "gameKind"),
        hardcore: boolean(&map, "hardcore"),
        game_mode_locked: boolean(&map, "gameModeLocked"),
        max_floating_cards: int(&map, "maxFloatingCards"),
        overlay_opacity: int(&map, "overlayOpacity"),
        overlay_start_with_game: boolean(&map, "overlayStartWithGame"),
        overlay_place: string(&map, "overlayPlace"),
        overlay_shortcut: string(&map, "overlayShortcut"),
        backup_enabled: boolean(&map, "backupEnabled"),
        backup_dir: string(&map, "backupDir"),
        backup_on_startup: boolean(&map, "backupOnStartup"),
        backup_game_interval_minutes: int(&map, "backupGameIntervalMinutes"),
        backup_daily_time: string(&map, "backupDailyTime"),
        backup_git: boolean(&map, "backupGit"),
        backup_git_message: string(&map, "backupGitMessage"),
        backup_git_ssh_key: string(&map, "backupGitSshKey"),
        backup_kept_copies: int(&map, "backupKeptCopies"),
    })
}

/// The string value of `key`, none if absent or of another type.
fn string(map: &Map<String, Value>, key: &str) -> Option<String> {
    map.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// The boolean value of `key`, none if absent or of another type.
fn boolean(map: &Map<String, Value>, key: &str) -> Option<bool> {
    map.get(key).and_then(Value::as_bool)
}

/// The number of `key` brought to an `i32` (low 32 bits of an integer, a decimal truncated
/// within the limits of an `i32`), none if absent or of another type.
fn int(map: &Map<String, Value>, key: &str) -> Option<i32> {
    let number = map.get(key)?.as_number()?;
    Some(match (number.as_i64(), number.as_u64()) {
        (Some(integer), _) => low_32_bits(integer.to_le_bytes()),
        (None, Some(integer)) => low_32_bits(integer.to_le_bytes()),
        _ => truncated_i32(number.as_f64().unwrap_or_default()),
    })
}

/// A decimal truncated toward zero, within the limits of an `i32` (0 for NaN).
#[expect(
    clippy::cast_possible_truncation,
    reason = "Rust has no safe float-to-integer conversion; the value is clamped to the range of an `i32` just before"
)]
fn truncated_i32(decimal: f64) -> i32 {
    decimal
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX))
        .trunc() as i32
}

/// The 32 least significant bits of a 64-bit integer (little-endian bytes), as an `i32`.
fn low_32_bits(bytes: [u8; 8]) -> i32 {
    let [b0, b1, b2, b3, ..] = bytes;
    i32::from_le_bytes([b0, b1, b2, b3])
}

/// The settings in JSON, one key per line in a fixed order, the characters beyond ASCII
/// escaped (the installers read the file line by line, and the Windows setup reads only ASCII
/// without loss).
fn json(settings: &Settings) -> String {
    let backup = &settings.backup;
    let saves_dir = settings.saves_dir.to_string_lossy();
    let fields = [
        ("savesDir", quoted(&saves_dir)),
        ("language", quoted(settings.language.key())),
        ("itemLanguage", quoted(settings.item_language.key())),
        (
            "scanIntervalMinutes",
            settings.scan_interval_minutes.to_string(),
        ),
        ("liveScanSeconds", settings.live_scan_seconds.to_string()),
        ("muleRegex", quoted(&settings.mule_regex)),
        ("showMiscItems", settings.show_misc_items.to_string()),
        ("datedCollections", settings.dated_collections.to_string()),
        ("logLevel", quoted(settings.log_level.key())),
        ("gameKind", quoted(settings.game_mode.game_kind.key())),
        ("hardcore", settings.game_mode.hardcore.to_string()),
        ("gameModeLocked", settings.game_mode_locked.to_string()),
        ("maxFloatingCards", settings.max_floating_cards.to_string()),
        ("overlayOpacity", settings.overlay_opacity.to_string()),
        (
            "overlayStartWithGame",
            settings.overlay_start_with_game.to_string(),
        ),
        ("overlayPlace", quoted(settings.overlay_place.key())),
        (
            "overlayShortcut",
            quoted(&settings.overlay_shortcut.to_string()),
        ),
        ("backupEnabled", backup.enabled.to_string()),
        ("backupDir", quoted(&backup.dir)),
        ("backupOnStartup", backup.on_startup.to_string()),
        (
            "backupGameIntervalMinutes",
            backup.game_interval_minutes.to_string(),
        ),
        (
            "backupDailyTime",
            quoted(&daily_time_text(backup.daily_time)),
        ),
        ("backupGit", backup.git.to_string()),
        ("backupGitMessage", quoted(&backup.git_message)),
        ("backupGitSshKey", quoted(&backup.git_ssh_key)),
        ("backupKeptCopies", backup.kept_copies.to_string()),
    ];
    let lines: Vec<String> = fields
        .iter()
        .map(|(key, value)| format!("  \"{key}\" : {value}"))
        .collect();
    let separator = format!(",{LINE_SEPARATOR}");
    format!(
        "{{{LINE_SEPARATOR}{}{LINE_SEPARATOR}}}",
        lines.join(&separator)
    )
}

/// A JSON string escaped to ASCII: short escapes for the quote,
/// the backslash and the usual controls, `\u00XX` for the other controls, and `\uXXXX`
/// (upper case) for each UTF-16 unit beyond ASCII; DEL stays as it is.
fn quoted(text: &str) -> String {
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            '\r' => quoted.push_str("\\r"),
            '\u{8}' => quoted.push_str("\\b"),
            '\u{c}' => quoted.push_str("\\f"),
            ' '..='\u{7f}' => quoted.push(c),
            _ => {
                for unit in c.encode_utf16(&mut [0; 2]) {
                    let _ = write!(quoted, "\\u{unit:04X}");
                }
            }
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use d2r_app::settings::log_level::LogLevel;
    use d2r_app::settings::overlay_place::OverlayPlace;
    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_app::settings::settings_store::{SettingsStore, StoredSettings};
    use d2r_app::settings::{
        AppSettings, Backup, BackupUpdate, ConfiguredSettings, Settings, SettingsUpdate, TimeOfDay,
    };
    use d2r_app::testing::log_capture::captured;
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use super::JsonSettingsStore;
    use tempfile::TempDir;
    use tracing::Level;

    /// The store of `settings.json` in `dir`.
    fn store(dir: &TempDir) -> JsonSettingsStore {
        JsonSettingsStore::new(dir.path().join("settings.json"))
    }

    /// The store of a `settings.json` holding `content`.
    fn holding(dir: &TempDir, content: &str) -> JsonSettingsStore {
        fs::write(dir.path().join("settings.json"), content).expect("written");
        store(dir)
    }

    fn settings() -> Settings {
        Settings {
            saves_dir: PathBuf::from("C:\\Users\\Me\\Saved Games\\Diablo II Resurrected"),
            language: Fr,
            item_language: En,
            scan_interval_minutes: 15,
            live_scan_seconds: 2,
            mule_regex: "^(Mulé|Toto)".to_owned(),
            show_misc_items: true,
            dated_collections: false,
            log_level: LogLevel::Debug,
            game_mode: GameMode::new(GameKind::Expansion, true),
            game_mode_locked: true,
            max_floating_cards: 6,
            overlay_opacity: 80,
            overlay_start_with_game: false,
            overlay_place: OverlayPlace::Right,
            overlay_shortcut: OverlayShortcut::parse("Ctrl+Alt+F5").expect("a shortcut"),
            backup: Backup {
                enabled: true,
                dir: "D:\\Copies".to_owned(),
                on_startup: false,
                game_interval_minutes: 30,
                daily_time: Some(TimeOfDay { hour: 7, minute: 5 }),
                git: true,
                git_message: "Sauvegarde D2R du {date} à {time} ({trigger})".to_owned(),
                git_ssh_key: String::new(),
                kept_copies: 4,
            },
        }
    }

    /// The lines of a settings file, separated by `\r\n`, without line break at the end.
    fn crlf_lines(lines: &[&str]) -> String {
        lines.join("\r\n")
    }

    #[tag(unit)]
    #[test]
    fn the_settings_are_written_one_key_per_line_in_a_fixed_order_with_escaped_non_ascii() {
        let dir = TempDir::new().expect("temporary folder");
        assert!(store(&dir).save(&settings()).is_ok());
        let written = fs::read_to_string(dir.path().join("settings.json")).expect("read");
        assert_eq!(
            written,
            crlf_lines(&[
                "{",
                "  \"savesDir\" : \"C:\\\\Users\\\\Me\\\\Saved Games\\\\Diablo II Resurrected\",",
                "  \"language\" : \"fr\",",
                "  \"itemLanguage\" : \"en\",",
                "  \"scanIntervalMinutes\" : 15,",
                "  \"liveScanSeconds\" : 2,",
                "  \"muleRegex\" : \"^(Mul\\u00E9|Toto)\",",
                "  \"showMiscItems\" : true,",
                "  \"datedCollections\" : false,",
                "  \"logLevel\" : \"debug\",",
                "  \"gameKind\" : \"expansion\",",
                "  \"hardcore\" : true,",
                "  \"gameModeLocked\" : true,",
                "  \"maxFloatingCards\" : 6,",
                "  \"overlayOpacity\" : 80,",
                "  \"overlayStartWithGame\" : false,",
                "  \"overlayPlace\" : \"right\",",
                "  \"overlayShortcut\" : \"Ctrl+Alt+F5\",",
                "  \"backupEnabled\" : true,",
                "  \"backupDir\" : \"D:\\\\Copies\",",
                "  \"backupOnStartup\" : false,",
                "  \"backupGameIntervalMinutes\" : 30,",
                "  \"backupDailyTime\" : \"07:05\",",
                "  \"backupGit\" : true,",
                "  \"backupGitMessage\" : \"Sauvegarde D2R du {date} \\u00E0 {time} ({trigger})\",",
                "  \"backupGitSshKey\" : \"\",",
                "  \"backupKeptCopies\" : 4",
                "}",
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn reign_of_the_warlock_is_written_under_its_key() {
        let dir = TempDir::new().expect("temporary folder");
        let mut settings = settings();
        settings.game_mode = GameMode::new(GameKind::Warlock, false);
        assert!(store(&dir).save(&settings).is_ok());
        let written = fs::read_to_string(dir.path().join("settings.json")).expect("read");
        assert!(
            written
                .lines()
                .any(|line| line == "  \"gameKind\" : \"rotw\","),
            "{written}"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_strings_are_escaped_to_ascii_and_a_missing_daily_time_is_empty() {
        let dir = TempDir::new().expect("temporary folder");
        let mut settings = settings();
        settings.mule_regex = "\"\\/\n\t\r\u{8}\u{c}\u{1}\u{1f}\u{7f}😀<>&'~ ".to_owned();
        settings.scan_interval_minutes = -7;
        settings.backup.daily_time = None;
        assert!(store(&dir).save(&settings).is_ok());
        let written = fs::read_to_string(dir.path().join("settings.json")).expect("read");
        let expected = "  \"muleRegex\" : \"\\\"\\\\/\\n\\t\\r\\b\\f\\u0001\\u001F\u{7f}\\uD83D\\uDE00<>&'~ \",";
        assert!(written.lines().any(|line| line == expected), "{written}");
        assert!(
            written
                .lines()
                .any(|line| line == "  \"scanIntervalMinutes\" : -7,"),
            "{written}"
        );
        assert!(
            written
                .lines()
                .any(|line| line == "  \"backupDailyTime\" : \"\","),
            "{written}"
        );
    }

    #[tag(unit)]
    #[test]
    fn written_settings_are_read_back() {
        let dir = TempDir::new().expect("temporary folder");
        let store = store(&dir);
        assert!(store.save(&settings()).is_ok());
        assert_eq!(
            store.load(),
            Ok(Some(StoredSettings {
                saves_dir: Some("C:\\Users\\Me\\Saved Games\\Diablo II Resurrected".to_owned()),
                language: Some("fr".to_owned()),
                item_language: Some("en".to_owned()),
                scan_interval_minutes: Some(15),
                live_scan_seconds: Some(2),
                mule_regex: Some("^(Mulé|Toto)".to_owned()),
                show_misc_items: Some(true),
                dated_collections: Some(false),
                log_level: Some("debug".to_owned()),
                game_kind: Some("expansion".to_owned()),
                hardcore: Some(true),
                game_mode_locked: Some(true),
                max_floating_cards: Some(6),
                overlay_opacity: Some(80),
                overlay_start_with_game: Some(false),
                overlay_place: Some("right".to_owned()),
                overlay_shortcut: Some("Ctrl+Alt+F5".to_owned()),
                backup_enabled: Some(true),
                backup_dir: Some("D:\\Copies".to_owned()),
                backup_on_startup: Some(false),
                backup_game_interval_minutes: Some(30),
                backup_daily_time: Some("07:05".to_owned()),
                backup_git: Some(true),
                backup_git_message: Some(
                    "Sauvegarde D2R du {date} à {time} ({trigger})".to_owned()
                ),
                backup_git_ssh_key: Some(String::new()),
                backup_kept_copies: Some(4),
            }))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_write_creates_the_folder_and_replaces_the_file_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("data").join("settings.json");
        let store = JsonSettingsStore::new(file.clone());
        assert!(store.save(&settings()).is_ok());
        let mut changed = settings();
        changed.scan_interval_minutes = 20;
        assert!(store.save(&changed).is_ok());
        assert_eq!(
            store
                .load()
                .map(|s| s.and_then(|s| s.scan_interval_minutes)),
            Ok(Some(20))
        );
        assert_eq!(entries(&dir.path().join("data")), ["settings.json"]);
    }

    /// Names of the entries of `dir`, sorted.
    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .expect("listed")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[tag(unit)]
    #[test]
    fn a_folder_that_cannot_be_created_fails_the_write_and_changes_nothing() {
        let dir = TempDir::new().expect("temporary folder");
        let blocking = dir.path().join("file");
        fs::write(&blocking, "not a folder").expect("written");
        let store = JsonSettingsStore::new(blocking.join("settings.json"));
        assert!(store.save(&settings()).is_err());
        assert_eq!(fs::read_to_string(&blocking).expect("read"), "not a folder");
        assert_eq!(entries(dir.path()), ["file"]);
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_replaced_fails_the_write_without_leaving_a_temporary_one() {
        let dir = TempDir::new().expect("temporary folder");
        fs::create_dir(dir.path().join("settings.json")).expect("folder");
        assert!(store(&dir).save(&settings()).is_err());
        assert_eq!(entries(dir.path()), ["settings.json"]);
        assert!(dir.path().join("settings.json").is_dir());
    }

    #[tag(unit)]
    #[test]
    fn without_file_or_with_a_folder_in_its_place_there_are_no_settings() {
        let dir = TempDir::new().expect("temporary folder");
        assert_eq!(store(&dir).load(), Ok(None));
        fs::create_dir(dir.path().join("settings.json")).expect("folder");
        assert_eq!(store(&dir).load(), Ok(None));
    }

    #[tag(unit)]
    #[test]
    fn a_file_that_is_not_a_json_object_is_unreadable() {
        let dir = TempDir::new().expect("temporary folder");
        for content in ["{ not json", "", "null", "[1]", "\"text\""] {
            let error = holding(&dir, content).load().unwrap_err();
            assert!(
                error.starts_with(&dir.path().join("settings.json").display().to_string()),
                "{content}: {error}"
            );
        }
        fs::write(dir.path().join("settings.json"), [b'{', 0xFF, b'}']).expect("written");
        assert!(store(&dir).load().is_err());
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_file_is_reported_by_its_path_then_the_reason() {
        let dir = TempDir::new().expect("temporary folder");
        let path = dir.path().join("settings.json").display().to_string();
        assert_eq!(
            holding(&dir, "[1]").load(),
            Err(format!("{path}: not a JSON object"))
        );
        assert_eq!(
            holding(&dir, "{").load(),
            Err(format!(
                "{path}: EOF while parsing an object at line 1 column 1"
            ))
        );
        fs::write(dir.path().join("settings.json"), [b'{', 0xFF, b'}']).expect("written");
        assert_eq!(
            store(&dir).load(),
            Err(format!("{path}: stream did not contain valid UTF-8"))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_leading_byte_order_mark_is_skipped() {
        let dir = TempDir::new().expect("temporary folder");
        let store = holding(&dir, "\u{feff}{ \"language\" : \"en\" }");
        assert_eq!(
            store.load(),
            Ok(Some(StoredSettings {
                language: Some("en".to_owned()),
                ..StoredSettings::default()
            }))
        );
    }

    #[tag(unit)]
    #[test]
    fn values_of_the_wrong_type_and_unknown_keys_are_ignored() {
        let dir = TempDir::new().expect("temporary folder");
        let store = holding(
            &dir,
            r#"{
              "savesDir" : 5,
              "language" : 3,
              "itemLanguage" : null,
              "scanIntervalMinutes" : "15",
              "liveScanSeconds" : true,
              "backupEnabled" : "true",
              "backupDir" : 1,
              "backupOnStartup" : 0,
              "backupGameIntervalMinutes" : "45",
              "backupDailyTime" : 7,
              "backupGit" : "true",
              "backupGitMessage" : 8,
              "backupGitSshKey" : [],
              "backupKeptCopies" : "4",
              "muleRegex" : {},
              "showMiscItems" : "true",
              "datedCollections" : 0,
              "logLevel" : 2,
              "gameKind" : 1,
              "hardcore" : "true",
              "gameModeLocked" : 1,
              "maxFloatingCards" : "6",
              "overlayOpacity" : "80",
              "overlayStartWithGame" : 0,
              "overlayPlace" : 1,
              "overlayShortcut" : ["Ctrl", "Space"],
              "unknown" : true
            }"#,
        );
        assert_eq!(store.load(), Ok(Some(StoredSettings::default())));
    }

    #[tag(unit)]
    #[test]
    fn numbers_are_truncated_to_32_bits_and_the_last_key_wins() {
        let dir = TempDir::new().expect("temporary folder");
        let read = |value: &str| {
            holding(
                &dir,
                &format!("{{ \"scanIntervalMinutes\" : 1, \"scanIntervalMinutes\" : {value} }}"),
            )
            .load()
            .map(|s| s.and_then(|s| s.scan_interval_minutes))
        };
        assert_eq!(read("15"), Ok(Some(15)));
        // a long keeps its low 32 bits
        assert_eq!(read("4294967306"), Ok(Some(10)));
        assert_eq!(read("-4294967306"), Ok(Some(-10)));
        // beyond a long, a BigInteger, also its low 32 bits
        assert_eq!(read("18446744073709551615"), Ok(Some(-1)));
        // a double is truncated toward zero, within the limits of an int
        assert_eq!(read("1.9"), Ok(Some(1)));
        assert_eq!(read("-1.9"), Ok(Some(-1)));
        assert_eq!(read("1e300"), Ok(Some(i32::MAX)));
        assert_eq!(read("-1e300"), Ok(Some(i32::MIN)));
    }

    #[tag(unit)]
    #[test]
    fn the_folder_of_the_file_stays_on_its_line_while_another_one_is_imposed() {
        let dir = TempDir::new().expect("temporary folder");
        let file = dir.path().join("settings.json");
        let imposed = ConfiguredSettings {
            saves_dir: "D:\\imposed".to_owned(),
            ..ConfiguredSettings::default()
        };
        // no file yet: the imposed folder is written; then the folder of the file is kept
        for (before, line) in [
            (None, r#"  "savesDir" : "D:\\imposed","#),
            (
                Some(r#"{"savesDir":"C:\\\u00c9lodie\\saves"}"#),
                r#"  "savesDir" : "C:\\\u00C9lodie\\saves","#,
            ),
        ] {
            if let Some(before) = before {
                fs::write(&file, before).expect("written");
            }
            let settings = AppSettings::new(&imposed, store(&dir), PathBuf::new);
            let update = SettingsUpdate {
                saves_dir: Some("E:\\other".to_owned()),
                ..SettingsUpdate::default()
            };
            assert_eq!(settings.update(&update), Ok(()));
            let written = fs::read_to_string(&file).expect("read");
            assert_eq!(written.lines().nth(1), Some(line));
        }
    }

    /// The settings of the application on the file in `dir`, which does not exist yet.
    fn app_settings(dir: &TempDir) -> AppSettings<JsonSettingsStore> {
        AppSettings::new(&ConfiguredSettings::default(), store(dir), || {
            PathBuf::from("saves")
        })
    }

    /// The number of floating cards written in the file in `dir`.
    fn floating_cards_of_the_file(dir: &TempDir) -> Option<i32> {
        let stored = store(dir).load().expect("readable").expect("a file");
        stored.max_floating_cards
    }

    #[tag(unit)]
    #[test]
    fn a_number_of_floating_cards_edited_between_two_saves_is_kept_by_the_next_one() {
        let dir = TempDir::new().expect("temporary folder");
        let settings = app_settings(&dir);
        let save = || assert_eq!(settings.update(&SettingsUpdate::default()), Ok(()));
        let save_backup = || assert_eq!(settings.update_backup(&BackupUpdate::default()), Ok(()));
        save();
        assert_eq!(floating_cards_of_the_file(&dir), Some(10));
        let saves: [(&str, u32, &dyn Fn()); 6] = [
            ("4", 4, &save),
            ("6", 6, &save_backup),
            // a value of the wrong type: the one in memory
            ("\"7\"", 6, &save),
            ("0", 1, &save),
            ("5", 5, &save),
            ("-2", 1, &save_backup),
        ];
        for (typed, kept, save) in saves {
            holding(&dir, &format!("{{ \"maxFloatingCards\" : {typed} }}"));
            save();
            assert_eq!(settings.current().max_floating_cards, kept, "{typed}");
            assert_eq!(
                floating_cards_of_the_file(&dir),
                i32::try_from(kept).ok(),
                "{typed}"
            );
        }
        // the key removed from the file: written again with the value in memory
        holding(&dir, "{ \"maxFloatingCards\" : 8 }");
        save();
        holding(&dir, "{}");
        save();
        assert_eq!(floating_cards_of_the_file(&dir), Some(8));
    }

    #[tag(unit)]
    #[test]
    fn a_file_made_unreadable_between_two_saves_is_written_with_the_values_in_memory() {
        let dir = TempDir::new().expect("temporary folder");
        holding(&dir, "{ \"maxFloatingCards\" : 4 }");
        let settings = app_settings(&dir);
        holding(&dir, "[1]");
        let (result, logged) = captured(|| settings.update(&SettingsUpdate::default()));
        assert_eq!(result, Ok(()));
        assert_eq!(floating_cards_of_the_file(&dir), Some(4));
        let path = dir.path().join("settings.json").display().to_string();
        assert_eq!(
            logged,
            [(
                Level::WARN,
                format!(
                    "Settings unreadable before their save, maxFloatingCards kept from memory: \
                     {path}: not a JSON object"
                )
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_data_folder_is_that_of_the_file_or_the_current_one_for_a_root() {
        let dir = TempDir::new().expect("temporary folder");
        assert_eq!(store(&dir).data_dir(), dir.path());
        assert_eq!(
            JsonSettingsStore::new(PathBuf::from("/")).data_dir(),
            PathBuf::from(".")
        );
        let relative = JsonSettingsStore::new(PathBuf::from("settings.json")).data_dir();
        assert_eq!(relative, std::env::current_dir().expect("current folder"));
    }
}
