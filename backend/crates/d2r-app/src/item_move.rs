//! Moving items between save files: the identifiers of the API (`item_id`), a move as the API
//! asks it (`move_request`), the use case and its preview (`move_service`), the saves and their
//! items as the API names them (`save_items`), the rewrite of the files, all or nothing, after
//! a safety copy of each one (`save_rewrite`), and the buffer of the items to move, kept in the
//! data folder (`buffer`, through the port `buffer_store`).

pub mod buffer;
pub mod buffer_store;
pub mod item_id;
pub mod move_request;
pub mod move_service;
pub(crate) mod save_items;
pub mod save_rewrite;
