//! Messages of the typed errors, in the interface language (port of the messages of the Java
//! exceptions and of the codes of `ApiExceptionHandler`): each refusal of a use case is
//! reported as a code (`NOT_FOUND`, `FILE_EXISTS`…) and a message; the inbound adapters choose
//! how to answer it (the HTTP status is chosen by `d2r-http`).

use std::path::Path;

use d2r_core::language::Language;
use d2r_core::save_files::FolderNameError;
use d2r_save::error::{ReadError, Section};
use serde::Serialize;

use crate::archive::ArchiveError;
use crate::backup::BackupError;
use crate::save_store::SaveStoreError;
use crate::scan::SaveError;
use crate::scan::read_queries::NotFound;
use crate::settings::SettingsError;

/// Code of a refusal, written like the Java (`NOT_FOUND`, `FILE_EXISTS`…).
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
    /// The character is already in the target folder.
    SameFolder,
    /// A file of the target folder, or an active character, has the same name.
    FileExists,
    /// The folder already exists.
    FolderExists,
    /// The folder still holds something.
    FolderNotEmpty,
}

/// A refusal reported to the user: its code and its message in the interface language.
#[derive(Debug, PartialEq)]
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
            NotFound::Character { name } => prefixed(
                language,
                "Character not found: ",
                "Personnage introuvable : ",
                name,
            ),
            NotFound::Unique { id } => prefixed(
                language,
                "Unique item not found: ",
                "Objet unique introuvable : ",
                id,
            ),
            NotFound::Set { key } => prefixed(language, "Unknown set: ", "Set inconnu : ", key),
        };
        not_found(message)
    }
}

impl ToErrorReport for SettingsError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let message = match (self, language) {
            (SettingsError::LiveScanOutOfRange { max }, Language::En) => {
                format!("Continuous scan must be between 0 and {max} seconds")
            }
            (SettingsError::LiveScanOutOfRange { max }, Language::Fr) => {
                format!("Le scan en continu doit être compris entre 0 et {max} secondes")
            }
            (SettingsError::InvalidMuleRegex { description }, _) => prefixed(
                language,
                "Invalid mule pattern: ",
                "Motif des mules invalide : ",
                description,
            ),
            (SettingsError::ScanIntervalOutOfRange { max }, Language::En) => {
                format!("Scan interval must be between 0 and {max} minutes")
            }
            (SettingsError::ScanIntervalOutOfRange { max }, Language::Fr) => {
                format!("L'intervalle de scan doit être compris entre 0 et {max} minutes")
            }
            (SettingsError::BackupIntervalOutOfRange { max }, Language::En) => {
                format!("Backup interval must be between 0 and {max} minutes")
            }
            (SettingsError::BackupIntervalOutOfRange { max }, Language::Fr) => {
                format!("L'intervalle des copies doit être compris entre 0 et {max} minutes")
            }
            (SettingsError::InvalidDailyTime { time }, _) => prefixed(
                language,
                "Invalid daily backup time (HH:mm): ",
                "Heure de la copie quotidienne invalide (HH:mm) : ",
                time,
            ),
            (SettingsError::InvalidGitMessage { max }, Language::En) => {
                format!("The commit message must fit on one line of at most {max} characters")
            }
            (SettingsError::InvalidGitMessage { max }, Language::Fr) => {
                format!("Le message de commit doit tenir sur une ligne de {max} caractères au plus")
            }
            (SettingsError::MissingBackupDir, _) => text(
                language,
                "Choose a backup folder",
                "Choisis un dossier pour les copies",
            ),
            (SettingsError::RelativeBackupDir, _) => text(
                language,
                "The backup folder must be an absolute path",
                "Le dossier des copies doit être un chemin absolu",
            ),
            (SettingsError::BackupDirInsideSaves, _) => text(
                language,
                "The backup folder must be outside the saves folder",
                "Le dossier des copies doit être en dehors du dossier des sauvegardes",
            ),
        };
        bad_request(message)
    }
}

impl ToErrorReport for BackupError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        match self {
            BackupError::NoBackupFolder => bad_request(text(
                language,
                "No backup folder configured",
                "Aucun dossier de copie n'est configuré",
            )),
        }
    }
}

