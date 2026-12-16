//! Error of the reading of the dated backups and of the restore of a character from one of
//! them. Its `Display` is an English text for the logs.

use thiserror::Error;

use crate::save_store::SaveStoreError;

/// Why a backup could not be read or a character restored from it.
#[derive(Clone, Debug, PartialEq, Error)]
pub enum RestoreError {
    /// No folder of the copies is set.
    #[error("no folder of the copies is set")]
    NoBackupFolder,
    /// The day is not a dated folder (`YYYYMMDD`, a valid date) of the folder of the copies.
    #[error("no backup of the day {day}")]
    BackupNotFound {
        /// Day asked.
        day: String,
    },
    /// The save files could not be read or written.
    #[error(transparent)]
    Store(#[from] SaveStoreError),
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::RestoreError;
    use crate::save_store::SaveStoreError;

    #[test]
    fn every_error_has_an_english_text_for_the_logs() {
        let unlistable = SaveStoreError::Unlistable {
            folder: PathBuf::from("copies"),
            reason: "access denied".to_owned(),
        };
        let texts = [
            (
                RestoreError::NoBackupFolder,
                "no folder of the copies is set",
            ),
            (
                RestoreError::BackupNotFound {
                    day: "20261316".to_owned(),
                },
                "no backup of the day 20261316",
            ),
            (
                RestoreError::from(unlistable),
                "cannot list the folder copies: access denied",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
        }
    }
}
