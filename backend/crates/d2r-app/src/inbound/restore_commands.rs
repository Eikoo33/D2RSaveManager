//! The reading and the deletion of the dated backups, the restore of a character from one of
//! them, and the folder of the copies or of a backup opened in the file explorer, given to the
//! application by the routes `/api/backup/copies/…` and `/api/backup/open-folder`. A backup is
//! read through its own snapshot (`BackupSnapshots`), never through the library of the saves.

use crate::backup::restore::RestoreRequest;
use crate::backup::restore_dto::{BackupCopy, RestoreResult};
use crate::backup::restore_error::RestoreError;
use crate::scan::saves_dto::{CharacterDetail, CharacterInfo};
use crate::scan::sheet_choice::SheetChoice;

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
    /// as the sheet of a character of the saves. Its values are those of the auras and of
    /// the skills of `choice`, as `read_queries::character` gives them.
    fn backup_character(
        &self,
        day: &str,
        folder: &str,
        name: &str,
        choice: &SheetChoice,
    ) -> Result<CharacterDetail, RestoreError>;

    /// Restores the character `request` into the saves folder of the settings; refused while
    /// the game runs (`RestoreService`). The snapshot of the saves is forgotten once the disk
    /// changed.
    fn restore_character(&self, request: RestoreRequest<'_>)
    -> Result<RestoreResult, RestoreError>;

    /// Sends the backup `day` of the mode shown to the Recycle Bin (`delete_copy`). Refused
    /// while a copy of the saves (`BackupRunning`), the writes of an import
    /// (`DataImportRunning`) or a restore of the collection (`CollectionRestoreRunning`) run.
    fn delete_backup(&self, day: &str) -> Result<(), RestoreError>;

    /// Opens the folder of the copies in the file explorer; refused (`BackupDirNotFound`) when
    /// it does not exist, never created.
    fn open_backup_folder(&self) -> Result<(), RestoreError>;

    /// Opens the folder of the backup `day` in the file explorer: only a backup that
    /// [`RestoreCommands::backup_copies`] lists, refused otherwise (`BackupNotFound`).
    fn open_backup_copy_folder(&self, day: &str) -> Result<(), RestoreError>;
}
