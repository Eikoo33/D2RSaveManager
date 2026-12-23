//! Test support: hand-written fakes of the ports, a capture of the logs and a bounded wait.
//! Compiled for the tests of this crate and, through the `testing` feature (enabled by their
//! dev-dependency on this crate), for the tests of the crates that depend on it; never in the
//! delivered binary.

pub mod backup_target;
pub mod bounded_wait;
pub mod clock;
pub mod collection_store;
pub mod data_folder;
pub mod dated_collection_store;
pub mod disk;
pub mod favourites_store;
pub mod folder_opener;
pub mod history_store;
pub mod log_capture;
pub mod log_files;
pub mod log_levels;
pub mod move_buffer_store;
pub mod save_rewriter;
pub mod save_store;
pub mod settings_store;
pub mod table_writer;
pub mod trash;
