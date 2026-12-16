//! Error of the reading of the dated backups and of the restore of a character from one of
//! them. Its `Display` is an English text for the logs.

use std::path::PathBuf;

use d2r_core::save_files::FolderNameError;
use thiserror::Error;

use crate::save_store::SaveStoreError;

/// Why a backup could not be read or a character restored from it.
#[derive(Debug, PartialEq, Error)]
pub enum RestoreError {
    /// The game is running: a restore is never forced.
    #[error("the game is running")]
    GameRunning,
    /// The folder of the saves is not a folder.
    #[error("saves folder not found: {}", dir.display())]
    SavesDirNotFound {
        /// Folder of the saves.
        dir: PathBuf,
    },
    /// No folder of the copies is set.
    #[error("no folder of the copies is set")]
    NoBackupFolder,
    /// The day is not a dated folder (`YYYYMMDD`, a valid date) of the folder of the copies.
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
    /// An archive folder of the saves holds characters under the name of the folder of the
    /// set-aside versions: it must be renamed first.
    #[error("the archive folder {name} has the name reserved for the set-aside versions")]
    SetAsideFolderInUse {
        /// Name of the folder, as on the disk.
        name: String,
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
        /// Folder, relative to the saves folder, written with `/`.
        path: String,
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
                RestoreError::BackupNotFound {
                    day: "20261316".to_owned(),
                },
                "no backup of the day 20261316",
            ),
            (RestoreError::GameRunning, "the game is running"),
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
                RestoreError::SetAsideFolderInUse {
                    name: "Backup".to_owned(),
                },
                "the archive folder Backup has the name reserved for the set-aside versions",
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
                    path: "backup/20261216/Lydia-143012".to_owned(),
                },
                "the folder backup/20261216/Lydia-143012 of the set-aside version already exists",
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
                RestoreError::from(unlistable),
                "cannot list the folder copies: access denied",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
        }
    }
}
