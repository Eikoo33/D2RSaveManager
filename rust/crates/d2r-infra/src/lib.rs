//! Outbound adapters, implementing the ports of `d2r-app`: file system (atomic move,
//! temporary file then rename), history files, `git` process, `D2R.exe` detection, system
//! clock and time zone, and `settings.json`.

pub mod fs_backup_target;
pub mod fs_save_store;
pub mod game_probe;
pub mod git_process;
pub mod json_history_store;
pub mod json_settings_store;
pub mod system_clock;
#[cfg(test)]
mod temp_dir;
