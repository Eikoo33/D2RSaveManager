//! Messages of the refusals of the reading of the backups and of the restore of a character,
//! each with its code.

use d2r_core::translations::{text, text_with};
use d2r_game_data::language::Language;

use crate::backup::restore_error::RestoreError;
use crate::error_messages::{
    ErrorCode, ErrorReport, ToErrorReport, bad_request, error, folder_name_message, io_error,
    not_found, owned, store_message,
};

impl ToErrorReport for RestoreError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let with =
            |key, values: &[(&str, &dyn std::fmt::Display)]| text_with(language, key, values);
        match self {
            RestoreError::GameRunning => error(
                ErrorCode::GameRunning,
                owned(language, "error.restore.gameRunning"),
            ),
            RestoreError::BackupRunning => error(
                ErrorCode::BackupRunning,
                owned(language, "error.backup.running"),
            ),
            RestoreError::BackupDeletionRunning => error(
                ErrorCode::BackupDeletionRunning,
                owned(language, "error.backup.deletionRunning"),
            ),
            RestoreError::DataImportRunning => error(
                ErrorCode::DataImportRunning,
                owned(language, "error.backup.importRunning"),
            ),
            RestoreError::CollectionRestoreRunning => error(
                ErrorCode::CollectionRestoreRunning,
                owned(language, "error.backup.collectionRestoreRunning"),
            ),
            RestoreError::NotTrashed { day, reason } => io_error(with(
                "error.backup.notTrashed",
                &[("day", day), ("reason", reason)],
            )),
            RestoreError::SavesDirNotFound { dir } => {
                not_found(with("error.savesDirNotFound", &[("dir", &dir.display())]))
            }
            RestoreError::NoBackupFolder => {
                bad_request(owned(language, "error.backup.noBackupFolder"))
            }
            RestoreError::BackupDirNotFound { dir } => not_found(with(
                "error.backup.folderNotFound",
                &[("dir", &dir.display())],
            )),
            RestoreError::BackupNotFound { day } => {
                not_found(with("error.restore.backupNotFound", &[("day", day)]))
            }
            RestoreError::FolderName(name) => bad_request(folder_name_message(name, language)),
            RestoreError::CharacterNotFound { name, day } => not_found(with(
                "error.restore.characterNotFound",
                &[("name", name), ("day", day)],
            )),
            RestoreError::DifferentGameMode { name, day } => error(
                ErrorCode::DifferentGameMode,
                with(
                    "error.restore.differentGameMode",
                    &[("name", name), ("day", day)],
                ),
            ),
            RestoreError::SeveralCharacters { name, folders } => {
                let folders = folders
                    .iter()
                    .map(|folder| match folder.as_str() {
                        "" => text(language, "folder.activeCharacters"),
                        folder => folder,
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                error(
                    ErrorCode::FileExists,
                    with(
                        "error.restore.severalCharacters",
                        &[("name", name), ("folders", &folders)],
                    ),
                )
            }
            RestoreError::SetAsideExists { path } => error(
                ErrorCode::FileExists,
                with("error.restore.setAsideExists", &[("path", path)]),
            ),
            RestoreError::SetAsideCopyDiffers { file } => io_error(with(
                "error.restore.setAsideCopyDiffers",
                &[("file", &file.display())],
            )),
            RestoreError::FileExists { file, name } => error(
                ErrorCode::FileExists,
                with(
                    "error.restore.fileExists",
                    &[("file", file), ("name", name)],
                ),
            ),
            RestoreError::Interrupted(failure) => io_error(with(
                "error.restore.interrupted",
                &[("reason", &store_message(failure))],
            )),
            RestoreError::InterruptedSetAsideKept { failure, path } => io_error(with(
                "error.restore.interruptedSetAsideKept",
                &[("reason", &store_message(failure)), ("path", path)],
            )),
            RestoreError::Store(failure) => io_error(store_message(failure)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::save_files::FolderNameError;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use crate::backup::restore_error::RestoreError;
    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::save_store::SaveStoreError;

    /// The error in English and in French.
    fn both(error: &RestoreError) -> [ErrorReport; 2] {
        [En, Fr].map(|language| error.to_error_report(language))
    }

    /// `code` with the English then the French message.
    fn expected(code: ErrorCode, english: &str, french: &str) -> [ErrorReport; 2] {
        [english, french].map(|message| ErrorReport {
            code,
            message: message.to_owned(),
        })
    }

    fn named(name: &str) -> String {
        name.to_owned()
    }

    #[tag(unit)]
    #[test]
    fn a_running_game_refuses_with_its_own_code() {
        assert_eq!(
            both(&RestoreError::GameRunning),
            expected(
                ErrorCode::GameRunning,
                "Diablo II: Resurrected is running. Quit the game before restoring a character \
                 (otherwise it may overwrite the files).",
                "Diablo II: Resurrected est lancé. Quittez le jeu avant de restaurer un \
                 personnage (sinon il risque de réécrire les fichiers).",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_running_backup_refuses_the_deletion_of_a_backup_with_its_own_code() {
        assert_eq!(
            both(&RestoreError::BackupRunning),
            expected(
                ErrorCode::BackupRunning,
                "A backup is running: wait for its end before deleting a backup.",
                "Un backup est en cours : attendez sa fin avant de supprimer un backup.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_running_deletion_of_a_backup_refuses_another_deletion_with_its_own_code() {
        assert_eq!(
            both(&RestoreError::BackupDeletionRunning),
            expected(
                ErrorCode::BackupDeletionRunning,
                "A backup deletion is running: wait for its end before deleting a backup.",
                "Une suppression de backup est en cours : attendez sa fin avant de supprimer un \
                 backup.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_running_import_or_restore_of_the_collection_refuses_the_deletion_with_its_own_code() {
        assert_eq!(
            both(&RestoreError::DataImportRunning),
            expected(
                ErrorCode::DataImportRunning,
                "An import of the data is running: wait for its end before deleting a backup.",
                "Un import des données est en cours : attendez sa fin avant de supprimer un \
                 backup.",
            )
        );
        assert_eq!(
            both(&RestoreError::CollectionRestoreRunning),
            expected(
                ErrorCode::CollectionRestoreRunning,
                "A restore of the collection is running: wait for its end before deleting a \
                 backup.",
                "Une restauration de la collection est en cours : attendez sa fin avant de \
                 supprimer un backup.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_backup_that_cannot_go_to_the_recycle_bin_is_an_input_output_error() {
        assert_eq!(
            both(&RestoreError::NotTrashed {
                day: named("20261216-ROTW"),
                reason: named("access denied"),
            }),
            expected(
                ErrorCode::IoError,
                "The backup 20261216-ROTW could not be sent to the Recycle Bin: access denied",
                "Le backup 20261216-ROTW n'a pas pu être envoyé à la corbeille : access denied",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn what_the_request_names_and_does_not_exist_is_not_found() {
        let errors = [
            (
                RestoreError::SavesDirNotFound {
                    dir: PathBuf::from(r"C:\saves"),
                },
                r"Saves folder not found: C:\saves",
                r"Dossier des sauvegardes introuvable : C:\saves",
            ),
            (
                RestoreError::BackupDirNotFound {
                    dir: PathBuf::from(r"C:\copies"),
                },
                r"Backup folder not found: C:\copies",
                r"Dossier de backup introuvable : C:\copies",
            ),
            (
                RestoreError::BackupNotFound {
                    day: named("20261316"),
                },
                "No backup of the day 20261316",
                "Aucun backup du jour 20261316",
            ),
            (
                RestoreError::CharacterNotFound {
                    name: named("Lydia"),
                    day: named("20261216"),
                },
                "No save of Lydia at this place of the backup of the day 20261216",
                "Aucune sauvegarde de Lydia à cet endroit du backup du jour 20261216",
            ),
        ];
        for (error, english, french) in errors {
            assert_eq!(both(&error), expected(ErrorCode::NotFound, english, french));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_request_that_cannot_be_served_as_asked_is_a_bad_request() {
        let errors = [
            (
                RestoreError::NoBackupFolder,
                "No backup folder configured",
                "Aucun dossier de backup n'est configuré",
            ),
            (
                RestoreError::FolderName(FolderNameError::Empty),
                "Empty folder name",
                "Nom de dossier vide",
            ),
        ];
        for (error, english, french) in errors {
            assert_eq!(
                both(&error),
                expected(ErrorCode::BadRequest, english, french)
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn what_the_restore_would_overwrite_or_mix_up_is_an_existing_file() {
        let errors = [
            (
                RestoreError::SeveralCharacters {
                    name: named("Lydia"),
                    folders: vec![named(""), named("Mules"), named("Old")],
                },
                "Several characters are named Lydia (Active characters, Mules, Old): keep only \
                 one before restoring.",
                "Plusieurs personnages s'appellent Lydia (Personnages actifs, Mules, Old) : \
                 n'en gardez qu'un avant de restaurer.",
            ),
            (
                RestoreError::SetAsideExists {
                    path: named(r"C:\data\set-aside\20261216\Lydia-143012"),
                },
                r"The safety copy folder C:\data\set-aside\20261216\Lydia-143012 already exists: restore cancelled.",
                r"Le dossier de copie de sécurité C:\data\set-aside\20261216\Lydia-143012 existe déjà : restauration annulée.",
            ),
            (
                RestoreError::FileExists {
                    file: named("Lydia.key"),
                    name: named("Lydia"),
                },
                "The target folder already contains Lydia.key: restore of Lydia cancelled.",
                "Le dossier cible contient déjà Lydia.key : restauration de Lydia annulée.",
            ),
        ];
        for (error, english, french) in errors {
            assert_eq!(
                both(&error),
                expected(ErrorCode::FileExists, english, french)
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_character_of_another_game_mode_is_refused_with_the_code_of_the_moves() {
        assert_eq!(
            both(&RestoreError::DifferentGameMode {
                name: named("Lydia"),
                day: named("20261216-ROTW"),
            }),
            expected(
                ErrorCode::DifferentGameMode,
                "Lydia, in the backup 20261216-ROTW, is not a character of the game mode shown: \
                 restore refused.",
                "Lydia, dans le backup 20261216-ROTW, n'est pas un personnage du mode de jeu \
                 affiché : restauration refusée.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_set_aside_copy_that_differs_from_its_original_is_an_input_output_error() {
        assert_eq!(
            both(&RestoreError::SetAsideCopyDiffers {
                file: PathBuf::from(r"C:\data\set-aside\20261216\Lydia-143012\Lydia.d2s"),
            }),
            expected(
                ErrorCode::IoError,
                r"The safety copy C:\data\set-aside\20261216\Lydia-143012\Lydia.d2s differs from its original: restore cancelled, nothing was changed.",
                r"La copie de sécurité C:\data\set-aside\20261216\Lydia-143012\Lydia.d2s est différente de l'original : restauration annulée, rien n'a été modifié.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failed_write_is_an_input_output_error_with_its_path_and_reason() {
        let failure = SaveStoreError::Unwritable {
            path: PathBuf::from(r"C:\saves\Lydia.key"),
            reason: "disk full".to_owned(),
        };
        assert_eq!(
            both(&RestoreError::Interrupted(failure.clone())),
            expected(
                ErrorCode::IoError,
                r"Restore interrupted (C:\saves\Lydia.key: disk full), files put back",
                r"Restauration interrompue (C:\saves\Lydia.key: disk full), fichiers remis en place",
            )
        );
        assert_eq!(
            both(&RestoreError::InterruptedSetAsideKept {
                failure: failure.clone(),
                path: named(r"C:\data\set-aside\20261216\Lydia-143012"),
            }),
            expected(
                ErrorCode::IoError,
                r"Restore interrupted: C:\saves\Lydia.key: disk full. Some files could not be put back; the previous version of the character is kept in C:\data\set-aside\20261216\Lydia-143012.",
                r"Restauration interrompue : C:\saves\Lydia.key: disk full. Certains fichiers n'ont pas pu être remis en place ; la version précédente du personnage est conservée dans C:\data\set-aside\20261216\Lydia-143012.",
            )
        );
        let message = r"C:\saves\Lydia.key: disk full";
        assert_eq!(
            both(&RestoreError::Store(failure)),
            expected(ErrorCode::IoError, message, message)
        );
    }
}
