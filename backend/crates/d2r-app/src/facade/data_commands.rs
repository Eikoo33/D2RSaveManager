//! The data commands of the facade: the data folder exported, a zip of the data inspected
//! and imported, one import at a time.

use std::sync::PoisonError;
use std::sync::atomic::{AtomicBool, Ordering};

use d2r_core::game_mode::GameMode;

use crate::collection::collection_dto::DatedOutcome;
use crate::collection::dated_restore::DatedChoice;
use crate::data::data_dto::{DataImportInspection, DataImportResult};
use crate::data::data_export::{DataExportFile, export_data};
use crate::data::data_folder::{DataFile, UnreadableDataFile};
use crate::data::data_import::{
    CheckedImport, DataImport, DataImportError, refused, refused_while_running,
};
use crate::exclusive_work::ExclusiveWork;
use crate::inbound::DataCommands;
use crate::scan::library::{ScanSettings, ScanTrigger};
use crate::scan::scan_scheduler::follow_settings;

use super::{AppFacade, Ports};

/// An import of the data running: its flag, cleared when it ends, even by a panic.
struct Importing<'a>(&'a AtomicBool);

impl Drop for Importing<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl<P: Ports> AppFacade<P> {
    /// The import of the data, over the data folder and the files of the collections.
    fn data_import(&self) -> DataImport<'_> {
        DataImport {
            folder: &self.data,
            collections: &*self.collections.store,
            clock: &self.clock,
            data_dir: &self.data_dir,
        }
    }

    /// What `work` returns, run while no scan runs nor records when `import` holds the history
    /// of the scans, which is then read again; run at once otherwise.
    fn replacing_scan_history<T>(&self, import: &CheckedImport, work: impl FnOnce() -> T) -> T {
        if import.holds(&DataFile::ScanHistory) {
            self.scans.replacing_history(work)
        } else {
            work()
        }
    }
}

/// Whether the import that ended with `written` wrote or deleted the dated collection of `mode`.
fn dated_written(written: &Result<DataImportResult, DataImportError>, mode: GameMode) -> bool {
    match written {
        Ok(result) => result
            .dated_collections
            .iter()
            .filter(|dated| dated.mode == mode)
            .any(|dated| {
                dated.won_as_trophy
                    || matches!(dated.dated, DatedOutcome::Restored | DatedOutcome::Replaced)
            }),
        Err(DataImportError::WriteFailed {
            written,
            deleted_dated,
            ..
        }) => {
            written.contains(&DataFile::DatedCollection(mode).path())
                || deleted_dated.contains(&mode)
        }
        Err(_) => false,
    }
}

impl<P: Ports> DataCommands for AppFacade<P> {
    fn export_data(&self) -> Result<DataExportFile, UnreadableDataFile> {
        export_data(&self.data, &self.clock)
    }

    fn inspect_data_import(&self, zip: &[u8]) -> Result<DataImportInspection, DataImportError> {
        self.data_import().inspect(zip)
    }

    /// One import at a time, checked before any other lock; then, while no copy, deletion of a
    /// backup nor restore of the collection runs (refused, naming what runs; a copy asked
    /// meanwhile waits), under the locks of the writers of what the zip holds: the
    /// recording of the scans for their history, the lock of the favourite lists, the
    /// collections known in memory, the lock of the settings. What the zip held is read again
    /// under those locks, even after a write that failed: the memory follows the disk. The
    /// saves are then scanned (`Change`), so that the collections imported are completed at
    /// once by what the saves hold.
    fn import_data(
        &self,
        zip: &[u8],
        dated: Option<DatedChoice>,
    ) -> Result<DataImportResult, DataImportError> {
        if self.importing.swap(true, Ordering::SeqCst) {
            return Err(refused(DataImportError::ImportRunning));
        }
        let _importing = Importing(&self.importing);
        let use_case = self.data_import();
        let import = use_case.check(zip)?;
        let previous = self.settings.current();
        let written = self
            .copies
            .unless_running(ExclusiveWork::DataImport, || {
                let written = self.replacing_scan_history(&import, || {
                    let _favourites = self
                        .favourites_writing
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                    let mut known = self
                        .collections
                        .known
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                    let written = if import.holds(&DataFile::Settings) {
                        self.settings
                            .reloaded_after(|| use_case.write(&import, dated))
                    } else {
                        use_case.write(&import, dated)
                    };
                    for mode in import.collection_modes() {
                        known.forget(mode);
                    }
                    for mode in GameMode::ALL {
                        if dated_written(&written, mode) {
                            known.forget_dated(mode);
                        }
                    }
                    written
                });
                if import.holds(&DataFile::BackupHistory) {
                    self.copies.reload_history();
                }
                written
            })
            .map_err(refused_while_running)?;
        if let Err(DataImportError::DatedChoiceRequired { .. }) = written {
            // refused before any write: nothing to read again nor to scan
            return written;
        }
        let current = self.settings.current();
        if import.holds(&DataFile::Settings) {
            follow_settings(&self.scan_schedule, &previous, &current);
            self.copy_schedule.reschedule_daily();
        }
        // even after a write that failed: what was written is completed by the saves
        self.scans
            .refresh(&ScanSettings::of(&current), ScanTrigger::Change);
        written
    }
}
