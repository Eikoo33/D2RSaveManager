//! Messages of the refusals of the export and of the import of the data, each with its code.
//! The technical details of a failed read of the data folder stay in the logs; the reason why a
//! file of an import is refused is given, as it names what is wrong in the zip.

use d2r_core::translations::{text, text_counted, text_with};
use d2r_game_data::language::Language;

use crate::data::data_folder::UnreadableDataFile;
use crate::data::data_import::DataImportError;
use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport, error};

impl ToErrorReport for UnreadableDataFile {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        error(
            ErrorCode::DataExportFailed,
            text_with(language, "error.data.exportFailed", &[("path", &self.path)]),
        )
    }
}

impl ToErrorReport for DataImportError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        match self {
            DataImportError::NotAnExport { reason } => error(
                ErrorCode::DataImportNotAnExport,
                text_with(
                    language,
                    "error.data.importNotAnExport",
                    &[("reason", reason)],
                ),
            ),
            DataImportError::UnreadableFile { path, reason } => error(
                ErrorCode::DataImportUnreadableFile,
                text_with(
                    language,
                    "error.data.importUnreadableFile",
                    &[("path", path), ("reason", reason)],
                ),
            ),
            DataImportError::WriteFailed {
                path,
                reason,
                written,
                ..
            } if written.is_empty() => error(
                ErrorCode::DataImportWriteFailed,
                text_with(
                    language,
                    "error.data.importWriteFailedFirst",
                    &[("path", path), ("reason", reason)],
                ),
            ),
            DataImportError::WriteFailed {
                path,
                reason,
                written,
                ..
            } => error(
                ErrorCode::DataImportWriteFailed,
                text_counted(
                    language,
                    "error.data.importWriteFailed",
                    written.len(),
                    &[
                        ("path", path),
                        ("reason", reason),
                        ("written", &written.join(", ")),
                    ],
                ),
            ),
            DataImportError::DatedChoiceRequired { .. } => error(
                ErrorCode::DatedCollectionChoiceRequired,
                text(language, "error.data.importDatedChoiceRequired").to_owned(),
            ),
            DataImportError::ImportRunning => error(
                ErrorCode::DataImportRunning,
                text(language, "error.data.importRunning").to_owned(),
            ),
            DataImportError::BackupRunning => error(
                ErrorCode::BackupRunning,
                text(language, "error.data.importBackupRunning").to_owned(),
            ),
            DataImportError::BackupDeletionRunning => error(
                ErrorCode::BackupDeletionRunning,
                text(language, "error.data.importBackupDeletionRunning").to_owned(),
            ),
            DataImportError::CollectionRestoreRunning => error(
                ErrorCode::CollectionRestoreRunning,
                text(language, "error.data.importCollectionRestoreRunning").to_owned(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use crate::data::data_folder::UnreadableDataFile;
    use crate::data::data_import::DataImportError;
    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};

    #[tag(unit)]
    #[test]
    fn a_file_that_cannot_be_read_fails_the_export_with_its_own_code_and_its_path() {
        let unreadable = UnreadableDataFile {
            path: "history/scans.json".to_owned(),
            reason: "access denied".to_owned(),
        };
        assert_eq!(
            [En, Fr].map(|language| unreadable.to_error_report(language)),
            [
                "The data could not be exported: the file history/scans.json could not be read.",
                "Les données n'ont pas pu être exportées : le fichier history/scans.json n'a pas \
                 pu être lu.",
            ]
            .map(|message| ErrorReport {
                code: ErrorCode::DataExportFailed,
                message: message.to_owned(),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn each_refusal_of_an_import_has_its_code_and_its_message() {
        let write_failed = |written: &[&str]| DataImportError::WriteFailed {
            path: "history/scans.json".to_owned(),
            reason: "disk full".to_owned(),
            written: written.iter().map(|path| (*path).to_owned()).collect(),
            deleted_dated: vec![],
        };
        let cases = [
            (
                DataImportError::NotAnExport {
                    reason: "invalid Zip archive".to_owned(),
                },
                ErrorCode::DataImportNotAnExport,
                "This file is not an export of the data of D2R Save Manager (invalid Zip \
                 archive).",
                "Ce fichier n'est pas un export des données de D2R Save Manager (invalid Zip \
                 archive).",
            ),
            (
                DataImportError::UnreadableFile {
                    path: "settings.json".to_owned(),
                    reason: "not a JSON object".to_owned(),
                },
                ErrorCode::DataImportUnreadableFile,
                "The data were not imported: the file settings.json of the export cannot be \
                 read (not a JSON object). Nothing was written.",
                "Les données n'ont pas été importées : le fichier settings.json de l'export ne \
                 peut pas être lu (not a JSON object). Rien n'a été écrit.",
            ),
            (
                write_failed(&["settings.json", "collection/rotw.json"]),
                ErrorCode::DataImportWriteFailed,
                "The import of the data stopped: the file history/scans.json could not be \
                 written (disk full). Files written before it: settings.json, \
                 collection/rotw.json.",
                "L'import des données s'est arrêté : le fichier history/scans.json n'a pas pu \
                 être écrit (disk full). Fichiers écrits avant lui : settings.json, \
                 collection/rotw.json.",
            ),
            (
                write_failed(&["settings.json"]),
                ErrorCode::DataImportWriteFailed,
                "The import of the data stopped: the file history/scans.json could not be \
                 written (disk full). File written before it: settings.json.",
                "L'import des données s'est arrêté : le fichier history/scans.json n'a pas pu \
                 être écrit (disk full). Fichier écrit avant lui : settings.json.",
            ),
            (
                write_failed(&[]),
                ErrorCode::DataImportWriteFailed,
                "The import of the data failed: the file history/scans.json could not be \
                 written (disk full). No file was written.",
                "L'import des données a échoué : le fichier history/scans.json n'a pas pu être \
                 écrit (disk full). Aucun fichier n'a été écrit.",
            ),
            (
                DataImportError::DatedChoiceRequired {
                    modes: vec![GameMode::default()],
                },
                ErrorCode::DatedCollectionChoiceRequired,
                "The zip holds another dated collection than the one in progress: choose which \
                 one to keep. Nothing was written.",
                "Le zip contient une autre collection datée que celle en cours : choisissez \
                 celle à garder. Rien n'a été écrit.",
            ),
            (
                DataImportError::ImportRunning,
                ErrorCode::DataImportRunning,
                "An import of the data is already running.",
                "Un import des données est déjà en cours.",
            ),
            (
                DataImportError::BackupRunning,
                ErrorCode::BackupRunning,
                "A backup is running: wait for its end before importing the data.",
                "Un backup est en cours : attendez sa fin avant d'importer les données.",
            ),
            (
                DataImportError::BackupDeletionRunning,
                ErrorCode::BackupDeletionRunning,
                "A backup deletion is running: wait for its end before importing the data.",
                "Une suppression de backup est en cours : attendez sa fin avant d'importer les \
                 données.",
            ),
            (
                DataImportError::CollectionRestoreRunning,
                ErrorCode::CollectionRestoreRunning,
                "A restore of the collection is running: wait for its end before importing the \
                 data.",
                "Une restauration de la collection est en cours : attendez sa fin avant \
                 d'importer les données.",
            ),
        ];
        for (refusal, code, en, fr) in cases {
            assert_eq!(
                [En, Fr].map(|language| refusal.to_error_report(language)),
                [en, fr].map(|message| ErrorReport {
                    code,
                    message: message.to_owned(),
                }),
                "{refusal:?}"
            );
        }
    }
}
