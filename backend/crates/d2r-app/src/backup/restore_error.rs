//! Error of the reading of the dated backups, of their deletion and of the restore of a
//! character from one of them. Its `Display` is an English text for the logs.

use std::path::PathBuf;

use d2r_core::save_files::FolderNameError;
use thiserror::Error;

use crate::save_store::SaveStoreError;

/// Why a backup could not be read or deleted, or a character restored from it.
#[derive(Debug, PartialEq, Error)]
pub enum RestoreError {
    /// The game is running: a restore is never forced.
    #[error("the game is running")]
    GameRunning,
    /// A copy of the saves is running: a backup is not deleted meanwhile.
    #[error("a backup is running")]
    BackupRunning,
    /// Another backup is being deleted: a backup is not deleted meanwhile.
    #[error("a backup deletion is running")]
    BackupDeletionRunning,
    /// An import of the data is writing: a backup is not deleted meanwhile.
    #[error("an import of the data is running")]
    DataImportRunning,
    /// A copy of the collection is being restored: a backup is not deleted meanwhile.
    #[error("a restore of the collection is running")]
    CollectionRestoreRunning,
    /// The dated folder of the backup could not be sent to the Recycle Bin.
    #[error("the backup {day} could not be sent to the Recycle Bin: {reason}")]
    NotTrashed {
        /// Day of the backup.
        day: String,
        /// Reason given by the system.
        reason: String,
    },
    /// The folder of the saves is not a folder.
    #[error("saves folder not found: {}", dir.display())]
    SavesDirNotFound {
        /// Folder of the saves.
        dir: PathBuf,
    },
    /// No folder of the copies is set.
    #[error("no folder of the copies is set")]
    NoBackupFolder,
    /// The folder of the copies set does not exist.
    #[error("backup folder not found: {}", dir.display())]
    BackupDirNotFound {
        /// Folder of the copies.
        dir: PathBuf,
    },
    /// The day names no backup of the backup folder. A backup folder is named `YYYYMMDD-<suffix>`:
    /// a valid date, then the suffix of the game mode shown (`GameMode::backup_suffix`).
    #[error("no backup of the day {day}")]
    BackupNotFound {
        /// Day asked.
        day: String,
    },
    /// The name of the archive folder of the character is invalid.
    #[error("refused folder name")]
    FolderName(#[from] FolderNameError),
    /// The place asked of the backup holds no save (`.d2s`) of the character.
    #[error("no save of {name} in the backup of the day {day}")]
    CharacterNotFound {
        /// Name of the character.
        name: String,
        /// Day of the backup.
        day: String,
    },
    /// The save of the character in the backup is not of the game mode shown (or cannot be
    /// read).
    #[error("{name} in the backup {day} is not of the game mode shown")]
    DifferentGameMode {
        /// Name of the character.
        name: String,
        /// Day of the backup.
        day: String,
    },
    /// Several characters of the saves have the name of the character.
    #[error("{name} is in several folders of the saves")]
    SeveralCharacters {
        /// Name of the character.
        name: String,
        /// Folders holding one, empty for the active characters.
        folders: Vec<String>,
    },
    /// The folder the current character was to be set aside in already exists.
    #[error("the folder {path} of the set-aside version already exists")]
    SetAsideExists {
        /// Full path of the folder, as Windows writes it.
        path: String,
    },
    /// The copy of a file of the current character in the data folder differs from its
    /// original: nothing was deleted, the copies made were removed.
    #[error("the set-aside copy {} differs from its original", file.display())]
    SetAsideCopyDiffers {
        /// The copy, in the data folder.
        file: PathBuf,
    },
    /// The target folder already holds a file of the restored character that is not one of
    /// the current character set aside.
    #[error("the target folder already holds {file}, a file of {name}")]
    FileExists {
        /// Name of the file.
        file: String,
        /// Name of the character.
        name: String,
    },
    /// A write failed: what was already written was put back.
    #[error("restore interrupted, the files already written were put back")]
    Interrupted(#[source] SaveStoreError),
    /// A write failed and what was already written was undone, but a file of the current
    /// character could not be put back: its set-aside copy is kept.
    #[error("restore interrupted, the previous version of the character is kept in {path}")]
    InterruptedSetAsideKept {
        /// The write that failed.
        #[source]
        failure: SaveStoreError,
        /// Full path of the set-aside folder, as Windows writes it.
        path: String,
    },
    /// The save files could not be read or written.
    #[error(transparent)]
    Store(#[from] SaveStoreError),
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use d2r_core::save_files::FolderNameError;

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
                RestoreError::BackupDirNotFound {
                    dir: PathBuf::from("copies"),
                },
                "backup folder not found: copies",
            ),
            (
                RestoreError::BackupNotFound {
                    day: "20261316".to_owned(),
                },
                "no backup of the day 20261316",
            ),
            (RestoreError::GameRunning, "the game is running"),
            (RestoreError::BackupRunning, "a backup is running"),
            (
                RestoreError::BackupDeletionRunning,
                "a backup deletion is running",
            ),
            (
                RestoreError::NotTrashed {
                    day: "20261216-ROTW".to_owned(),
                    reason: "access denied".to_owned(),
                },
                "the backup 20261216-ROTW could not be sent to the Recycle Bin: access denied",
            ),
            (
                RestoreError::SavesDirNotFound {
                    dir: PathBuf::from("saves"),
                },
                "saves folder not found: saves",
            ),
            (
                RestoreError::from(FolderNameError::Empty),
                "refused folder name",
            ),
            (
                RestoreError::CharacterNotFound {
                    name: "Lydia".to_owned(),
                    day: "20261216".to_owned(),
                },
                "no save of Lydia in the backup of the day 20261216",
            ),
            (
                RestoreError::DifferentGameMode {
                    name: "Lydia".to_owned(),
                    day: "20261216-ROTW".to_owned(),
                },
                "Lydia in the backup 20261216-ROTW is not of the game mode shown",
            ),
            (
                RestoreError::SeveralCharacters {
                    name: "Lydia".to_owned(),
                    folders: vec![String::new(), "Old".to_owned()],
                },
                "Lydia is in several folders of the saves",
            ),
            (
                RestoreError::SetAsideExists {
                    path: r"C:\data\set-aside\20261216\Lydia-143012".to_owned(),
                },
                r"the folder C:\data\set-aside\20261216\Lydia-143012 of the set-aside version already exists",
            ),
            (
                RestoreError::SetAsideCopyDiffers {
                    file: PathBuf::from(r"C:\data\set-aside\20261216\Lydia-143012\Lydia.d2s"),
                },
                r"the set-aside copy C:\data\set-aside\20261216\Lydia-143012\Lydia.d2s differs from its original",
            ),
            (
                RestoreError::FileExists {
                    file: "Lydia.key".to_owned(),
                    name: "Lydia".to_owned(),
                },
                "the target folder already holds Lydia.key, a file of Lydia",
            ),
            (
                RestoreError::Interrupted(unlistable.clone()),
                "restore interrupted, the files already written were put back",
            ),
            (
                RestoreError::InterruptedSetAsideKept {
                    failure: unlistable.clone(),
                    path: r"C:\data\set-aside\20261216\Lydia-143012".to_owned(),
                },
                r"restore interrupted, the previous version of the character is kept in C:\data\set-aside\20261216\Lydia-143012",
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
