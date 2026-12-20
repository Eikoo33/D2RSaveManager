//! The commands of the data of the data folder: `GET /api/data/export`.

use crate::data::data_export::DataExportFile;
use crate::data::data_folder::UnreadableDataFile;

/// The data of the data folder, as the routes command it.
pub trait DataCommands {
    /// The zip of the settings, the collections, the favourite lists and the histories of the
    /// data folder; the first file that cannot be read fails it (`export_data` of
    /// `d2r_app::data::data_export`).
    fn export_data(&self) -> Result<DataExportFile, UnreadableDataFile>;
}
