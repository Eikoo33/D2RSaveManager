//! The reads of the facade: the settings, the snapshot of the saves, the state of the scans
//! and of the copies, the histories, the game and the export of the inventory.

use std::path::Path;
use std::sync::Arc;

use crate::backup::backup_history::BackupRecord;
use crate::backup::git_sync::GitRepo;
use crate::export::format::ExportFormat;
use crate::export::inventory::ExportFile;
use crate::export::table::ExportWriteError;
use crate::game_process::GameProbe;
use crate::history::history_store::{HistoryPageSize, RunPage};
use crate::inbound::Application;
use crate::scan::library::{ScanSettings, ScanTrigger};
use crate::scan::scan_history::{ScanFilter, ScanRecord};
use crate::scan::snapshot::Snapshot;
use crate::settings::{Settings, VersionedSettings};
use crate::time::clock::Clock;
use crate::time::timestamp::Timestamp;

use super::{AppFacade, Ports, existing_copies_dir};

impl<P: Ports> Application for AppFacade<P> {
    fn versioned_settings(&self) -> VersionedSettings {
        self.settings.versioned()
    }

    fn snapshot(&self, settings: &ScanSettings) -> Arc<Snapshot> {
        self.scans.snapshot(settings)
    }

    fn last_scan_trigger(&self) -> Option<ScanTrigger> {
        self.library.last_trigger()
    }

    fn next_scan_at(&self) -> Option<Timestamp> {
        self.scan_schedule.next_run()
    }

    fn is_live_scan(&self) -> bool {
        self.scan_schedule.is_live()
    }

    fn scan_page(
        &self,
        filter: ScanFilter,
        page: u32,
        size: HistoryPageSize,
    ) -> RunPage<ScanRecord> {
        self.scans.page(filter, page, size)
    }

    /// Running until the copy is in the history: a copy no longer seen running is the
    /// [`Application::last_backup`] read afterwards.
    fn is_backup_running(&self) -> bool {
        self.copies.is_running()
    }

    fn backup_page(&self, page: u32, size: HistoryPageSize) -> RunPage<BackupRecord> {
        self.copies.page(page, size)
    }

    fn last_backup(&self) -> Option<BackupRecord> {
        self.copies.last()
    }

    fn next_daily_backup_at(&self) -> Option<Timestamp> {
        self.copy_schedule.next_daily_at()
    }

    fn next_game_backup_at(&self) -> Option<Timestamp> {
        self.copy_schedule.next_game_at()
    }

    fn backup_dir_exists(&self, settings: &Settings) -> bool {
        existing_copies_dir(&self.saves, settings).is_ok()
    }

    fn git_repo(&self, dir: &Path) -> GitRepo {
        self.git.detect_cached(dir)
    }

    fn is_game_running(&self) -> bool {
        self.game.is_running()
    }

    fn now(&self) -> Timestamp {
        self.clock.now()
    }

    fn export_inventory<'a>(
        &self,
        snapshot: &'a Snapshot,
        format: ExportFormat,
    ) -> Result<ExportFile<'a>, ExportWriteError> {
        self.export.export(snapshot, format)
    }
}
