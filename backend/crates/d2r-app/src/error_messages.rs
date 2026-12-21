//! Messages of the typed errors, in the interface language: each refusal of a use case is
//! reported as a code (`NOT_FOUND`, `FILE_EXISTS`…) and a message; the inbound adapters choose
//! how to answer it (the HTTP status is chosen by `d2r-http`).

use std::fmt::Display;
use std::path::Path;

use d2r_core::game_mode::GameKind;
use d2r_core::language::Language;
use d2r_core::save_files::FolderNameError;
use d2r_core::translations::{text, text_with};
use d2r_save::error::{ReadError, Section};
use serde::Serialize;

use crate::archive::ArchiveError;
use crate::backup::BackupError;
use crate::export::table::ExportWriteError;
use crate::save_store::SaveStoreError;
use crate::scan::SaveError;
use crate::scan::read_queries::NotFound;
use crate::settings::SettingsError;
use crate::settings::log_level::LogLevel;

/// Declares the enum of the codes with `ALL`, the list of its variants, so that the list
/// cannot forget a code (for the tests that compare the codes with the API contract).
macro_rules! listed_codes {
    (
        $(#[$attribute:meta])*
        pub enum $name:ident { $($(#[$variant_attribute:meta])* $variant:ident,)* }
    ) => {
        $(#[$attribute])*
        pub enum $name { $($(#[$variant_attribute])* $variant,)* }

        impl $name {
            /// Every code, in the order of their declaration.
            #[cfg(feature = "testing")]
            pub const ALL: &[$name] = &[$($name::$variant),*];
        }
    };
}

listed_codes! {
/// Code of a refusal, written in screaming snake case (`NOT_FOUND`, `FILE_EXISTS`…).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    /// The request is invalid.
    BadRequest,
    /// What the request names does not exist.
    NotFound,
    /// The disk refused an operation.
    IoError,
    /// The game is running.
    GameRunning,
    /// A copy of the saves is running.
    BackupRunning,
    /// A backup is being deleted.
    BackupDeletionRunning,
    /// The character is already in the target folder.
    SameFolder,
    /// A file of the target folder, or an active character, has the same name.
    FileExists,
    /// The folder already exists.
    FolderExists,
    /// The folder still holds something.
    FolderNotEmpty,
    /// The folder still holds saves of other game modes, though none of the mode shown.
    FolderHoldsOtherModes,
    /// A save of the move cannot be read entirely.
    SaveUnreadable,
    /// The item lies where it cannot be moved from.
    SourceNotAllowed,
    /// The origin and the destination saves are of different game modes.
    DifferentGameMode,
    /// A save of the move is a dead hardcore character.
    DeadHardcoreCharacter,
    /// The source and the destination saves are of different versions.
    VersionMismatch,
    /// The size of the item to move is unknown.
    UnknownSize,
    /// The Horadric Cube would leave its character.
    CubeLeavesCharacter,
    /// The Horadric Cube would go into itself.
    CubeIntoItself,
    /// A hidden item would go to a shared stash.
    HiddenItemToSharedStash,
    /// A compact item (without game identifier) would leave its save.
    CompactItemStaysInFile,
    /// The destination is the cube of a character without a cube.
    NoCube,
    /// The inventory of the destination already holds a unique charm of the same `carry1`
    /// group.
    UniqueCharmAlreadyInInventory,
    /// The destination has no room for the item.
    NoRoom,
    /// The chosen cell does not take the item.
    CellRefused,
    /// The slot does not take the item.
    EquipRefused,
    /// The item changed since it was seen.
    ItemChanged,
    /// The item is already in the move buffer.
    AlreadyInBuffer,
    /// The item is hidden by the settings, and does not go into the move buffer.
    HiddenItemNotBufferable,
    /// The item is compact (without game identifier), and does not go into the move buffer.
    CompactItemNotBufferable,
    /// The move failed before any save was written.
    MoveFailed,
    /// A favourite list already has this name, regardless of case.
    FavouriteListExists,
    /// The item is compact (without game identifier), and cannot be a favourite.
    CompactItemNotFavourite,
    /// The item is hidden by the settings, and cannot be a favourite.
    HiddenItemNotFavourite,
    /// The settings changed since the change was prepared.
    SettingsChanged,
    /// A file of the data folder could not be read: the data could not be exported.
    DataExportFailed,
    /// The file to import is not an export of the data.
    DataImportNotAnExport,
    /// A file of the export to import is refused by the reader of its kind.
    DataImportUnreadableFile,
    /// A file of the import could not be written.
    DataImportWriteFailed,
    /// An import of the data is running.
    DataImportRunning,
    /// A copy of the collection of a game mode is being restored.
    CollectionRestoreRunning,
    /// The backups hold no copy of the collection of the game mode on that day.
    CollectionCopyNotFound,
    /// The copy of the collection cannot be read: it is never restored.
    CollectionCopyUnreadable,
    /// The backup or the zip holds another dated collection than the one in progress, and the
    /// user did not choose which one is kept.
    DatedCollectionChoiceRequired,
    /// The setting of the dated collections is off.
    DatedCollectionsTurnedOff,
    /// A dated collection of the game mode is in progress, readable or not.
    DatedCollectionInProgress,
    /// The dated collection of the game mode is complete, but not a trophy yet.
    DatedCollectionNotTrophyYet,
    /// A save of the game mode cannot be read: no dated collection starts.
    DatedCollectionUnreadableSave,
    /// The game mode has no save: no dated collection starts.
    DatedCollectionNoSaves,
    /// The game mode has no dated collection.
    DatedCollectionNotFound,
    /// The game mode has no trophy started at the date asked.
    TrophyNotFound,
    /// The trophies of the game mode cannot be read.
    TrophiesUnreadable,
}
}

/// A refusal reported to the user: its code and its message in the interface language.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ErrorReport {
    /// Code of the refusal.
    pub code: ErrorCode,
    /// Message in the interface language.
    pub message: String,
}

/// An error that can be reported to the user.
pub trait ToErrorReport {
    /// The error, its message in `language`.
    fn to_error_report(&self, language: Language) -> ErrorReport;
}

impl ToErrorReport for NotFound {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let message = match self {
            NotFound::Character { name } => {
                text_with(language, "error.notFound.character", &[("name", name)])
            }
            NotFound::Unique { id } => text_with(language, "error.notFound.unique", &[("id", id)]),
            NotFound::Set { key } => text_with(language, "error.notFound.set", &[("key", key)]),
            NotFound::Runeword { name, category } => text_with(
                language,
                "error.notFound.runeword",
                &[("name", name), ("category", category)],
            ),
        };
        not_found(message)
    }
}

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

impl ToErrorReport for BackupError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        match self {
            BackupError::NoBackupFolder => {
                bad_request(owned(language, "error.backup.noBackupFolder"))
            }
        }
    }
}

/// A move of characters asked without any character (refused before any command).
#[derive(Debug, PartialEq)]
pub struct NoCharacterSelected;

impl ToErrorReport for NoCharacterSelected {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        bad_request(owned(language, "error.archive.noCharacterSelected"))
    }
}

impl ToErrorReport for ArchiveError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let with_name = |key, name: &String| text_with(language, key, &[("name", name)]);
        match self {
            ArchiveError::GameRunning => error(
                ErrorCode::GameRunning,
                owned(language, "error.archive.gameRunning"),
            ),
            ArchiveError::SavesDirNotFound { dir } => not_found(text_with(
                language,
                "error.savesDirNotFound",
                &[("dir", &dir.display())],
            )),
            ArchiveError::FolderName(name) => bad_request(folder_name_message(name, language)),
            ArchiveError::FolderNotFound { name } => {
                not_found(with_name("error.archive.folderNotFound", name))
            }
            ArchiveError::CannotCreateFolder(failure) => io_error(text_with(
                language,
                "error.archive.cannotCreateFolder",
                &[("path", &store_path(failure).display())],
            )),
            ArchiveError::SameFolder { name } => error(
                ErrorCode::SameFolder,
                with_name("error.archive.sameFolder", name),
            ),
            ArchiveError::CharacterNotFound { name } => {
                not_found(with_name("error.notFound.character", name))
            }
            ArchiveError::AlreadyInFolder { name, folder } => error(
                ErrorCode::FileExists,
                if folder.is_empty() {
                    with_name("error.archive.alreadyActive", name)
                } else {
                    text_with(
                        language,
                        "error.archive.alreadyInFolder",
                        &[("name", name), ("folder", folder)],
                    )
                },
            ),
            ArchiveError::FileExists { file, name, folder } => error(
                ErrorCode::FileExists,
                if folder.is_empty() {
                    text_with(
                        language,
                        "error.archive.fileExistsActive",
                        &[("file", file), ("name", name)],
                    )
                } else {
                    text_with(
                        language,
                        "error.archive.fileExists",
                        &[("folder", folder), ("file", file), ("name", name)],
                    )
                },
            ),
            ArchiveError::MoveInterrupted(failure) => io_error(text_with(
                language,
                "error.archive.moveInterrupted",
                &[("reason", &store_message(failure))],
            )),
            ArchiveError::FolderExists { name } => error(
                ErrorCode::FolderExists,
                with_name("error.archive.folderExists", name),
            ),
            ArchiveError::FolderNotEmpty { name } => error(
                ErrorCode::FolderNotEmpty,
                with_name("error.archive.folderNotEmpty", name),
            ),
            ArchiveError::FolderHoldsOtherModes { name } => error(
                ErrorCode::FolderHoldsOtherModes,
                with_name("error.archive.folderHoldsOtherModes", name),
            ),
            ArchiveError::Store(failure) => io_error(store_message(failure)),
        }
    }
}

