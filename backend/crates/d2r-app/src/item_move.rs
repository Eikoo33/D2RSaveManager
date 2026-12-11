//! Moving items between save files: the identifiers of the API (`item_id`), the use case and
//! its preview (`move_service`), and the rewrite of the files, all or nothing, after a safety
//! copy of each one (`save_rewrite`).

pub mod item_id;
pub mod move_service;
pub mod save_rewrite;
