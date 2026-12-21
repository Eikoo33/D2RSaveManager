//! The restore commands of the facade: the backups of the mode shown, read, restored,
//! deleted and opened in the file explorer.

use std::path::PathBuf;
use std::sync::Arc;

use d2r_core::game_mode::GameMode;

use crate::backup::copies::{day_dir, delete_copy, deletion_refused_while_running, list_copies};
use crate::backup::explorer::open_in_explorer;
use crate::backup::recorded_backups::ExclusiveWork;
use crate::backup::restore::RestoreRequest;
use crate::backup::restore_error::RestoreError;
use crate::inbound::RestoreCommands;
use crate::models::restore::{BackupCopy, RestoreResult};
use crate::models::saves::{CharacterDetail, CharacterInfo};
use crate::scan::library::ScanSettings;
use crate::scan::read_queries;
use crate::scan::snapshot::Snapshot;
use crate::settings::Settings;

use super::{AppFacade, Ports, copies_dir, existing_copies_dir};

impl<P: Ports> AppFacade<P> {
    /// The snapshot of the backup `day` of the folder of the copies of the settings, in their
    /// languages and with their miscellaneous items, read in the mode shown: a
    /// backup of another mode is not found.
    fn backup_snapshot(&self, day: &str) -> Result<Arc<Snapshot>, RestoreError> {
        let settings = self.settings.current();
        let (dir, mode) = self.backup_dir(&settings, day)?;
        Ok(self.backups.snapshot(&ScanSettings {
            saves_dir: dir,
            game_mode: mode,
            ..ScanSettings::of(&settings)
        }))
    }

    /// The folder of the backup `day` of the folder of the copies of `settings`, and the mode
    /// shown, whose backups alone are found.
    fn backup_dir(
        &self,
        settings: &Settings,
        day: &str,
    ) -> Result<(PathBuf, GameMode), RestoreError> {
        let mode = self.snapshot_of(settings).game_mode;
        Ok((
            day_dir(&self.saves, &copies_dir(settings)?, day, mode)?,
            mode,
        ))
    }
}

impl<P: Ports> RestoreCommands for AppFacade<P> {
    /// The backups of the mode shown.
    fn backup_copies(&self) -> Result<Vec<BackupCopy>, RestoreError> {
        let settings = self.settings.current();
        let copies_dir = copies_dir(&settings)?;
        list_copies(
            &self.saves,
            &copies_dir,
            self.snapshot_of(&settings).game_mode,
        )
    }

    fn backup_characters(&self, day: &str) -> Result<Vec<CharacterInfo>, RestoreError> {
        Ok(self.backup_snapshot(day)?.characters.clone())
    }

    fn backup_character(
        &self,
        day: &str,
        folder: &str,
        name: &str,
    ) -> Result<CharacterDetail, RestoreError> {
        let snapshot = self.backup_snapshot(day)?;
        read_queries::character(&snapshot, folder, name).map_err(|_| {
            RestoreError::CharacterNotFound {
                name: name.to_owned(),
                day: day.to_owned(),
            }
        })
    }

    fn restore_character(
        &self,
        request: RestoreRequest<'_>,
    ) -> Result<RestoreResult, RestoreError> {
        let settings = self.settings.current();
        let copies_dir = copies_dir(&settings)?;
        let mode = self.snapshot_of(&settings).game_mode;
        self.restore
            .restore(&settings.saves_dir, &copies_dir, mode, request)
    }

    /// Refused while a copy, another deletion, an import or a restore of the collection runs,
    /// the refusal naming it. A copy asked during the deletion waits for its end.
    fn delete_backup(&self, day: &str) -> Result<(), RestoreError> {
        self.copies
            .unless_running(ExclusiveWork::BackupDeletion, || {
                let settings = self.settings.current();
                let copies_dir = copies_dir(&settings)?;
                let mode = self.snapshot_of(&settings).game_mode;
                delete_copy(&self.saves, &self.trash, &copies_dir, day, mode)
            })
            .unwrap_or_else(|running| deletion_refused_while_running(day, running))
    }

    fn open_backup_folder(&self) -> Result<(), RestoreError> {
        let settings = self.settings.current();
        open_in_explorer(&self.folders, existing_copies_dir(&self.saves, &settings))
    }

    /// A backup of the mode shown.
    fn open_backup_copy_folder(&self, day: &str) -> Result<(), RestoreError> {
        let settings = self.settings.current();
        let dir = self.backup_dir(&settings, day).map(|(dir, _)| dir);
        open_in_explorer(&self.folders, dir)
    }
}
