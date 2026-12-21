//! Moving items between save files: a move as the API asks it (`move_request`), the use case
//! and its preview (`move_service`), its log lines and those of the buffer (`move_log`), the
//! saves as the API names them and whether an item can be moved (`save_items`), the rewrite of
//! the files, all or nothing, after a safety copy of each one (`save_rewrite`), and the buffer of
//! the items to move, kept in the data folder (`buffer`, through the port `buffer_store`), its
//! references named by the API (`reference_key`). The answers of the API: a move and its preview
//! (`move_answer`), the buffer (`buffer_view`). The identifiers of the API and the numbering of
//! the items are in `scan` (`item_id`, `item_key`, `numbered_items`).

pub mod buffer;
mod buffer_error_reports;
pub mod buffer_store;
pub mod buffer_view;
pub mod move_answer;
mod move_error_reports;
pub(crate) mod move_log;
pub mod move_request;
pub mod move_service;
pub mod reference_key;
pub(crate) mod save_items;
pub mod save_rewrite;
