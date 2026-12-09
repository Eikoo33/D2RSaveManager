//! Outbound adapters, implementing the ports of `d2r-app`: file system (atomic move,
//! temporary file then rename), database, disk cache, `git` process, `D2R.exe` detection,
//! system clock and `settings.json`.

pub mod fs_save_store;
pub mod system_clock;
#[cfg(test)]
mod temp_dir;
