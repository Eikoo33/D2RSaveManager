//! Messages of a start or a deletion of a dated collection refused while a backup or a work
//! runs, each with the code of what runs.

use d2r_game_data::language::Language;

use crate::collection::dated_service::{DatedAction, DatedBlocked};
use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport, error, owned};
use crate::exclusive_work::ExclusiveWork;

impl ToErrorReport for DatedBlocked {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let (code, key) = match (self.action, self.running) {
            (DatedAction::Start, None) => (
                ErrorCode::BackupRunning,
                "error.datedCollection.startBackupRunning",
            ),
            (DatedAction::Start, Some(ExclusiveWork::BackupDeletion)) => (
                ErrorCode::BackupDeletionRunning,
                "error.datedCollection.startBackupDeletionRunning",
            ),
            (DatedAction::Start, Some(ExclusiveWork::CollectionRestore)) => (
                ErrorCode::CollectionRestoreRunning,
                "error.datedCollection.startRestoreRunning",
            ),
            (DatedAction::Start, Some(ExclusiveWork::DataImport)) => (
                ErrorCode::DataImportRunning,
                "error.datedCollection.startImportRunning",
            ),
            (DatedAction::Deletion, None) => (
                ErrorCode::BackupRunning,
                "error.datedCollection.deletionBackupRunning",
            ),
            (DatedAction::Deletion, Some(ExclusiveWork::BackupDeletion)) => (
                ErrorCode::BackupDeletionRunning,
                "error.datedCollection.deletionBackupDeletionRunning",
            ),
            (DatedAction::Deletion, Some(ExclusiveWork::CollectionRestore)) => (
                ErrorCode::CollectionRestoreRunning,
                "error.datedCollection.deletionRestoreRunning",
            ),
            (DatedAction::Deletion, Some(ExclusiveWork::DataImport)) => (
                ErrorCode::DataImportRunning,
                "error.datedCollection.deletionImportRunning",
            ),
        };
        error(code, owned(language, key))
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use crate::collection::dated_service::{DatedAction, DatedBlocked};
    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::exclusive_work::ExclusiveWork;

    /// The messages of `action` refused while `running` runs, in English and in French.
    fn both(action: DatedAction, running: Option<ExclusiveWork>) -> [ErrorReport; 2] {
        let blocked = DatedBlocked { action, running };
        [En, Fr].map(|language| blocked.to_error_report(language))
    }

    /// `code` with the English then the French message.
    fn expected(code: ErrorCode, english: &str, french: &str) -> [ErrorReport; 2] {
        [english, french].map(|message| ErrorReport {
            code,
            message: message.to_owned(),
        })
    }

    #[tag(unit)]
    #[test]
    fn a_start_refused_names_what_runs_with_its_code() {
        let start = |running| both(DatedAction::Start, running);
        assert_eq!(
            start(None),
            expected(
                ErrorCode::BackupRunning,
                "A backup is running: wait for its end before starting the dated collection.",
                "Un backup est en cours : attendez sa fin avant de démarrer la collection datée.",
            )
        );
        assert_eq!(
            start(Some(ExclusiveWork::BackupDeletion)),
            expected(
                ErrorCode::BackupDeletionRunning,
                "A backup deletion is running: wait for its end before starting the dated \
                 collection.",
                "Une suppression de backup est en cours : attendez sa fin avant de démarrer la \
                 collection datée.",
            )
        );
        assert_eq!(
            start(Some(ExclusiveWork::CollectionRestore)),
            expected(
                ErrorCode::CollectionRestoreRunning,
                "A restore of the collection is running: wait for its end before starting the \
                 dated collection.",
                "Une restauration de la collection est en cours : attendez sa fin avant de \
                 démarrer la collection datée.",
            )
        );
        assert_eq!(
            start(Some(ExclusiveWork::DataImport)),
            expected(
                ErrorCode::DataImportRunning,
                "An import of the data is running: wait for its end before starting the dated \
                 collection.",
                "Un import des données est en cours : attendez sa fin avant de démarrer la \
                 collection datée.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_deletion_refused_names_what_runs_with_its_code() {
        let deletion = |running| both(DatedAction::Deletion, running);
        assert_eq!(
            deletion(None),
            expected(
                ErrorCode::BackupRunning,
                "A backup is running: wait for its end before deleting the dated collection.",
                "Un backup est en cours : attendez sa fin avant de supprimer la collection datée.",
            )
        );
        assert_eq!(
            deletion(Some(ExclusiveWork::BackupDeletion)),
            expected(
                ErrorCode::BackupDeletionRunning,
                "A backup deletion is running: wait for its end before deleting the dated \
                 collection.",
                "Une suppression de backup est en cours : attendez sa fin avant de supprimer la \
                 collection datée.",
            )
        );
        assert_eq!(
            deletion(Some(ExclusiveWork::CollectionRestore)),
            expected(
                ErrorCode::CollectionRestoreRunning,
                "A restore of the collection is running: wait for its end before deleting the \
                 dated collection.",
                "Une restauration de la collection est en cours : attendez sa fin avant de \
                 supprimer la collection datée.",
            )
        );
        assert_eq!(
            deletion(Some(ExclusiveWork::DataImport)),
            expected(
                ErrorCode::DataImportRunning,
                "An import of the data is running: wait for its end before deleting the dated \
                 collection.",
                "Un import des données est en cours : attendez sa fin avant de supprimer la \
                 collection datée.",
            )
        );
    }
}
