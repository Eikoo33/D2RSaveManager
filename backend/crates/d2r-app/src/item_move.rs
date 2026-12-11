//! Moving items between save files: the rewrite of the files, all or nothing, after a safety
//! copy of each one (`save_rewrite`), and the buffer of the items to move, kept in the data
//! folder (`buffer`, through the port `buffer_store`).

pub mod buffer;
pub mod buffer_store;
pub mod save_rewrite;
