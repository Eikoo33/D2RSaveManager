//! The commands of the settings: `PUT /api/settings` and `POST /api/rescan`.

use d2r_app::scan::library::ScanSettings;
use d2r_app::settings::{Settings, SettingsError, SettingsUpdate};

/// The commands of the settings, as the routes send them.
pub trait SettingsCommands {
    /// Changes the settings given by `update`, then schedules again the periodic scan and the
    /// live check if their interval changed; the settings after the change, nothing changed
    /// if a value is refused (`update_settings` of `d2r_app::scan::scan_scheduler`).
    fn update_settings(&self, update: &SettingsUpdate) -> Result<Settings, SettingsError>;

    /// Scans the saves for `settings` now, whatever the snapshot, with the trigger `MANUAL`
    /// (`SaveLibrary::refresh`).
    fn rescan(&self, settings: &ScanSettings);
}
