//! The data of the application kept in its data folder (the settings, the collections, the
//! favourite lists and the histories), exported as a zip (`data_export`) and imported back
//! (`data_import`) through the port to the data folder (`data_folder`). The API DTOs of the import
//! are in `data_dto`.

pub mod data_dto;
mod data_error_reports;
pub mod data_export;
pub mod data_folder;
pub mod data_import;