impl ToErrorReport for ExportWriteError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        io_error(text_with(
            language,
            "error.export.writeFailed",
            &[("reason", &self.reason)],
        ))
    }
}

/// Message of a save that could not be read, as written in `CharacterInfo.error` and
/// `StashInfo.error`.
pub fn read_error_message(error: &ReadError, language: Language) -> String {
    let with = |key, values: &[(&str, &dyn Display)]| text_with(language, key, values);
    match error {
        ReadError::InvalidBitCount { count } => {
            with("error.read.invalidBitCount", &[("count", count)])
        }
        ReadError::EndOfFile { bit } => with("error.read.endOfFile", &[("bit", bit)]),
        ReadError::InvalidHuffmanCode => owned(language, "error.read.invalidHuffmanCode"),
        ReadError::UnknownStat { id } => with("error.read.unknownStat", &[("id", id)]),
        ReadError::UnknownItem { code } => with("error.read.unknownItem", &[("code", code)]),
        ReadError::UnreadableItem { code, bit, cause } => with(
            "error.read.unreadableItem",
            &[
                ("code", code),
                ("bit", bit),
                ("cause", &read_error_message(cause, language)),
            ],
        ),
        ReadError::ItemListExpected { found } => with(
            "error.read.itemListExpected",
            &[("found", &format_args!("{found:x}"))],
        ),
        ReadError::ChronicleExpected { found } => with(
            "error.read.chronicleExpected",
            &[("found", &format_args!("{found:x}"))],
        ),
        ReadError::InvalidSignature { .. } => owned(language, "error.read.invalidSignature"),
        ReadError::UnsupportedVersion { version } => {
            with("error.read.unsupportedVersion", &[("version", version)])
        }
        ReadError::MissingSection { section } => owned(language, missing_section_key(*section)),
    }
}

