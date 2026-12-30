//! The collection of the items found (Backlog task TASK-25), one per game mode, kept in the
//! data folder through the port `collection_store`. Its parts:
//!
//! - `mode_collection`: the finds of a mode and the rules that record them;
//! - `rune_counts`: the number of each rune the saves hold, and what its rise means (picked up,
//!   or made in the Horadric Cube);
//! - `collection_service`: the use cases. They start the global collection of a mode by the
//!   take-over of what exists, record the finds of each scan, and count and clear the novelties;
//! - `collection_view`: the view of a collection for the Collection tab;
//! - `catalogue_search`: the entries of the catalogue found by name, owned or not, each with its
//!   number of copies and its state in the collection;
//! - `catalogue_dto`: the API DTOs of this search;
//! - `collection_dto`: the API DTOs of the Collection tab, of the backup of a collection and of
//!   its restore;
//! - `reference_item`: the description of a unique or set item from the game tables alone, whether
//!   the saves hold it or not;
//! - `copy_store`: the port to the copies of the collections that the backups make;
//! - `dated_collection` (Backlog task TASK-86): a collection that counts only what is found
//!   after its start, and becomes a trophy once complete;
//! - `trophy`: a dated collection complete at 100 %, kept read-only;
//! - `dated_service`: the use cases of the dated collections: start, record at each scan,
//!   trophy, deletion, and what the Collection tab reads of them;
//! - `dated_collections_dto`: the API DTOs of the dated collections and of the trophies;
//! - `dated_store`: the port to the dated collections and the trophies of the data folder;
//! - `start_snapshot`: what the saves of a mode held when a dated collection started;

pub mod backup_copies;
pub mod catalogue_dto;
pub(crate) mod catalogue_search;
pub mod collection_dto;
mod collection_error_reports;
pub mod collection_service;
pub mod collection_store;
pub(crate) mod collection_view;
pub mod copy_store;
mod dated_blocked_error_reports;
pub mod dated_collection;
pub mod dated_collections_dto;
pub mod dated_restore;
pub mod dated_service;
pub mod dated_store;
pub mod mode_collection;
pub mod reference_item;
pub mod rune_counts;
pub mod start_snapshot;
pub mod trophy;
