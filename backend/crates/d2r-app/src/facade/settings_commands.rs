//! The settings commands of the facade: the settings changed and the saves scanned again.

use crate::inbound::SettingsCommands;
use crate::scan::library::{ScanSettings, ScanTrigger};
use crate::scan::scan_scheduler::update_settings;
use crate::settings::{SettingsError, SettingsUpdate, VersionedSettings};

use super::{AppFacade, Ports};

impl<P: Ports> SettingsCommands for AppFacade<P> {
    /// A change of the setting of the dated collections scans at once: the pause of the dated
    /// collections starts, or their resume comes, at the change.
    fn update_settings(&self, update: &SettingsUpdate) -> Result<VersionedSettings, SettingsError> {
        let was_on = self.settings.current().dated_collections;
        let versioned = update_settings(&self.settings, &self.scan_schedule, update)?;
        if versioned.settings.dated_collections != was_on {
            self.scans
                .refresh(&ScanSettings::of(&versioned.settings), ScanTrigger::Change);
        }
        Ok(versioned)
    }

    fn rescan(&self, settings: &ScanSettings) {
        self.scans.refresh(settings, ScanTrigger::Manual);
    }
}