/// Message of a save (character or shared stash) that could not be read, as written in
/// `CharacterInfo.error` and `StashInfo.error`.
pub fn save_error_message(error: &SaveError, language: Language) -> String {
    match error {
        SaveError::Store(failure) => store_message(failure),
        SaveError::Format(error) => read_error_message(error, language),
    }
}

/// Key of the message of a section of a character file that was not found.
fn missing_section_key(section: Section) -> &'static str {
    match section {
        Section::Quests => "error.read.missingSection.quests",
        Section::Waypoints => "error.read.missingSection.waypoints",
        Section::Npcs => "error.read.missingSection.npcs",
        Section::Stats => "error.read.missingSection.stats",
        Section::Skills => "error.read.missingSection.skills",
        Section::Corpses => "error.read.missingSection.corpses",
        Section::Mercenary => "error.read.missingSection.mercenary",
    }
}

/// Message of an invalid archive folder name.
fn folder_name_message(error: &FolderNameError, language: Language) -> String {
    match error {
        FolderNameError::Missing => owned(language, "error.folderName.missing"),
        FolderNameError::Empty => owned(language, "error.folderName.empty"),
        FolderNameError::Invalid { name } => {
            text_with(language, "error.folderName.invalid", &[("name", name)])
        }
        FolderNameError::Reserved { name } => {
            text_with(language, "error.folderName.reserved", &[("name", name)])
        }
    }
}

