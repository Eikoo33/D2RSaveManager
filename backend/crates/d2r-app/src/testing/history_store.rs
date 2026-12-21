//! Hand-written history store for the tests: the histories held in memory, unreadable or
//! unwritable on demand.

use std::io;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::history::backup_history::BackupHistoryData;
use crate::history::history_store::HistoryStore;
use crate::history::scan_history::ScanHistoryData;

/// What runs once, at the next write of the history of the copies.
type SaveHook = Box<dyn FnOnce() + Send>;

/// What the fake store holds.
#[derive(Default)]
struct State {
    scans: Option<ScanHistoryData>,
    backups: Option<BackupHistoryData>,
    unreadable: Option<String>,
    unwritable: bool,
    before_backup_save: Option<SaveHook>,
}

/// Histories in memory; its clones share them.
#[derive(Clone, Default)]
pub struct FakeHistoryStore(Arc<Mutex<State>>);

impl FakeHistoryStore {
    /// A store holding the history of the scans `scans`.
    pub fn with_scans(self, scans: ScanHistoryData) -> Self {
        self.state().scans = Some(scans);
        self
    }

    /// A store holding the history of the copies `backups`.
    pub fn with_backups(self, backups: BackupHistoryData) -> Self {
        self.state().backups = Some(backups);
        self
    }

    /// A store whose files cannot be read, for `reason`.
    pub fn unreadable(self, reason: &str) -> Self {
        self.state().unreadable = Some(reason.to_owned());
        self
    }

    /// A store whose files cannot be written.
    pub fn unwritable(self) -> Self {
        self.state().unwritable = true;
        self
    }

    /// Runs `hook` once, at the start of the next write of the history of the copies,
    /// outside of the lock of the store.
    pub fn before_next_backup_save(&self, hook: impl FnOnce() + Send + 'static) {
        self.state().before_backup_save = Some(Box::new(hook));
    }

    /// The history of the scans last written, none before.
    pub fn scans(&self) -> Option<ScanHistoryData> {
        self.state().scans.clone()
    }

    /// The history of the copies last written, none before.
    pub fn backups(&self) -> Option<BackupHistoryData> {
        self.state().backups.clone()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("history store")
    }

    /// Error of a refused write.
    fn refused(&self) -> io::Result<()> {
        if self.state().unwritable {
            Err(io::Error::other("disk full"))
        } else {
            Ok(())
        }
    }
}

impl HistoryStore<ScanHistoryData> for FakeHistoryStore {
    fn load(&self) -> Result<Option<ScanHistoryData>, String> {
        let state = self.state();
        match &state.unreadable {
            Some(reason) => Err(reason.clone()),
            None => Ok(state.scans.clone()),
        }
    }

    fn save(&self, history: &ScanHistoryData) -> io::Result<()> {
        self.refused()?;
        self.state().scans = Some(history.clone());
        Ok(())
    }
}

impl HistoryStore<BackupHistoryData> for FakeHistoryStore {
    fn load(&self) -> Result<Option<BackupHistoryData>, String> {
        let state = self.state();
        match &state.unreadable {
            Some(reason) => Err(reason.clone()),
            None => Ok(state.backups.clone()),
        }
    }

    fn save(&self, history: &BackupHistoryData) -> io::Result<()> {
        let hook = self.state().before_backup_save.take();
        if let Some(hook) = hook {
            hook();
        }
        self.refused()?;
        self.state().backups = Some(history.clone());
        Ok(())
    }
}