/// A move of characters asked without any character (refused by the Java controller).
#[derive(Debug, PartialEq)]
pub struct NoCharacterSelected;

impl ToErrorReport for NoCharacterSelected {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        bad_request(text(
            language,
            "No character selected",
            "Aucun personnage sélectionné",
        ))
    }
}

/// A query parameter whose value is not of its type.
#[derive(Debug, PartialEq)]
pub struct InvalidParameter {
    /// Name of the parameter.
    pub name: &'static str,
    /// Value received, as decoded.
    pub value: String,
    /// Type of the parameter.
    pub expected: ParameterType,
}

/// Type of a typed query parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParameterType {
    /// A decimal integer.
    Integer,
    /// `true` or `false`.
    Boolean,
}

impl ToErrorReport for InvalidParameter {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let InvalidParameter {
            name,
            value,
            expected,
        } = self;
        let expected = match expected {
            ParameterType::Integer => pick(language, "integer expected", "nombre entier attendu"),
            ParameterType::Boolean => {
                pick(language, "true or false expected", "true ou false attendu")
            }
        };
        bad_request(match language {
            Language::En => format!("Invalid value of {name}: '{value}' ({expected})"),
            Language::Fr => format!("Valeur invalide pour {name} : « {value} » ({expected})"),
        })
    }
}

impl ToErrorReport for ArchiveError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let fr = language == Language::Fr;
        match self {
            ArchiveError::GameRunning => error(
                ErrorCode::GameRunning,
                text(
                    language,
                    "Diablo II: Resurrected is running. Quit the game before moving characters \
                     (otherwise it may overwrite the files).",
                    "Diablo II: Resurrected est lancé. Quittez le jeu avant de déplacer des \
                     personnages (sinon il risque de réécrire les fichiers).",
                ),
            ),
            ArchiveError::SavesDirNotFound { dir } => not_found(prefixed(
                language,
                "Saves folder not found: ",
                "Dossier des sauvegardes introuvable : ",
                dir.display(),
            )),
            ArchiveError::FolderName(name) => bad_request(folder_name_message(name, language)),
            ArchiveError::FolderNotFound { name } => not_found(prefixed(
                language,
                "Folder not found: ",
                "Dossier introuvable : ",
                name,
            )),
            ArchiveError::CannotCreateFolder(failure) => io_error(prefixed(
                language,
                "Cannot create folder: ",
                "Création du dossier impossible : ",
                store_path(failure).display(),
            )),
            ArchiveError::SameFolder { name } => error(
                ErrorCode::SameFolder,
                format!(
                    "{name}{}",
                    pick(
                        language,
                        " is already in this folder.",
                        " est déjà dans ce dossier."
                    )
                ),
            ),
            ArchiveError::CharacterNotFound { name } => not_found(prefixed(
                language,
                "Character not found: ",
                "Personnage introuvable : ",
                name,
            )),
            ArchiveError::FileExists { file, name } => error(
                ErrorCode::FileExists,
                if fr {
                    format!("Le dossier cible contient déjà {file} : déplacement de {name} annulé.")
                } else {
                    format!("The target folder already contains {file}: move of {name} cancelled.")
                },
            ),
            ArchiveError::ActiveHomonym { name } => error(
                ErrorCode::FileExists,
                if fr {
                    format!("Un personnage actif s'appelle déjà {name}.")
                } else {
                    format!("An active character is already named {name}.")
                },
            ),
            ArchiveError::MoveInterrupted(failure) => io_error(if fr {
                format!(
                    "Déplacement interrompu ({}), fichiers remis en place",
                    store_message(failure)
                )
            } else {
                format!(
                    "Move interrupted ({}), files put back",
                    store_message(failure)
                )
            }),
            ArchiveError::FolderExists { name } => error(
                ErrorCode::FolderExists,
                if fr {
                    format!("Le dossier « {name} » existe déjà.")
                } else {
                    format!("Folder “{name}” already exists.")
                },
            ),
            ArchiveError::FolderNotEmpty { name } => error(
                ErrorCode::FolderNotEmpty,
                if fr {
                    format!(
                        "Le dossier « {name} » n'est pas vide : seuls les dossiers vides peuvent \
                         être supprimés."
                    )
                } else {
                    format!("Folder “{name}” is not empty: only empty folders can be deleted.")
                },
            ),
            ArchiveError::Store(failure) => io_error(store_message(failure)),
        }
    }
}

