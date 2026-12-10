//! DTOs that the API does not serve as the application models them, in the shape the Java
//! server served them: one module per domain, the fields of each declared in the order they
//! are written.

mod archive;
mod history;
mod saves;
mod state;

pub use archive::Moved;
pub use history::{BackupRunRow, ScanRun};
pub use saves::{CharacterDetailView, CharacterView, StashView};
pub use state::{BackupOverview, SettingsView, Status};
