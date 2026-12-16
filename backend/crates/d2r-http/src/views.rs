//! DTOs that the API does not serve as the application models them, in the shape of the API
//! contract: one module per domain, the fields of each declared in the order they
//! are written.

mod archive;
mod history;
mod of_snapshot;
mod saves;
mod state;

pub(crate) use archive::Moved;
pub(crate) use history::{BackupRunRow, ScanRun};
pub(crate) use of_snapshot::{
    BackupCharacters, CharacterDetailBody, Characters, Folders, StashDetailBody, Stashes,
};
pub(crate) use state::{BackupOverview, SettingsView, Status};
