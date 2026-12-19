//! Messages of the refusals of the collections, each with its code. The technical details
//! (reason of a failed read or write) stay in the logs.

use d2r_core::language::Language;

use super::{ErrorCode, ErrorReport, ToErrorReport, error, io_error, owned};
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

#[cfg(test)]
mod tests {
    use d2r_core::language::Language::{En, Fr};

    use super::super::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::collection::collection_service::CollectionError;

    /// The error in English and in French.
    fn both(error: &CollectionError) -> [ErrorReport; 2] {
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
}
