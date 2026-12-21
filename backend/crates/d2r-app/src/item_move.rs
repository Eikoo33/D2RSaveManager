//! Moving items between save files: the identifiers of the API (`item_id`, and `item_key`, which
//! names an item by its game identifier), a move as the API asks it (`move_request`), the use case
//! and its preview (`move_service`), its log lines and those of the buffer (`move_log`), the
//! saves and their items as the API names them (`save_items`), the rewrite of the files, all or
//! nothing, after a safety copy of each one (`save_rewrite`), and the buffer of the items to
//! move, kept in the data folder (`buffer`, through the port `buffer_store`), its references
//! named by the API (`reference_key`). The answers of the API: a move and its preview
//! (`move_answer`), the buffer (`buffer_view`).

pub mod buffer;
pub mod buffer_store;
pub mod buffer_view;
pub mod item_id;
pub mod item_key;
pub mod move_answer;
pub(crate) mod move_log;
pub mod move_request;
pub mod move_service;
pub mod reference_key;
pub(crate) mod save_items;
pub mod save_rewrite;
