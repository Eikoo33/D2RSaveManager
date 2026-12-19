//! The reading and the deletion of the dated backups and the restore of a character from one of
//! them, given to the application by the routes `/api/backup/copies/…`. A backup is read through its own
//! snapshot (`BackupSnapshots`), never through the library of the saves.

use crate::backup::restore::RestoreRequest;
use crate::backup::restore_error::RestoreError;
use crate::models::restore::{BackupCopy, RestoreResult};
use crate::models::saves::{CharacterDetail, CharacterInfo};

/// The dated backups and the restore of their characters, as the routes command them. Each
/// reads the folder of the copies of the current settings, refused (`NoBackupFolder`) when
/// none is set.
pub trait RestoreCommands {
    /// The dated backups of the folder of the copies, newest first (`list_copies`).
    fn backup_copies(&self) -> Result<Vec<BackupCopy>, RestoreError>;

    /// The characters of the backup `day`, in the languages and with the miscellaneous items
    /// of the settings; their `folder` and `archived` tell their place in the backup.
    fn backup_characters(&self, day: &str) -> Result<Vec<CharacterInfo>, RestoreError>;

    /// The character `name` of the folder `folder` (empty for the top) of the backup `day`,
    /// as the sheet of a character of the saves.
    fn backup_character(
        &self,
        day: &str,
        folder: &str,
        name: &str,
    ) -> Result<CharacterDetail, RestoreError>;

    /// Restores the character `request` into the saves folder of the settings; refused while
    /// the game runs (`RestoreService`). The snapshot of the saves is forgotten once the disk
    /// changed.
    fn restore_character(&self, request: RestoreRequest<'_>)
    -> Result<RestoreResult, RestoreError>;

    /// Sends the backup `day` of the mode shown by the saves to the Recycle Bin (`delete_copy`);
    /// refused while a copy of the saves runs (`BackupRunning`).
    fn delete_backup(&self, day: &str) -> Result<(), RestoreError>;
}
