//! The commands of the data of the data folder: `GET /api/data/export`,
//! `POST /api/data/import/inspect` and `POST /api/data/import`.

use crate::collection::dated_restore::DatedChoice;
use crate::data::data_dto::{DataImportInspection, DataImportResult};
use crate::data::data_export::DataExportFile;
use crate::data::data_folder::UnreadableDataFile;
use crate::data::data_import::DataImportError;

/// The data of the data folder, as the routes command it.
pub trait DataCommands {
    /// The zip of the settings, the collections, the favourite lists, the histories and the logs
    /// of the overlay of the data folder. A log of the overlay that cannot be read is left out;
    /// the first other file that cannot be read fails it (`export_data` of
    /// `d2r_app::data::data_export`).
    fn export_data(&self) -> Result<DataExportFile, UnreadableDataFile>;

    /// What the zip of an export `zip` holds, compared with the data folder; nothing is
    /// written. Refused when it is not an export or a file of it cannot be read.
    fn inspect_data_import(&self, zip: &[u8]) -> Result<DataImportInspection, DataImportError>;

    /// Imports the zip of an export `zip`: checked whole, then each of its files written over
    /// the one of the data folder, then the settings, the histories and the collections it
    /// held read again. A dated collection of the zip is put back, kept or replaced as the
    /// user chose (`dated`) when another one is in progress. Refused while a backup, another
    /// import or a restore of the collection runs, and without a choice when one is needed.
    fn import_data(
        &self,
        zip: &[u8],
        dated: Option<DatedChoice>,
    ) -> Result<DataImportResult, DataImportError>;
}
