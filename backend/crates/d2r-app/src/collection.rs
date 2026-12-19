//! The collection of the items found (Backlog task TASK-25), one per game mode, kept in the
//! data folder through the port `collection_store`: the finds of a mode and the rules that
//! record them (`mode_collection`), and the use case that starts the collection of a mode, new
//! or taken over from what exists (`collection_service`).

pub mod collection_service;
pub mod collection_store;
pub mod mode_collection;