/// Message of a failure of the store: its path and the reason given by the system
/// (`<path>: <reason>`).
fn store_message(failure: &SaveStoreError) -> String {
    format!("{}: {}", store_path(failure).display(), failure.reason())
}

/// Path that the store could not list, read or write.
fn store_path(failure: &SaveStoreError) -> &Path {
    match failure {
        SaveStoreError::Unlistable { folder: path, .. }
        | SaveStoreError::Unreadable { file: path, .. }
        | SaveStoreError::Unwritable { path, .. } => path,
    }
}

/// `BAD_REQUEST` with `message`.
fn bad_request(message: String) -> ErrorReport {
    error(ErrorCode::BadRequest, message)
}

/// `IO_ERROR` with `message`.
fn io_error(message: String) -> ErrorReport {
    error(ErrorCode::IoError, message)
}

/// Refusal of code `code`, with `message`.
fn error(code: ErrorCode, message: String) -> ErrorReport {
    ErrorReport { code, message }
}

/// `NOT_FOUND` with `message`.
fn not_found(message: String) -> ErrorReport {
    error(ErrorCode::NotFound, message)
}

/// The text of `key` in `language`, as an owned string.
fn owned(language: Language, key: &str) -> String {
    text(language, key).to_owned()
}

mod buffer;
mod collection;
mod data;
mod dated_blocked;
mod favourites;
mod item_move;
mod restore;

#[cfg(test)]
mod tests {
    use d2r_core::language::Language::{self, En, Fr};
    use serde_json::Value;

    use super::{
        ErrorCode, ErrorReport, NoCharacterSelected, ToErrorReport, read_error_message,
        save_error_message,
    };
    use std::path::PathBuf;

    use d2r_core::save_files::FolderNameError;
    use d2r_save::error::{ReadError, Section};

    use crate::archive::ArchiveError;
    use crate::backup::BackupError;
    use crate::export::table::ExportWriteError;
    use crate::save_store::SaveStoreError;
    use crate::scan::SaveError;
    use crate::scan::read_queries::NotFound;
    use crate::settings::{MAX_GIT_MESSAGE, MAX_LIVE_SECONDS, MAX_SCAN_INTERVAL, SettingsError};

