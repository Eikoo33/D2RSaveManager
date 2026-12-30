//! Messages of the refusals of the collections, each with its code. The technical details
//! (reason of a failed read or write) stay in the logs.

use d2r_core::describe::reference_base::ReferenceBaseError;
use d2r_game_data::language::Language;

use d2r_core::translations::text_with;

use crate::collection::backup_copies::CollectionCopyError;
use crate::collection::collection_service::CollectionError;
use crate::collection::dated_service::DatedCollectionError;
use crate::error_messages::{
    ErrorCode, ErrorReport, ToErrorReport, error, io_error, not_found, owned, store_message,
};

impl ToErrorReport for CollectionError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        match self {
            CollectionError::Unwritable(_) => {
                io_error(owned(language, "error.collection.unwritable"))
            }
        }
    }
}

impl ToErrorReport for ReferenceBaseError {
    /// The same message for an unknown item and for an unknown base: neither can be described.
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let (ReferenceBaseError::UnknownItem { key } | ReferenceBaseError::UnknownBase { key, .. }) =
            self;
        not_found(text_with(
            language,
            "error.notFound.reference",
            &[("key", key)],
        ))
    }
}

impl ToErrorReport for DatedCollectionError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        let refused = |code, key| error(code, owned(language, key));
        match self {
            DatedCollectionError::TurnedOff => refused(
                ErrorCode::DatedCollectionsTurnedOff,
                "error.datedCollection.turnedOff",
            ),
            DatedCollectionError::InProgress => refused(
                ErrorCode::DatedCollectionInProgress,
                "error.datedCollection.inProgress",
            ),
            DatedCollectionError::NotTrophyYet => refused(
                ErrorCode::DatedCollectionNotTrophyYet,
                "error.datedCollection.notTrophyYet",
            ),
            DatedCollectionError::UnreadableSave { save } => error(
                ErrorCode::DatedCollectionUnreadableSave,
                text_with(
                    language,
                    "error.datedCollection.unreadableSave",
                    &[("save", save)],
                ),
            ),
            DatedCollectionError::NoSaves => refused(
                ErrorCode::DatedCollectionNoSaves,
                "error.datedCollection.noSaves",
            ),
            DatedCollectionError::NotFound => refused(
                ErrorCode::DatedCollectionNotFound,
                "error.datedCollection.notFound",
            ),
            DatedCollectionError::TrophyNotFound => refused(
                ErrorCode::TrophyNotFound,
                "error.datedCollection.trophyNotFound",
            ),
            DatedCollectionError::TrophiesUnreadable(_) => refused(
                ErrorCode::TrophiesUnreadable,
                "error.datedCollection.trophiesUnreadable",
            ),
            DatedCollectionError::NotSetAside(_) => {
                io_error(owned(language, "error.datedCollection.notSetAside"))
            }
            DatedCollectionError::NotDeleted(_) => {
                io_error(owned(language, "error.datedCollection.notDeleted"))
            }
            DatedCollectionError::Unwritable(_) => {
                io_error(owned(language, "error.datedCollection.unwritable"))
            }
            DatedCollectionError::Blocked(blocked) => blocked.to_error_report(language),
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
            CollectionCopyError::DatedNotSetAside(_) => {
                io_error(owned(language, "error.collection.datedNotSetAside"))
            }
            CollectionCopyError::Unwritable(_) => {
                io_error(owned(language, "error.collection.unwritable"))
            }
            CollectionCopyError::DatedChoiceRequired => error(
                ErrorCode::DatedCollectionChoiceRequired,
                owned(language, "error.collection.datedChoiceRequired"),
            ),
            CollectionCopyError::TrophiesUnreadable(_) => {
                io_error(owned(language, "error.collection.trophiesUnreadable"))
            }
            CollectionCopyError::Store(failure) => io_error(store_message(failure)),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::reference_base::ReferenceBaseError;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use std::path::PathBuf;

    use crate::collection::backup_copies::CollectionCopyError;
    use crate::collection::collection_service::CollectionError;
    use crate::collection::dated_service::{DatedAction, DatedBlocked, DatedCollectionError};
    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::exclusive_work::ExclusiveWork;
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

    #[tag(unit)]
    #[test]
    fn a_collection_that_cannot_be_written_is_a_disk_error_without_its_reason() {
        assert_eq!(
            both(&CollectionError::Unwritable("disk full".to_owned())),
            expected(
                ErrorCode::IoError,
                "The collection could not be written.",
                "La collection n'a pas pu être écrite.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_that_the_tables_do_not_describe_is_not_found() {
        let key = || "unique:412".to_owned();
        let errors = [
            ReferenceBaseError::UnknownItem { key: key() },
            ReferenceBaseError::UnknownBase {
                key: key(),
                code: String::new(),
            },
        ];
        for error in errors {
            assert_eq!(
                both(&error),
                expected(
                    ErrorCode::NotFound,
                    "Unique or set item not found: unique:412",
                    "Objet unique ou de set introuvable : unique:412",
                ),
                "{error:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_copy_of_a_collection_unknown_or_unreadable_is_refused_with_its_own_code() {
        let day = || "20261208-ROTW".to_owned();
        assert_eq!(
            both(&CollectionCopyError::NotFound { day: day() }),
            expected(
                ErrorCode::CollectionCopyNotFound,
                "The backup 20261208-ROTW does not hold the collection.",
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

    #[tag(unit)]
    #[test]
    fn a_restore_without_the_choice_of_the_dated_collection_is_refused_with_its_own_code() {
        assert_eq!(
            both(&CollectionCopyError::DatedChoiceRequired),
            expected(
                ErrorCode::DatedCollectionChoiceRequired,
                "The backup holds another dated collection than the one in progress: choose \
                 which one to keep.",
                "Le backup contient une autre collection datée que celle en cours : choisissez \
                 celle à garder.",
            )
        );
    }

    #[tag(unit)]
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
            both(&CollectionCopyError::DatedNotSetAside(
                "disk full".to_owned()
            )),
            expected(
                ErrorCode::IoError,
                "The dated collection in progress could not be set aside: nothing was changed.",
                "La collection datée en cours n'a pas pu être mise de côté : rien n'a été \
                 modifié.",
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
        assert_eq!(
            both(&CollectionCopyError::TrophiesUnreadable(
                "bad json".to_owned()
            )),
            expected(
                ErrorCode::IoError,
                "The trophies of this game mode cannot be read: the collection was not restored.",
                "Les trophées de ce mode de jeu sont illisibles : la collection n'a pas été \
                 restaurée.",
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

    #[tag(unit)]
    #[test]
    fn a_dated_collection_refused_by_a_rule_has_its_own_code() {
        let cases = [
            (
                DatedCollectionError::TurnedOff,
                ErrorCode::DatedCollectionsTurnedOff,
                "The dated collections are turned off.",
                "Les collections datées sont désactivées.",
            ),
            (
                DatedCollectionError::InProgress,
                ErrorCode::DatedCollectionInProgress,
                "A dated collection is already in progress. Delete it to start a new one.",
                "Une collection datée est déjà en cours. Supprimez-la pour en commencer une \
                 nouvelle.",
            ),
            (
                DatedCollectionError::NotTrophyYet,
                ErrorCode::DatedCollectionNotTrophyYet,
                "The dated collection is complete. It becomes a trophy at the next scan.",
                "La collection datée est complète. Elle devient un trophée au prochain scan.",
            ),
            (
                DatedCollectionError::UnreadableSave {
                    save: "Archive/Lydia".to_owned(),
                },
                ErrorCode::DatedCollectionUnreadableSave,
                "The save Archive/Lydia cannot be read. The dated collection is not started.",
                "La sauvegarde Archive/Lydia est illisible. La collection datée n'est pas \
                 commencée.",
            ),
            (
                DatedCollectionError::NoSaves,
                ErrorCode::DatedCollectionNoSaves,
                "The game mode shown has no save. The dated collection is not started.",
                "Le mode de jeu affiché n'a aucune sauvegarde. La collection datée n'est pas \
                 commencée.",
            ),
            (
                DatedCollectionError::NotFound,
                ErrorCode::DatedCollectionNotFound,
                "There is no dated collection.",
                "Il n'y a pas de collection datée.",
            ),
            (
                DatedCollectionError::TrophyNotFound,
                ErrorCode::TrophyNotFound,
                "No trophy started at that date.",
                "Aucun trophée n'a commencé à cette date.",
            ),
            (
                DatedCollectionError::TrophiesUnreadable("bad json".to_owned()),
                ErrorCode::TrophiesUnreadable,
                "The trophies cannot be read.",
                "Les trophées sont illisibles.",
            ),
        ];
        for (error, code, english, french) in cases {
            assert_eq!(both(&error), expected(code, english, french), "{error:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_refused_while_a_work_runs_names_what_runs() {
        let blocked = DatedBlocked {
            action: DatedAction::Deletion,
            running: Some(ExclusiveWork::DataImport),
        };
        assert_eq!(
            both(&DatedCollectionError::Blocked(blocked)),
            expected(
                ErrorCode::DataImportRunning,
                "An import of the data is running: wait for its end before deleting the dated \
                 collection.",
                "Un import des données est en cours : attendez sa fin avant de supprimer la \
                 collection datée.",
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_that_cannot_be_written_is_a_disk_error_without_its_reason() {
        let cases = [
            (
                DatedCollectionError::NotSetAside("disk full".to_owned()),
                "The dated collection could not be set aside. Nothing was changed.",
                "La collection datée n'a pas pu être mise de côté. Rien n'a été modifié.",
            ),
            (
                DatedCollectionError::NotDeleted("disk full".to_owned()),
                "The dated collection could not be deleted.",
                "La collection datée n'a pas pu être supprimée.",
            ),
            (
                DatedCollectionError::Unwritable("disk full".to_owned()),
                "The dated collection could not be written. It is not started.",
                "La collection datée n'a pas pu être écrite. Elle n'est pas commencée.",
            ),
        ];
        for (error, english, french) in cases {
            assert_eq!(
                both(&error),
                expected(ErrorCode::IoError, english, french),
                "{error:?}"
            );
        }
    }
}
