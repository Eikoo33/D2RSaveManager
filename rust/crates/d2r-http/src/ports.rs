//! What the routes read, as traits: the router receives them in its state ([`ApiState`]), so
//! that it is tested with hand-written fakes. Each port matches a service of `d2r-app`
//! (`AppSettings`, `SaveLibrary`, `ScanScheduler`, `ScanHistory`, `BackupService`,
//! `BackupHistory`, `BackupScheduler`, `GitSync`), whose adapter is wired by the assembly.

use std::path::Path;
use std::sync::Arc;

use d2r_app::backup_history::BackupRecord;
use d2r_app::clock::Clock;
use d2r_app::game_process::GameProbe;
use d2r_app::git_sync::GitRepo;
use d2r_app::history_store::RunPage;
use d2r_app::library::{ScanSettings, ScanTrigger};
use d2r_app::scan_history::ScanRecord;
use d2r_app::settings::Settings;
use d2r_app::snapshot::Snapshot;
use d2r_core::describe::item_describer::ItemDescriber;

/// The current settings (`AppSettings`).
pub trait SettingsSource: Send + Sync {
    /// Values of the settings.
    fn current(&self) -> Settings;
}

/// The snapshot of the saves (`SaveLibrary`).
pub trait SnapshotSource: Send + Sync {
    /// The snapshot for `settings`, scanned first if there is none or if it was taken with
    /// other settings.
    fn current(&self, settings: &ScanSettings) -> Arc<Snapshot>;

    /// Trigger of the last scan, none before the first one.
    fn last_trigger(&self) -> Option<ScanTrigger>;
}

/// The automatic scans (`ScanScheduler`).
pub trait ScanSchedule: Send + Sync {
    /// Next automatic scan, in milliseconds since 1970; none if disabled.
    fn next_run(&self) -> Option<i64>;

    /// Whether the continuous scan is active (the game runs).
    fn is_live(&self) -> bool;
}

/// The history of the scans (`ScanHistory`).
pub trait ScanRuns: Send + Sync {
    /// The page `page` of `size` scans (bounded by the history), the most recent first.
    fn page(&self, page: i32, size: i32) -> RunPage<ScanRecord>;
}

/// The copies of the saves (`BackupService`).
pub trait BackupState: Send + Sync {
    /// Whether a copy is running.
    fn is_running(&self) -> bool;
}

/// The history of the copies (`BackupHistory`).
pub trait BackupRuns: Send + Sync {
    /// The page `page` of `size` copies (bounded by the history), the most recent first.
    fn page(&self, page: i32, size: i32) -> RunPage<BackupRecord>;

    /// The last copy, none before the first one.
    fn last(&self) -> Option<BackupRecord>;
}

/// The automatic copies (`BackupScheduler`).
pub trait BackupSchedule: Send + Sync {
    /// Next daily copy, in milliseconds since 1970; none if disabled.
    fn next_daily_at(&self) -> Option<i64>;

    /// Next copy while the game runs, in milliseconds since 1970; none if there is none.
    fn next_game_at(&self) -> Option<i64>;
}

/// The git repository of the saves (`GitSync`).
pub trait GitRepoSource: Send + Sync {
    /// The repository that holds `dir`, the detection cached for a while.
    fn detect_cached(&self, dir: &Path) -> GitRepo;
}

/// The ports of the routes, shared by all the requests.
#[derive(Clone)]
pub struct ApiState {
    /// Settings.
    pub settings: Arc<dyn SettingsSource>,
    /// Snapshot of the saves.
    pub library: Arc<dyn SnapshotSource>,
    /// Describer of the items (members of a set).
    pub describer: ItemDescriber<'static>,
    /// Whether the game is running.
    pub game: Arc<dyn GameProbe + Send + Sync>,
    /// Automatic scans.
    pub scan_schedule: Arc<dyn ScanSchedule>,
    /// History of the scans.
    pub scan_runs: Arc<dyn ScanRuns>,
    /// Copies of the saves.
    pub backup_state: Arc<dyn BackupState>,
    /// History of the copies.
    pub backup_runs: Arc<dyn BackupRuns>,
    /// Automatic copies.
    pub backup_schedule: Arc<dyn BackupSchedule>,
    /// git repository of the saves.
    pub git: Arc<dyn GitRepoSource>,
    /// Clock of the errors that Spring handled itself (`timestamp`).
    pub clock: Arc<dyn Clock + Send + Sync>,
}
