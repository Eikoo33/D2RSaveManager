//! What the routes read, as one facade of the application ([`Application`]): the router
//! receives it in its state ([`ApiState`]), so that it is tested with a hand-written fake, and
//! the assembly wires a single adapter over the services of `d2r-app` (`AppSettings`,
//! `SaveLibrary`, `ScanScheduler`, `ScanHistory`, `BackupService`, `BackupHistory`,
//! `BackupScheduler`, `GitSync`, `InventoryExport`, the game probe and the clock). The facade only gives
//! elementary reads, and the commands of the writes through the traits it requires
//! ([`SettingsCommands`]): the bodies of the routes are built by the router.

use std::path::Path;
use std::sync::Arc;

use d2r_app::backup::git_sync::GitRepo;
use d2r_app::export::format::ExportFormat;
use d2r_app::export::inventory::ExportFile;
use d2r_app::export::table::ExportWriteError;
use d2r_app::history::backup_history::BackupRecord;
use d2r_app::history::history_store::RunPage;
use d2r_app::history::scan_history::ScanRecord;
use d2r_app::scan::library::{ScanSettings, ScanTrigger};
use d2r_app::scan::snapshot::Snapshot;
use d2r_app::settings::Settings;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::describe::item_describer::ItemDescriber;

mod archive_commands;
mod backup_commands;
mod settings_commands;
pub use archive_commands::ArchiveCommands;
pub use backup_commands::BackupCommands;
pub use settings_commands::SettingsCommands;

/// The application, as the routes read it.
pub trait Application: ArchiveCommands + SettingsCommands + BackupCommands + Send + Sync {
    /// Values of the settings (`AppSettings`).
    fn settings(&self) -> Settings;

    /// The snapshot of the saves for `settings`, scanned first if there is none or if it was
    /// taken with other settings (`SaveLibrary`).
    fn snapshot(&self, settings: &ScanSettings) -> Arc<Snapshot>;

    /// Trigger of the last scan, none before the first one (`SaveLibrary`).
    fn last_scan_trigger(&self) -> Option<ScanTrigger>;

    /// Next automatic scan; none if disabled (`ScanScheduler`).
    fn next_scan_at(&self) -> Option<Timestamp>;

    /// Whether the continuous scan is active, the game running (`ScanScheduler`).
    fn is_live_scan(&self) -> bool;

    /// The page `page` of `size` scans (bounded by the history), the most recent first
    /// (`ScanHistory`).
    fn scan_page(&self, page: i32, size: i32) -> RunPage<ScanRecord>;

    /// Whether a copy of the saves is running (`BackupService`).
    fn is_backup_running(&self) -> bool;

    /// The page `page` of `size` copies (bounded by the history), the most recent first
    /// (`BackupHistory`).
    fn backup_page(&self, page: i32, size: i32) -> RunPage<BackupRecord>;

    /// The last copy, none before the first one (`BackupHistory`).
    fn last_backup(&self) -> Option<BackupRecord>;

    /// Next daily copy; none if disabled (`BackupScheduler`).
    fn next_daily_backup_at(&self) -> Option<Timestamp>;

    /// Next copy while the game runs; none if there is none (`BackupScheduler`).
    fn next_game_backup_at(&self) -> Option<Timestamp>;

    /// The git repository that holds `dir`, the detection cached for a while (`GitSync`).
    fn git_repo(&self, dir: &Path) -> GitRepo;

    /// Whether the game is running (the game probe).
    fn is_game_running(&self) -> bool;

    /// Now (the clock).
    fn now(&self) -> Timestamp;

    /// The file of `format` holding the inventory of `snapshot`, or why it could not be
    /// written (`InventoryExport`).
    fn export_inventory<'a>(
        &self,
        snapshot: &'a Snapshot,
        format: ExportFormat,
    ) -> Result<ExportFile<'a>, ExportWriteError>;
}

/// What the routes read, shared by all the requests.
#[derive(Clone)]
pub struct ApiState {
    /// The application.
    pub app: Arc<dyn Application>,
    /// Describer of the items (members of a set): static game data, not a state of the
    /// application.
    pub describer: ItemDescriber<'static>,
}
