//! The facade seen by the icon of the notification area: the state of the game and of the
//! last copy, and the actions of its menu.

use d2r_game_data::language::Language;

use crate::backup::{BackupError, BackupTrigger};
use crate::game_process::GameProbe;
use crate::inbound::{BackupCommands, LastCopy, LogCommands, SettingsCommands, TrayFacade};
use crate::scan::library::ScanSettings;
use crate::time::clock::Clock;

use super::{AppFacade, Ports};

impl<P: Ports> TrayFacade for AppFacade<P> {
    fn game_running(&self) -> bool {
        self.game.is_running()
    }

    fn last_copy(&self) -> Option<LastCopy> {
        self.copies.last().map(|last| LastCopy {
            at: self.clock.local_date_time(last.run.started_at),
            failed: last.run.error.is_some(),
        })
    }

    fn interface_language(&self) -> Language {
        self.settings.current().language
    }

    fn overlay_starts_with_game(&self) -> bool {
        self.settings.current().overlay_start_with_game
    }

    fn backup_now(&self) -> Result<(), BackupError> {
        self.run_backup(BackupTrigger::Manual)
    }

    fn open_logs_folder(&self) {
        LogCommands::open_logs_folder(self);
    }

    fn rescan_now(&self) {
        self.rescan(&ScanSettings::of(&self.settings.current()));
    }
}
