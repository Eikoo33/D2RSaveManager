//! Messages of the refusals of the collections, each with its code. The technical details
//! (reason of a failed read or write) stay in the logs.

use d2r_core::language::Language;

use d2r_core::translations::text_with;

use super::{ErrorCode, ErrorReport, ToErrorReport, error, io_error, owned, store_message};
use crate::collection::backup_copies::CollectionCopyError;
use crate::collection::collection_service::CollectionError;

impl ToErrorReport for CollectionError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        match self {
            CollectionError::AlreadyStarted => error(
                ErrorCode::CollectionAlreadyStarted,
                owned(language, "error.collection.alreadyStarted"),
            ),
            CollectionError::Unreadable(_) => {
                io_error(owned(language, "error.collection.unreadable"))
            }
            CollectionError::Unwritable(_) => {
                io_error(owned(language, "error.collection.unwritable"))
            }
        }
    }
}

impl ToErrorReport for CollectionCopyError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let of_day = |key, day: &String| text_with(language, key, &[("day", day)]);
        match self {
            CollectionCopyError::NotFound { day } => error(
                ErrorCode::CollectionCopyNotFound,
                of_day("error.collection.copyNotFound", day),
            ),
            CollectionCopyError::Unreadable { day, .. } => error(
                ErrorCode::CollectionCopyUnreadable,
                of_day("error.collection.copyUnreadable", day),
            ),
            CollectionCopyError::BackupRunning => error(
                ErrorCode::BackupRunning,
                owned(language, "error.collection.backupRunning"),
            ),
            CollectionCopyError::BackupDeletionRunning => error(
                ErrorCode::BackupDeletionRunning,
                owned(language, "error.collection.backupDeletionRunning"),
            ),
            CollectionCopyError::DataImportRunning => error(
                ErrorCode::DataImportRunning,
                owned(language, "error.collection.importRunning"),
            ),
            CollectionCopyError::CollectionRestoreRunning => error(
                ErrorCode::CollectionRestoreRunning,
                owned(language, "error.collection.restoreRunning"),
            ),
            CollectionCopyError::NotSetAside(_) => {
                io_error(owned(language, "error.collection.notSetAside"))
            }
            CollectionCopyError::Unwritable(_) => {
                io_error(owned(language, "error.collection.unwritable"))
            }
            CollectionCopyError::Store(failure) => io_error(store_message(failure)),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::language::Language::{En, Fr};

    use std::path::PathBuf;

    use super::super::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::collection::backup_copies::CollectionCopyError;
    use crate::collection::collection_service::CollectionError;
    use crate::save_store::SaveStoreError;

    /// The error in English and in French.
    fn both(error: &dyn ToErrorReport) -> [ErrorReport; 2] {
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
    fn a_collection_already_started_is_refused_with_its_own_code() {
        assert_eq!(
            both(&CollectionError::AlreadyStarted),
            expected(
                ErrorCode::CollectionAlreadyStarted,
                "The collection of this game mode is already started.",
                "La collection de ce mode de jeu est déjà commencée.",
            )
        );
    }

    #[test]
    fn a_collection_that_cannot_be_read_or_written_is_a_disk_error_without_its_reason() {
        assert_eq!(
            both(&CollectionError::Unreadable("bad json".to_owned())),
            expected(
                ErrorCode::IoError,
                "The collection of this game mode could not be read: it is kept as it is.",
                "La collection de ce mode de jeu n'a pas pu être lue : elle est gardée telle \
                 quelle.",
            )
        );
        assert_eq!(
            both(&CollectionError::Unwritable("disk full".to_owned())),
            expected(
                ErrorCode::IoError,
                "The collection could not be written.",
                "La collection n'a pas pu être écrite.",
            )
        );
    }

    #[test]
    fn a_copy_of_a_collection_unknown_or_unreadable_is_refused_with_its_own_code() {
        let day = || "20261208-ROTW".to_owned();
        assert_eq!(
            both(&CollectionCopyError::NotFound { day: day() }),
            expected(
                ErrorCode::CollectionCopyNotFound,
                "The backup 20261208-ROTW holds no backup of the collection.",
                "Le backup 20261208-ROTW ne contient pas la collection.",
            )
        );
        assert_eq!(
            both(&CollectionCopyError::Unreadable {
                day: day(),
                reason: "bad json".to_owned(),
            }),
            expected(
                ErrorCode::CollectionCopyUnreadable,
                "The collection kept in the backup 20261208-ROTW cannot be read: it is not \
                 restored.",
                "La collection gardée dans le backup 20261208-ROTW est illisible : elle n'est pas \
                 restaurée.",
            )
        );
        assert_eq!(
            both(&CollectionCopyError::BackupRunning),
            expected(
                ErrorCode::BackupRunning,
                "A backup is running: wait for its end before restoring the collection.",
                "Un backup est en cours : attendez sa fin avant de restaurer la collection.",
            )
        );
        assert_eq!(
            both(&CollectionCopyError::BackupDeletionRunning),
            expected(
                ErrorCode::BackupDeletionRunning,
                "A backup deletion is running: wait for its end before restoring the collection.",
                "Une suppression de backup est en cours : attendez sa fin avant de restaurer la \
                 collection.",
            )
        );
        assert_eq!(
            both(&CollectionCopyError::DataImportRunning),
            expected(
                ErrorCode::DataImportRunning,
                "An import of the data is running: wait for its end before restoring the \
                 collection.",
                "Un import des données est en cours : attendez sa fin avant de restaurer la \
                 collection.",
            )
        );
        assert_eq!(
            both(&CollectionCopyError::CollectionRestoreRunning),
            expected(
                ErrorCode::CollectionRestoreRunning,
                "A restore of the collection is already running.",
                "Une restauration de la collection est déjà en cours.",
            )
        );
    }

    #[test]
    fn a_restore_that_cannot_write_is_a_disk_error_without_its_reason() {
        assert_eq!(
            both(&CollectionCopyError::NotSetAside("disk full".to_owned())),
            expected(
                ErrorCode::IoError,
                "The current collection could not be set aside: nothing was changed.",
                "La collection actuelle n'a pas pu être mise de côté : rien n'a été modifié.",
            )
        );
        assert_eq!(
            both(&CollectionCopyError::Unwritable("disk full".to_owned())),
            expected(
                ErrorCode::IoError,
                "The collection could not be written.",
                "La collection n'a pas pu être écrite.",
            )
        );
        let unlistable = SaveStoreError::Unlistable {
            folder: PathBuf::from(r"C:\copies"),
            reason: "access denied".to_owned(),
        };
        let message = r"C:\copies: access denied";
        assert_eq!(
            both(&CollectionCopyError::Store(unlistable)),
            expected(ErrorCode::IoError, message, message)
        );
    }
}
