//! Use cases (scan, list, search, archive, back up, configure) and the ports (traits) they
//! need: `SaveStore`, `HistoryStore` (histories of the scans and of the copies, in files),
//! `GameProcess`, `Clock`, `GitClient`, `SettingsStore`, `BackupTarget`. Also holds the typed
//! business errors and their messages; their presentation (HTTP status, API DTOs, JSON dates)
//! belongs to `d2r-http`.

pub mod archive;
pub mod backup;
pub mod backup_history;
pub mod backup_scheduler;
pub(crate) mod cached_read;
pub mod character_scan;
pub mod clock;
pub mod error_messages;
#[cfg(test)]
mod fake_clock;
#[cfg(test)]
mod fake_disk;
#[cfg(test)]
mod fake_history_store;
#[cfg(test)]
mod fake_settings_store;
#[cfg(test)]
mod fake_store;
pub mod game_process;
pub mod git_sync;
pub mod history_store;
pub mod item_search;
pub mod java_text;
pub mod library;
pub mod local_time;
#[cfg(any(test, feature = "log-capture"))]
pub mod log_capture;
pub mod models;
pub mod parse_cache;
pub mod read_queries;
pub mod save_files;
pub mod save_store;
pub mod scan;
pub mod scan_history;
pub mod scan_scheduler;
pub mod search_index;
pub mod settings;
pub mod settings_store;
pub mod snapshot;
pub mod stash_scan;
