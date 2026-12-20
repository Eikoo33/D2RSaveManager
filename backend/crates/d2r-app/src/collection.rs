//! The collection of the items found (Backlog task TASK-25), one per game mode, kept in the
//! data folder through the port `collection_store`: the finds of a mode and the rules that
//! record them (`mode_collection`), the number of each rune the saves hold and what its rise
//! means, picked up or made in the Horadric Cube (`rune_counts`), and the use cases (`collection_service`): start the
//! global collection of a mode by the take-over of what exists, record the finds of each scan,
//! count and clear the novelties; the view of a collection for the Collection tab
//! (`collection_view`); and the port to the copies of the collections that the backups make
//! (`copy_store`).

pub mod backup_copies;
pub mod collection_service;
pub mod collection_store;
pub(crate) mod collection_view;
pub mod copy_store;
pub mod mode_collection;
pub mod rune_counts;
