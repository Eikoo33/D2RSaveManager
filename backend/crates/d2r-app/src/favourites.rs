//! Favourite item lists, each one named and kept in the data folder through the port
//! `favourites_store`: the lists and the entries they hold (`favourite_list`), and the use cases
//! that create, rename and delete a list, and add or remove an item (`favourites_service`); the
//! lists seen through the last scan, and the entry of an item of the scan (`favourite_items`);
//! the lists as the API answers them (`favourites_view`).

pub mod favourite_items;
pub mod favourite_list;
mod favourites_error_reports;
pub mod favourites_service;
pub mod favourites_store;
pub mod favourites_view;
