//! DTOs that the API does not serve as the application models them, in the shape of the API
//! contract: one module per domain, the fields of each declared in the order they
//! are written.

mod archive;
mod history;
mod of_snapshot;
mod saves;
mod state;

pub use archive::Moved;
pub use history::{BackupRunRow, ScanRun};
pub use of_snapshot::{CharacterDetailBody, Characters, Folders, OwnerItems, Stashes};
pub use state::{BackupOverview, SettingsView, Status};
