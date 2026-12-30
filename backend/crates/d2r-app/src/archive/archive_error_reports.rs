//! Messages of the refusals of the archiving of the characters and of the archive folders,
//! each with its code.

use d2r_core::translations::text_with;
use d2r_game_data::language::Language;

use crate::archive::ArchiveError;
use crate::error_messages::{
    ErrorCode, ErrorReport, ToErrorReport, bad_request, error, folder_name_message, io_error,
    not_found, owned, store_message, store_path,
};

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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::save_files::FolderNameError;
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;
    use serde_json::Value;

    use crate::archive::ArchiveError;
    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::save_store::SaveStoreError;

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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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
}
