//! The inbound ports of the application: what its inbound adapters read and command, one trait
//! per adapter (interface segregation): [`Application`] and its commands ([`ArchiveCommands`],
//! [`SettingsCommands`], [`BackupCommands`], [`MoveCommands`] for the item move,
//! [`BufferCommands`] for its buffer, [`RestoreCommands`] for the dated backups and the restore
//! of their characters, [`FavouritesCommands`] for the favourite lists,
//! [`CollectionCommands`] for the collections, [`DataCommands`] for the export of the data,
//! [`LogCommands`] for the logs) for the routes of
//! `d2r-http`, [`Jobs`] for the timers and [`TrayFacade`] for the icon of the notification
//! area. The adapters depend on these traits only, so that they are tested with hand-written
//! fakes. They are implemented by the application facade ([`crate::facade::AppFacade`]).

use std::path::Path;
use std::sync::Arc;

use crate::backup::backup_history::BackupRecord;
use crate::backup::git_sync::GitRepo;
use crate::export::format::ExportFormat;
use crate::export::inventory::ExportFile;
use crate::export::table::ExportWriteError;
use crate::history::history_store::{HistoryPageSize, RunPage};
use crate::scan::library::{ScanSettings, ScanTrigger};
use crate::scan::scan_history::{ScanFilter, ScanRecord};
use crate::scan::snapshot::Snapshot;
use crate::settings::{Settings, VersionedSettings};
use crate::time::timestamp::Timestamp;

mod archive_commands;
mod backup_commands;
mod buffer_commands;
mod collection_commands;
mod data_commands;
mod favourites_commands;
mod jobs;
mod log_commands;
mod move_commands;
mod restore_commands;
mod settings_commands;
mod tray;
pub use archive_commands::ArchiveCommands;
pub use backup_commands::BackupCommands;
pub use buffer_commands::BufferCommands;
pub use collection_commands::CollectionCommands;
pub use data_commands::DataCommands;
pub use favourites_commands::FavouritesCommands;
pub use jobs::{Job, Jobs};
pub use log_commands::LogCommands;
pub use move_commands::MoveCommands;
pub use restore_commands::RestoreCommands;
pub use settings_commands::SettingsCommands;
pub use tray::{LastCopy, TrayFacade};

/// The application, as the routes read it: elementary reads, and the commands of the writes
/// through the traits it requires; the bodies of the routes are built by the router.
pub trait Application:
    ArchiveCommands
    + SettingsCommands
    + BackupCommands
    + MoveCommands
    + BufferCommands
    + RestoreCommands
    + FavouritesCommands
    + CollectionCommands
    + DataCommands
    + LogCommands
    + Send
    + Sync
{
    /// Values of the settings and their version, read together (`AppSettings`).
    fn versioned_settings(&self) -> VersionedSettings;

    /// Values of the settings (`AppSettings`).
    fn settings(&self) -> Settings {
        self.versioned_settings().settings
    }

    /// The snapshot of the saves for `settings`, scanned first if there is none or if it was
    /// taken with other settings (`SaveLibrary`).
    fn snapshot(&self, settings: &ScanSettings) -> Arc<Snapshot>;

    /// Trigger of the last scan, none before the first one (`SaveLibrary`).
    fn last_scan_trigger(&self) -> Option<ScanTrigger>;

    /// Next automatic scan; none if disabled (`ScanScheduler`).
    fn next_scan_at(&self) -> Option<Timestamp>;

    /// Whether the continuous scan is active, the game running (`ScanScheduler`).
    fn is_live_scan(&self) -> bool;

    /// The page `page` of `size` scans among those `filter` shows, the most recent first; a
    /// page beyond the last one is empty (`ScanHistory`).
    fn scan_page(
        &self,
        filter: ScanFilter,
        page: u32,
        size: HistoryPageSize,
    ) -> RunPage<ScanRecord>;

    /// Whether a copy of the saves is running or being recorded (`RecordedBackups`).
    fn is_backup_running(&self) -> bool;

    /// The page `page` of `size` copies, the most recent first; a page beyond the last one is
    /// empty (`BackupHistory`).
    fn backup_page(&self, page: u32, size: HistoryPageSize) -> RunPage<BackupRecord>;

    /// The last copy, none before the first one (`BackupHistory`).
    fn last_backup(&self) -> Option<BackupRecord>;

    /// Next daily copy; none if disabled (`BackupScheduler`).
    fn next_daily_backup_at(&self) -> Option<Timestamp>;

    /// Next copy while the game runs; none if there is none (`BackupScheduler`).
    fn next_game_backup_at(&self) -> Option<Timestamp>;

    /// Whether the folder of the copies of `settings` is set and exists.
    fn backup_dir_exists(&self, settings: &Settings) -> bool;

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