    /// The golden error file `name` of both languages, as `(language, file text)`.
    macro_rules! golden {
        ($name:literal) => {
            [
                (
                    En,
                    include_str!(concat!("../../../testdata/golden/api/en/", $name, ".json")),
                ),
                (
                    Fr,
                    include_str!(concat!("../../../testdata/golden/api/fr/", $name, ".json")),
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

    #[test]
    fn an_unknown_character_is_not_found() {
        let character = |name: &str| NotFound::Character {
            name: name.to_owned(),
        };
        assert_golden(&character("Nobody"), golden!("error-character-unknown"));
        assert_golden(
            &character("Lydia"),
            golden!("error-character-unknown-folder"),
        );
    }

    #[test]
    fn an_unknown_unique_item_is_not_found() {
        assert_golden(&NotFound::Unique { id: 1 }, golden!("error-unique-unknown"));
    }

    #[test]
    fn an_unknown_runeword_is_not_found() {
        let error = NotFound::Runeword {
            name: "Spirit".to_owned(),
            category: "weap".to_owned(),
        };
        assert_golden(&error, golden!("error-runeword-unknown"));
    }

    #[test]
    fn an_unknown_set_is_not_found() {
        let error = NotFound::Set {
            key: "Nope".to_owned(),
        };
        assert_golden(&error, golden!("error-set-unknown"));
    }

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

    #[test]
    fn a_change_made_on_settings_changed_since_is_a_conflict_of_its_own() {
        let error = SettingsError::SettingsChanged {
            sent: 0,
            current: 1,
        };
        assert_golden(&error, golden!("error-settings-changed"));
        assert_golden(&error, golden!("error-backup-settings-changed"));
    }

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

    #[test]
    fn a_backup_without_folder_is_a_bad_request() {
        assert_golden(
            &BackupError::NoBackupFolder,
            golden!("error-backup-run-without-dir"),
        );
    }

    #[test]
    fn a_move_without_character_is_a_bad_request() {
        assert_golden(&NoCharacterSelected, golden!("error-move-no-character"));
    }

    #[test]
    fn the_refused_archiving_operations_answer_the_golden_errors() {
        let named = |name: &str| name.to_owned();
        let cases = [
            (
                ArchiveError::FolderExists {
                    name: named("Archive"),
                },
                golden!("error-folder-create-exists"),
            ),
            (
                ArchiveError::FolderName(FolderNameError::Missing),
                golden!("error-folder-create-missing-name"),
            ),
            (
                ArchiveError::FolderName(FolderNameError::Reserved { name: named("CON") }),
                golden!("error-folder-create-reserved-name"),
            ),
            (
                ArchiveError::FolderNotEmpty {
                    name: named("Archive"),
                },
                golden!("error-folder-delete-not-empty"),
            ),
            (
                ArchiveError::FolderNotFound {
                    name: named("Nope"),
                },
                golden!("error-folder-delete-unknown"),
            ),
            (
                ArchiveError::FolderNotFound {
                    name: named("Nope"),
                },
                golden!("error-folder-rename-unknown"),
            ),
            (
                ArchiveError::FolderNotFound {
                    name: named("Nope"),
                },
                golden!("error-move-unknown-target"),
            ),
            (
                // Lydia of the archive folder, while an active Lydia exists
                ArchiveError::AlreadyInFolder {
                    name: named("Lydia"),
                    folder: String::new(),
                },
                golden!("error-move-file-exists"),
            ),
            (
                ArchiveError::FolderName(FolderNameError::Invalid { name: named("a/b") }),
                golden!("error-move-invalid-target"),
            ),
            (
                ArchiveError::SameFolder {
                    name: named("Eikar"),
                },
                golden!("error-move-same-folder"),
            ),
            (
                ArchiveError::CharacterNotFound {
                    name: named("Nobody"),
                },
                golden!("error-move-unknown-character"),
            ),
        ];
        for (error, files) in cases {
            assert_golden(&error, files);
        }
    }

    /// A refused write of the store on `path`.
    fn unwritable(path: &str) -> SaveStoreError {
        SaveStoreError::Unwritable {
            path: PathBuf::from(path),
            reason: "Access is denied. (os error 5)".to_owned(),
        }
    }

    #[test]
    fn the_running_game_refuses_with_its_own_code() {
        assert_eq!(
            both(&ArchiveError::GameRunning),
            expected(
                ErrorCode::GameRunning,
                "Diablo II: Resurrected is running. Quit the game before moving characters \
                 (otherwise it may overwrite the files).",
                "Diablo II: Resurrected est lancé. Quittez le jeu avant de déplacer des \
                 personnages (sinon il risque de réécrire les fichiers).",
            )
        );
    }

    #[test]
    fn a_folder_holding_saves_of_other_modes_only_refuses_with_its_own_code() {
        let error = ArchiveError::FolderHoldsOtherModes {
            name: "Hardcore".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::FolderHoldsOtherModes,
                "Folder “Hardcore” holds saves of other game modes: only empty folders can be \
                 deleted.",
                "Le dossier « Hardcore » contient des sauvegardes d'autres modes de jeu : seuls \
                 les dossiers vides peuvent être supprimés.",
            )
        );
    }

    #[test]
    fn a_missing_saves_folder_is_not_found() {
        let error = ArchiveError::SavesDirNotFound {
            dir: PathBuf::from(r"C:\saves"),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::NotFound,
                r"Saves folder not found: C:\saves",
                r"Dossier des sauvegardes introuvable : C:\saves",
            )
        );
    }

    #[test]
    fn an_empty_folder_name_is_a_bad_request() {
        assert_eq!(
            both(&ArchiveError::FolderName(FolderNameError::Empty)),
            expected(
                ErrorCode::BadRequest,
                "Empty folder name",
                "Nom de dossier vide"
            )
        );
    }

    #[test]
    fn a_character_already_in_the_target_folder_names_that_folder() {
        let in_folder = |folder: &str| ArchiveError::AlreadyInFolder {
            name: "Lydia".to_owned(),
            folder: folder.to_owned(),
        };
        assert_eq!(
            both(&in_folder("Mules")),
            expected(
                ErrorCode::FileExists,
                "Lydia is already in the folder “Mules”: move cancelled.",
                "Lydia est déjà dans le dossier « Mules » : déplacement annulé.",
            )
        );
        assert_eq!(
            both(&in_folder("")),
            expected(
                ErrorCode::FileExists,
                "Lydia is already in the active characters: move cancelled.",
                "Lydia est déjà dans les personnages actifs : déplacement annulé.",
            )
        );
    }

    #[test]
    fn another_file_of_the_character_in_the_target_folder_names_the_file_and_the_folder() {
        let in_folder = |folder: &str| ArchiveError::FileExists {
            file: "Lydia.key".to_owned(),
            name: "Lydia".to_owned(),
            folder: folder.to_owned(),
        };
        assert_eq!(
            both(&in_folder("Mules")),
            expected(
                ErrorCode::FileExists,
                "The folder “Mules” already contains Lydia.key: move of Lydia cancelled.",
                "Le dossier « Mules » contient déjà Lydia.key : déplacement de Lydia annulé.",
            )
        );
        assert_eq!(
            both(&in_folder("")),
            expected(
                ErrorCode::FileExists,
                "The active characters folder already contains Lydia.key: move of Lydia \
                 cancelled.",
                "Le dossier des personnages actifs contient déjà Lydia.key : déplacement de \
                 Lydia annulé.",
            )
        );
    }

    #[test]
    fn a_folder_that_cannot_be_created_is_an_input_output_error_with_its_path() {
        let error = ArchiveError::CannotCreateFolder(unwritable(r"C:\saves\New"));
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::IoError,
                r"Cannot create folder: C:\saves\New",
                r"Création du dossier impossible : C:\saves\New",
            )
        );
    }

