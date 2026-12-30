//! Messages of the typed errors, in the interface language: each refusal of a use case is
//! reported as a code (`NOT_FOUND`, `FILE_EXISTS`…) and a message; the inbound adapters choose
//! how to answer it (the HTTP status is chosen by `d2r-http`).
//!
//! This module holds the codes, the report and the trait, the messages of the save reading
//! errors and the helpers that build a report. It names no domain: each domain reports its own
//! errors, in a file `<topic>_error_reports.rs` of its folder (`item_move/move_error_reports.rs`…).

use std::fmt::Display;
use std::path::Path;

use d2r_core::save_files::FolderNameError;
use d2r_core::translations::{text, text_with};
use d2r_game_data::language::Language;
use d2r_save::error::{ReadError, Section};
use serde::Serialize;

use crate::save_store::{SaveError, SaveStoreError};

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

/// A move of characters asked without any character (refused before any command).
#[derive(Debug, PartialEq)]
pub struct NoCharacterSelected;

impl ToErrorReport for NoCharacterSelected {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        bad_request(owned(language, "error.archive.noCharacterSelected"))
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
pub(crate) fn folder_name_message(error: &FolderNameError, language: Language) -> String {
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
pub(crate) fn store_message(failure: &SaveStoreError) -> String {
    format!("{}: {}", store_path(failure).display(), failure.reason())
}

/// Path that the store could not list, read or write.
pub(crate) fn store_path(failure: &SaveStoreError) -> &Path {
    match failure {
        SaveStoreError::Unlistable { folder: path, .. }
        | SaveStoreError::Unreadable { file: path, .. }
        | SaveStoreError::Unwritable { path, .. } => path,
    }
}

/// `BAD_REQUEST` with `message`.
pub(crate) fn bad_request(message: String) -> ErrorReport {
    error(ErrorCode::BadRequest, message)
}

/// `IO_ERROR` with `message`.
pub(crate) fn io_error(message: String) -> ErrorReport {
    error(ErrorCode::IoError, message)
}

/// Refusal of code `code`, with `message`.
pub(crate) fn error(code: ErrorCode, message: String) -> ErrorReport {
    ErrorReport { code, message }
}

/// `NOT_FOUND` with `message`.
pub(crate) fn not_found(message: String) -> ErrorReport {
    error(ErrorCode::NotFound, message)
}

/// The text of `key` in `language`, as an owned string.
pub(crate) fn owned(language: Language, key: &str) -> String {
    text(language, key).to_owned()
}

#[cfg(test)]
mod tests {
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;
    use serde_json::Value;

    use super::{NoCharacterSelected, ToErrorReport, read_error_message, save_error_message};
    use std::path::PathBuf;

    use d2r_save::error::{ReadError, Section};

    use crate::save_store::{SaveError, SaveStoreError};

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

    #[tag(golden)]
    #[test]
    fn a_move_without_character_is_a_bad_request() {
        assert_golden(&NoCharacterSelected, golden!("error-move-no-character"));
    }

    /// The message of `error` in English and in French.
    fn read_messages(error: &ReadError) -> [String; 2] {
        [En, Fr].map(|language| read_error_message(error, language))
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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
}
