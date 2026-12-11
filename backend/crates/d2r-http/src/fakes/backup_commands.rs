//! The fake of the commands of the copy: its refusals set by the tests, the commands it
//! received recorded.

use std::sync::Mutex;

use d2r_app::backup::{BackupError, BackupTrigger};
use d2r_app::inbound::BackupCommands;
use d2r_app::settings::{BackupUpdate, SettingsError};

use super::FakeApp;

/// A command of the copy received by the application.
#[derive(Debug, PartialEq)]
pub(crate) enum BackupCommand {
    /// [`BackupCommands::update_backup`].
    Update(BackupUpdate),
    /// [`BackupCommands::reschedule_daily_backup`].
    RescheduleDaily,
    /// [`BackupCommands::run_backup`].
    Run(BackupTrigger),
}

/// The answers of the commands of the copy, and the commands received.
#[derive(Default)]
pub(crate) struct FakeBackupCommands {
    /// Refusal of the change of the settings; none = accepted.
    pub update_refusal: Option<SettingsError>,
    /// Refusal of the copy; none = done.
    pub run_refusal: Option<BackupError>,
    /// Commands received, in their order.
    pub received: Mutex<Vec<BackupCommand>>,
}

impl FakeBackupCommands {
    fn receive(&self, command: BackupCommand) {
        self.received.lock().unwrap().push(command);
    }
}

impl BackupCommands for FakeApp {
    fn update_backup(&self, update: &BackupUpdate) -> Result<(), SettingsError> {
        let commands = &self.backup_commands;
        commands.receive(BackupCommand::Update(update.clone()));
        commands.update_refusal.clone().map_or(Ok(()), Err)
    }

    fn reschedule_daily_backup(&self) {
        self.backup_commands.receive(BackupCommand::RescheduleDaily);
    }

    fn run_backup(&self, trigger: BackupTrigger) -> Result<(), BackupError> {
        let commands = &self.backup_commands;
        commands.receive(BackupCommand::Run(trigger));
        commands.run_refusal.clone().map_or(Ok(()), Err)
    }
}