    #[test]
    fn an_interrupted_move_gives_the_path_and_the_reason_of_the_failure() {
        let error = ArchiveError::MoveInterrupted(unwritable(r"C:\saves\Lydia.key"));
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::IoError,
                r"Move interrupted (C:\saves\Lydia.key: Access is denied. (os error 5)), files put back",
                r"Déplacement interrompu (C:\saves\Lydia.key: Access is denied. (os error 5)), fichiers remis en place",
            )
        );
    }

    #[test]
    fn a_failure_of_the_store_is_an_input_output_error_with_its_path_and_reason() {
        let listing = ArchiveError::Store(SaveStoreError::Unlistable {
            folder: PathBuf::from(r"C:\saves"),
            reason: "gone".to_owned(),
        });
        let reading = ArchiveError::Store(SaveStoreError::Unreadable {
            file: PathBuf::from(r"C:\saves\Lydia.d2s"),
            reason: "locked".to_owned(),
        });
        let message = |text: &str| expected(ErrorCode::IoError, text, text);
        assert_eq!(both(&listing), message(r"C:\saves: gone"));
        assert_eq!(both(&reading), message(r"C:\saves\Lydia.d2s: locked"));
        assert_eq!(
            both(&ArchiveError::Store(unwritable(r"C:\saves\Old"))),
            message(r"C:\saves\Old: Access is denied. (os error 5)")
        );
    }

    /// The message of `error` in English and in French.
    fn read_messages(error: &ReadError) -> [String; 2] {
        [En, Fr].map(|language| read_error_message(error, language))
    }

    #[test]
    fn the_errors_of_the_bits_and_codes_are_translated() {
        let cases = [
            (
                ReadError::InvalidBitCount { count: 33 },
                ["Invalid bit count: 33", "Nombre de bits invalide : 33"],
            ),
            (
                ReadError::EndOfFile { bit: 1234 },
                [
                    "Unexpected end of file (bit 1234)",
                    "Fin de fichier inattendue (bit 1234)",
                ],
            ),
            (
                ReadError::InvalidHuffmanCode,
                ["Invalid Huffman code", "Code Huffman invalide"],
            ),
            (
                ReadError::InvalidSignature { found: 0xAA55_AA54 },
                [
                    "Not a valid .d2s file",
                    "Ce n'est pas un fichier .d2s valide",
                ],
            ),
            (
                ReadError::UnsupportedVersion { version: 96 },
                [
                    "Unsupported save version: 96",
                    "Version de sauvegarde non prise en charge : 96",
                ],
            ),
        ];
        for (error, messages) in cases {
            assert_eq!(read_messages(&error), messages);
        }
    }

    #[test]
    fn the_unknown_stats_and_items_are_translated() {
        assert_eq!(
            read_messages(&ReadError::UnknownStat { id: 510 }),
            ["Unknown stat: 510", "Statistique inconnue : 510"]
        );
        let item = ReadError::UnknownItem {
            code: "xyz".to_owned(),
        };
        assert_eq!(
            read_messages(&item),
            ["Unknown item: 'xyz'", "Objet inconnu : 'xyz'"]
        );
    }

    #[test]
    fn a_missing_item_list_gives_the_bits_read_in_lowercase_hexadecimal() {
        assert_eq!(
            read_messages(&ReadError::ItemListExpected { found: 0x4E4A }),
            [
                "Item section expected (JM), found 0x4e4a",
                "Section d'objets attendue (JM), trouvé 0x4e4a",
            ]
        );
        // in lower case hexadecimal, without leading zeros
        assert_eq!(
            read_messages(&ReadError::ItemListExpected { found: 0x00A }),
            [
                "Item section expected (JM), found 0xa",
                "Section d'objets attendue (JM), trouvé 0xa",
            ]
        );
    }

    #[test]
    fn a_missing_chronicle_marker_gives_the_bits_read_in_lowercase_hexadecimal() {
        assert_eq!(
            read_messages(&ReadError::ChronicleExpected { found: 0x0403_020A }),
            [
                "Chronicle expected, found 0x403020a",
                "Chronique attendue, trouvé 0x403020a",
            ]
        );
    }

    #[test]
    fn the_missing_sections_are_translated() {
        let cases = [
            (
                Section::Quests,
                ["Quests section not found", "Section des quêtes introuvable"],
            ),
            (
                Section::Waypoints,
                [
                    "Waypoints section not found",
                    "Section des points de passage introuvable",
                ],
            ),
            (
                Section::Npcs,
                ["NPC section not found", "Section PNJ introuvable"],
            ),
            (
                Section::Stats,
                [
                    "Stats section not found",
                    "Section des statistiques introuvable",
                ],
            ),
            (
                Section::Skills,
                [
                    "Skills section not found",
                    "Section de compétences introuvable",
                ],
            ),
            (
                Section::Corpses,
                ["Corpses section not found", "Section cadavres introuvable"],
            ),
            (
                Section::Mercenary,
                [
                    "Mercenary section not found",
                    "Section mercenaire introuvable",
                ],
            ),
        ];
        for (section, messages) in cases {
            assert_eq!(
                read_messages(&ReadError::MissingSection { section }),
                messages
            );
        }
    }

    #[test]
    fn an_unreadable_item_gives_its_code_its_position_and_its_cause() {
        let error = ReadError::UnreadableItem {
            code: "rin".to_owned(),
            bit: 4567,
            cause: Box::new(ReadError::UnknownStat { id: 510 }),
        };
        assert_eq!(
            read_messages(&error),
            [
                "Item 'rin' unreadable (bit 4567): Unknown stat: 510",
                "Objet 'rin' illisible (bit 4567) : Statistique inconnue : 510",
            ]
        );
    }

    #[test]
    fn an_unreadable_save_gives_the_path_and_the_reason_of_the_store_or_its_read_error() {
        let messages =
            |error: &SaveError| [En, Fr].map(|language| save_error_message(error, language));
        let store = SaveError::Store(SaveStoreError::Unreadable {
            file: PathBuf::from(r"C:\saves\Lydia.d2s"),
            reason: "locked".to_owned(),
        });
        assert_eq!(messages(&store), [r"C:\saves\Lydia.d2s: locked"; 2]);
        let format = SaveError::Format(ReadError::UnknownStat { id: 510 });
        assert_eq!(
            messages(&format),
            ["Unknown stat: 510", "Statistique inconnue : 510"]
        );
    }

    #[test]
    fn an_export_file_that_cannot_be_written_is_an_input_output_error_with_its_reason() {
        let error = ExportWriteError {
            reason: "out of memory".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::IoError,
                "Cannot write the export file: out of memory",
                "Écriture du fichier d'export impossible : out of memory",
            )
        );
    }
}
