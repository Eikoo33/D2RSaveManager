//! The commands of the settings in the fake application: recorded, an update refused or
//! answered with the settings of the fake.

use std::sync::Mutex;

use d2r_app::inbound::{Application, SettingsCommands};
use d2r_app::scan::library::ScanSettings;
use d2r_app::settings::{SettingsError, SettingsUpdate, VersionedSettings};

use super::FakeApp;

/// A command of the settings received by the fake.
#[derive(Debug, PartialEq)]
pub(crate) enum SettingsCommand {
    /// `update_settings`.
    Update(SettingsUpdate),
    /// `rescan`.
    Rescan(ScanSettings),
}

/// The answers of the fake to the commands of the settings, and the commands received.
#[derive(Default)]
pub(crate) struct FakeSettingsCommands {
    /// Refusal of the updates; none to accept them.
    pub refusal: Option<SettingsError>,
    /// The commands received, in their order.
    pub received: Mutex<Vec<SettingsCommand>>,
}

impl FakeSettingsCommands {
    fn record(&self, command: SettingsCommand) {
        self.received.lock().unwrap().push(command);
    }
}

impl SettingsCommands for FakeApp {
    fn update_settings(&self, update: &SettingsUpdate) -> Result<VersionedSettings, SettingsError> {
        self.settings_commands
            .record(SettingsCommand::Update(update.clone()));
        match &self.settings_commands.refusal {
            Some(refusal) => Err(refusal.clone()),
            None => Ok(self.versioned_settings()),
        }
    }

    fn rescan(&self, settings: &ScanSettings) {
        self.settings_commands
            .record(SettingsCommand::Rescan(settings.clone()));
    }
}