/// Message of a save that could not be read, as written in `CharacterInfo.error` and
/// `StashInfo.error`: the message of the Java exception, some of them in French only.
pub fn read_error_message(error: &ReadError, language: Language) -> String {
    match error {
        ReadError::InvalidBitCount { count } => format!("Nombre de bits invalide : {count}"),
        ReadError::EndOfFile { bit } => format!("Fin de fichier inattendue (bit {bit})"),
        ReadError::InvalidHuffmanCode => "Code Huffman invalide".to_owned(),
        ReadError::UnknownStat { id } => {
            prefixed(language, "Unknown stat: ", "Statistique inconnue : ", id)
        }
        ReadError::UnknownItem { code } => {
            prefixed(language, "Unknown item: '", "Objet inconnu : '", code) + "'"
        }
        ReadError::UnreadableItem { code, bit, cause } => format!(
            "Objet '{code}' illisible (bit {bit}) : {}",
            read_error_message(cause, language)
        ),
        ReadError::ItemListExpected { found } => prefixed(
            language,
            "Item section expected (JM), found 0x",
            "Section d'objets attendue (JM), trouvé 0x",
            format_args!("{found:x}"),
        ),
        ReadError::InvalidSignature { .. } => "Ce n'est pas un fichier .d2s valide".to_owned(),
        ReadError::UnsupportedVersion { version } => {
            format!("Version de sauvegarde non prise en charge : {version}")
        }
        ReadError::MissingSection { section } => missing_section(*section, language).to_owned(),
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

/// Message of a section of a character file that was not found.
fn missing_section(section: Section, language: Language) -> &'static str {
    match section {
        Section::Quests => pick(
            language,
            "Quests section not found",
            "Section des quêtes introuvable",
        ),
        Section::Waypoints => "Section des points de passage introuvable",
        Section::Npcs => "Section PNJ introuvable",
        Section::Stats => "Section des statistiques introuvable",
        Section::Skills => pick(
            language,
            "Skills section not found",
            "Section de compétences introuvable",
        ),
        Section::Corpses => "Section cadavres introuvable",
        Section::Mercenary => "Section mercenaire introuvable",
    }
}

/// Message of an invalid archive folder name.
fn folder_name_message(error: &FolderNameError, language: Language) -> String {
    let fr = language == Language::Fr;
    match error {
        FolderNameError::Missing => {
            text(language, "Missing folder name", "Nom de dossier manquant")
        }
        FolderNameError::Empty => text(language, "Empty folder name", "Nom de dossier vide"),
        FolderNameError::Invalid { name } if fr => format!("Nom de dossier invalide : « {name} »"),
        FolderNameError::Invalid { name } => format!("Invalid folder name: “{name}”"),
        FolderNameError::Reserved { name } if fr => format!("Nom réservé par Windows : « {name} »"),
        FolderNameError::Reserved { name } => format!("Name reserved by Windows: “{name}”"),
    }
}

/// Message of a failure of the store: its path and the reason given by the system, like
/// the message of a Java `FileSystemException` (`<path>: <reason>`).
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

/// The English or the French prefix, following `language`, followed by `value`.
fn prefixed(
    language: Language,
    english: &'static str,
    french: &'static str,
    value: impl std::fmt::Display,
) -> String {
    format!("{}{value}", pick(language, english, french))
}

/// The English or the French text, following `language`, as an owned string.
fn text(language: Language, english: &'static str, french: &'static str) -> String {
    pick(language, english, french).to_owned()
}

/// The English or the French text, following `language`.
fn pick(language: Language, english: &'static str, french: &'static str) -> &'static str {
    match language {
        Language::En => english,
        Language::Fr => french,
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::language::Language::{self, En, Fr};
    use serde_json::Value;

    use super::{
        ErrorCode, ErrorReport, InvalidParameter, NoCharacterSelected, ParameterType,
        ToErrorReport, read_error_message, save_error_message,
    };
    use std::path::PathBuf;

    use d2r_core::save_files::FolderNameError;
    use d2r_save::error::{ReadError, Section};

    use crate::archive::ArchiveError;
    use crate::backup::BackupError;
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
    fn a_wrongly_typed_parameter_is_a_bad_request_naming_it_with_its_value() {
        let invalid = |name, value: &str, expected| InvalidParameter {
            name,
            value: value.to_owned(),
            expected,
        };
        let cases = [
            (
                invalid("minSockets", "abc", ParameterType::Integer),
                "Invalid value of minSockets: 'abc' (integer expected)",
                "Valeur invalide pour minSockets : « abc » (nombre entier attendu)",
            ),
            (
                invalid("ethereal", "maybe", ParameterType::Boolean),
                "Invalid value of ethereal: 'maybe' (true or false expected)",
                "Valeur invalide pour ethereal : « maybe » (true ou false attendu)",
            ),
        ];
        for (error, english, french) in cases {
            for (language, message) in [(En, english), (Fr, french)] {
                assert_eq!(
                    error.to_error_report(language),
                    ErrorReport {
                        code: ErrorCode::BadRequest,
                        message: message.to_owned(),
                    }
                );
            }
        }
        assert_golden(
            &invalid("id", "abc", ParameterType::Integer),
            golden!("error-unique-not-a-number"),
        );
        assert_golden(
            &invalid("ethereal", "maybe", ParameterType::Boolean),
            golden!("error-items-ethereal-invalid"),
        );
    }

    #[test]
    fn the_refused_archiving_operations_answer_as_the_java() {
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
                ArchiveError::FileExists {
                    file: named("Lydia.d2s"),
                    name: named("Lydia"),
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
    fn an_active_homonym_refuses_as_an_existing_file() {
        let error = ArchiveError::ActiveHomonym {
            name: "Lydia".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::FileExists,
                "An active character is already named Lydia.",
                "Un personnage actif s'appelle déjà Lydia.",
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

    /// The same message in both languages: the Java did not translate it.
    fn french_only(message: &str) -> [String; 2] {
        [message.to_owned(), message.to_owned()]
    }

    #[test]
    fn the_errors_of_the_bits_and_codes_are_in_french_only_like_the_java() {
        let cases = [
            (
                ReadError::InvalidBitCount { count: 33 },
                "Nombre de bits invalide : 33",
            ),
            (
                ReadError::EndOfFile { bit: 1234 },
                "Fin de fichier inattendue (bit 1234)",
            ),
            (ReadError::InvalidHuffmanCode, "Code Huffman invalide"),
            (
                ReadError::InvalidSignature { found: 0xAA55_AA54 },
                "Ce n'est pas un fichier .d2s valide",
            ),
            (
                ReadError::UnsupportedVersion { version: 96 },
                "Version de sauvegarde non prise en charge : 96",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(read_messages(&error), french_only(message));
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
        // without leading zeros, like `Integer.toHexString`
        assert_eq!(
            read_messages(&ReadError::ItemListExpected { found: 0x00A }),
            [
                "Item section expected (JM), found 0xa",
                "Section d'objets attendue (JM), trouvé 0xa",
            ]
        );
    }

    #[test]
    fn only_the_quests_and_skills_sections_are_translated() {
        let section = |section| read_messages(&ReadError::MissingSection { section });
        assert_eq!(
            section(Section::Quests),
            ["Quests section not found", "Section des quêtes introuvable"]
        );
        assert_eq!(
            section(Section::Skills),
            [
                "Skills section not found",
                "Section de compétences introuvable"
            ]
        );
        let french = [
            (
                Section::Waypoints,
                "Section des points de passage introuvable",
            ),
            (Section::Npcs, "Section PNJ introuvable"),
            (Section::Stats, "Section des statistiques introuvable"),
            (Section::Corpses, "Section cadavres introuvable"),
            (Section::Mercenary, "Section mercenaire introuvable"),
        ];
        for (missing, message) in french {
            assert_eq!(section(missing), french_only(message));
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
                "Objet 'rin' illisible (bit 4567) : Unknown stat: 510",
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
        assert_eq!(messages(&store), french_only(r"C:\saves\Lydia.d2s: locked"));
        let format = SaveError::Format(ReadError::UnknownStat { id: 510 });
        assert_eq!(
            messages(&format),
            ["Unknown stat: 510", "Statistique inconnue : 510"]
        );
    }
}
