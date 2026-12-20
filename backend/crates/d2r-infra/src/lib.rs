//! Outbound adapters, implementing the ports of `d2r-app`: file system (atomic move,
//! temporary file then rename), history files, `git` process, `D2R.exe` detection, system
//! clock and time zone, `settings.json`, the file of the move buffer, the files of the
//! collections, the data folder as a whole and the zip of its export, the log file rolled by
//! size and its files read back, the `.xlsx` writer of the export, and the Recycle Bin.

pub mod csv_zip_writer;
pub mod data_folder;
pub mod fs_backup_target;
pub mod fs_save_store;
pub mod game_probe;
pub mod git_process;
pub mod json_collection_store;
pub mod json_favourites_store;
mod json_file;
pub mod json_history_store;
pub mod json_move_buffer_store;
pub mod json_settings_store;
pub mod log_folder;
pub mod recycle_bin;
pub mod rolling_file;
pub mod system_clock;
mod versioned_json;
pub mod xlsx_writer;
