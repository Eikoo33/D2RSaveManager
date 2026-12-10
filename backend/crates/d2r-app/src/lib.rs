//! Use cases (scan, list, search, archive, back up, configure) and the ports (traits) they
//! need: `SaveStore`, `HistoryStore` (histories of the scans and of the copies, in files),
//! `GameProcess`, `Clock`, `GitClient`, `SettingsStore`, `BackupTarget`. Also holds the typed
//! business errors and their messages; their presentation (HTTP status, API DTOs, JSON dates)
//! belongs to `d2r-http`.

pub mod archive;
pub mod backup;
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
pub mod history;
pub mod java_text;
#[cfg(any(test, feature = "log-capture"))]
pub mod log_capture;
pub mod models;
pub mod save_store;
pub mod scan;
pub mod settings;
pub mod time;
