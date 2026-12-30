//! Messages of the refused settings: `BAD_REQUEST`, or `SETTINGS_CHANGED` for a change
//! prepared on settings that changed since.

use std::fmt::Display;

use d2r_core::translations::text_with;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;

use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport, bad_request, error, owned};
use crate::settings::SettingsError;
use crate::settings::log_level::LogLevel;
use crate::settings::overlay_place::OverlayPlace;

impl ToErrorReport for SettingsError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let with_max = |key, max: &dyn Display| text_with(language, key, &[("max", max)]);
        let message = match self {
            SettingsError::LiveScanOutOfRange { max } => {
                with_max("error.settings.liveScanOutOfRange", max)
            }
            SettingsError::InvalidMuleRegex { description } => text_with(
                language,
                "error.settings.invalidMuleRegex",
                &[("description", description)],
            ),
            SettingsError::ScanIntervalOutOfRange { max } => {
                with_max("error.settings.scanIntervalOutOfRange", max)
            }
            SettingsError::OverlayOpacityOutOfRange { min, max } => text_with(
                language,
                "error.settings.overlayOpacityOutOfRange",
                &[("min", min), ("max", max)],
            ),
            SettingsError::BackupIntervalOutOfRange { max } => {
                with_max("error.settings.backupIntervalOutOfRange", max)
            }
            SettingsError::NegativeKeptCopies => {
                owned(language, "error.settings.negativeKeptCopies")
            }
            SettingsError::InvalidDailyTime { time } => text_with(
                language,
                "error.settings.invalidDailyTime",
                &[("time", time)],
            ),
            SettingsError::InvalidGitMessage { max } => {
                with_max("error.settings.invalidGitMessage", max)
            }
            SettingsError::MissingBackupDir => owned(language, "error.settings.missingBackupDir"),
            SettingsError::RelativeBackupDir => owned(language, "error.settings.relativeBackupDir"),
            SettingsError::BackupDirInsideSaves => {
                owned(language, "error.settings.backupDirInsideSaves")
            }
            SettingsError::UnknownLanguage { value } => text_with(
                language,
                "error.settings.unknownLanguage",
                &[("value", value), ("codes", &Language::accepted_keys())],
            ),
            SettingsError::UnknownLogLevel { value } => text_with(
                language,
                "error.settings.unknownLogLevel",
                &[("value", value), ("values", &LogLevel::accepted_keys())],
            ),
            SettingsError::UnknownGameKind { value } => text_with(
                language,
                "error.settings.unknownGameKind",
                &[("value", value), ("values", &GameKind::accepted_keys())],
            ),
            SettingsError::UnknownOverlayPlace { value } => text_with(
                language,
                "error.settings.unknownOverlayPlace",
                &[("value", value), ("values", &OverlayPlace::accepted_keys())],
            ),
            SettingsError::InvalidOverlayShortcut { value } => text_with(
                language,
                "error.settings.invalidOverlayShortcut",
                &[("value", value)],
            ),
            SettingsError::GameModeLocked => owned(language, "error.settings.gameModeLocked"),
            SettingsError::SettingsChanged { .. } => {
                return error(
                    ErrorCode::SettingsChanged,
                    owned(language, "error.settings.changed"),
                );
            }
        };
        bad_request(message)
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;
    use serde_json::Value;

    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::settings::{MAX_GIT_MESSAGE, MAX_LIVE_SECONDS, MAX_SCAN_INTERVAL, SettingsError};

    /// The golden error file `name` of both languages, as `(language, file text)`.
    macro_rules! golden {
        ($name:literal) => {
            [
                (
                    En,
                    include_str!(concat!(
                        "../../../../testdata/golden/api/en/",
                        $name,
                        ".json"
                    )),
                ),
                (
                    Fr,
                    include_str!(concat!(
                        "../../../../testdata/golden/api/fr/",
                        $name,
                        ".json"
                    )),
                ),
            ]
        };
    }

    /// Checks that `error` reports, in each language, the code and the message of the body
    /// of the golden file (its HTTP status is checked by `d2r-http`).
    fn assert_golden(error: &impl ToErrorReport, files: [(Language, &str); 2]) {
        for (language, text) in files {
            let golden: Value = serde_json::from_str(text).expect("golden file");
            let body = &golden["response"]["body"];
            let report = error.to_error_report(language);
            assert_eq!(
                (
                    serde_json::to_value(report.code).expect("serializable"),
                    Value::from(report.message),
                ),
                (body["code"].clone(), body["message"].clone()),
                "{language:?}"
            );
        }
    }

    /// The error in English and in French.
    fn both(error: &impl ToErrorReport) -> [ErrorReport; 2] {
        [En, Fr].map(|language| error.to_error_report(language))
    }

    /// `code` with the English then the French message.
    fn expected(code: ErrorCode, english: &str, french: &str) -> [ErrorReport; 2] {
        [english, french].map(|message| ErrorReport {
            code,
            message: message.to_owned(),
        })
    }

    #[tag(golden)]
    #[test]
    fn the_refused_settings_are_bad_requests() {
        let cases = [
            (
                SettingsError::LiveScanOutOfRange {
                    max: MAX_LIVE_SECONDS,
                },
                golden!("error-settings-live-out-of-range"),
            ),
            (
                SettingsError::ScanIntervalOutOfRange {
                    max: MAX_SCAN_INTERVAL,
                },
                golden!("error-settings-interval-out-of-range"),
            ),
            (
                SettingsError::BackupIntervalOutOfRange {
                    max: MAX_SCAN_INTERVAL,
                },
                golden!("error-backup-interval-out-of-range"),
            ),
            (
                SettingsError::NegativeKeptCopies,
                golden!("error-backup-kept-copies-negative"),
            ),
            (
                SettingsError::InvalidDailyTime {
                    time: "25:00".to_owned(),
                },
                golden!("error-backup-daily-time"),
            ),
            (
                SettingsError::InvalidGitMessage {
                    max: MAX_GIT_MESSAGE,
                },
                golden!("error-backup-git-message-multiline"),
            ),
            (
                SettingsError::MissingBackupDir,
                golden!("error-backup-enabled-without-dir"),
            ),
            (
                SettingsError::RelativeBackupDir,
                golden!("error-backup-relative-dir"),
            ),
            (
                SettingsError::BackupDirInsideSaves,
                golden!("error-backup-dir-inside-saves"),
            ),
        ];
        for (error, files) in cases {
            assert_golden(&error, files);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_mule_pattern_keeps_the_description_of_the_regex_crate() {
        let error = SettingsError::InvalidMuleRegex {
            description: "regex parse error".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::BadRequest,
                "Invalid mule pattern: regex parse error",
                "Motif des mules invalide : regex parse error",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_opacity_of_the_overlay_out_of_its_range_is_a_bad_request_naming_the_limits() {
        let error = SettingsError::OverlayOpacityOutOfRange { min: 10, max: 100 };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::BadRequest,
                "Overlay opacity must be between 10 and 100%",
                "L'opacité de l'overlay doit être comprise entre 10 et 100 %",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_language_is_a_bad_request_naming_it_and_the_accepted_codes() {
        let error = SettingsError::UnknownLanguage {
            value: "de".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::BadRequest,
                "Unknown language: de (accepted codes: en, fr)",
                "Langue inconnue : de (codes acceptés : en, fr)",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_log_level_is_a_bad_request_naming_it_and_the_accepted_values() {
        let error = SettingsError::UnknownLogLevel {
            value: "trace".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::BadRequest,
                "Unknown log level: trace (accepted values: error, warn, info, debug)",
                "Niveau de journal inconnu : trace (valeurs acceptées : error, warn, info, debug)",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_place_of_the_overlay_is_a_bad_request_naming_it_and_the_accepted_values() {
        let error = SettingsError::UnknownOverlayPlace {
            value: "top".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::BadRequest,
                "Unknown overlay place: top (accepted values: left, centre, right)",
                "Place de l'overlay inconnue : top (valeurs acceptées : left, centre, right)",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_shortcut_of_the_overlay_is_a_bad_request_naming_it_and_what_is_expected() {
        let error = SettingsError::InvalidOverlayShortcut {
            value: "Space".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::BadRequest,
                "Invalid overlay shortcut: Space. Write Ctrl, Alt or both, then Shift if \
                 needed, in this order, then one key: a letter, a digit, F1 to F12, Space or Tab. \
                 Windows keeps Alt+Tab and Alt+F4. Examples: Ctrl+Space, Ctrl+Alt+F5",
                "Raccourci de l'overlay invalide : Space. Écrivez Ctrl, Alt ou les deux, puis \
                 Shift si besoin, dans cet ordre, puis une seule touche : une lettre, un chiffre, \
                 F1 à F12, Space ou Tab. Windows garde Alt+Tab et Alt+F4. Exemples : Ctrl+Space, Ctrl+Alt+F5",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_change_of_a_locked_game_mode_is_a_bad_request() {
        assert_eq!(
            both(&SettingsError::GameModeLocked),
            expected(
                ErrorCode::BadRequest,
                "The game mode is locked: unlock it in the settings before changing it",
                "Le mode de jeu est verrouillé : déverrouillez-le dans les réglages avant de le \
                 changer",
            )
        );
    }

    #[tag(golden)]
    #[test]
    fn a_change_made_on_settings_changed_since_is_a_conflict_of_its_own() {
        let error = SettingsError::SettingsChanged {
            sent: 0,
            current: 1,
        };
        assert_golden(&error, golden!("error-settings-changed"));
        assert_golden(&error, golden!("error-backup-settings-changed"));
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_game_kind_is_a_bad_request_naming_it_and_the_accepted_values() {
        let error = SettingsError::UnknownGameKind {
            value: "lod".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::BadRequest,
                "Unknown game kind: lod (accepted values: expansion, rotw)",
                "Type de partie inconnu : lod (valeurs acceptées : expansion, rotw)",
            )
        );
    }
}
