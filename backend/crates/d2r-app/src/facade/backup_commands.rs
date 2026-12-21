//! The backup commands of the facade: the backup settings changed, the daily backup
//! rescheduled and a backup run.

use crate::backup::backup_scheduler::Backups;
use crate::backup::{BackupError, BackupTrigger};
use crate::inbound::BackupCommands;
use crate::settings::{BackupUpdate, SettingsError};

use super::{AppFacade, Ports};

impl<P: Ports> BackupCommands for AppFacade<P> {
    fn update_backup(&self, update: &BackupUpdate) -> Result<(), SettingsError> {
        self.settings.update_backup(update)
    }

    fn reschedule_daily_backup(&self) {
        self.copy_schedule.reschedule_daily();
    }

    fn run_backup(&self, trigger: BackupTrigger) -> Result<(), BackupError> {
        self.copies.run(trigger).map(|_| ())
    }
}
