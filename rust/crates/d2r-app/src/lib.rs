//! Use cases (scan, list, search, archive, back up, configure) and the ports (traits) they
//! need: `SaveStore`, `ScanRepository`, `ParseCacheStore`, `GameProcess`, `Clock`,
//! `GitClient`, `SettingsStore`, `BackupTarget`. Also holds the API DTOs and the typed
//! business errors.

pub mod character_scan;
#[cfg(test)]
mod fake_store;
pub mod models;
pub mod save_files;
pub mod save_store;
pub mod scan;
pub mod stash_scan;
