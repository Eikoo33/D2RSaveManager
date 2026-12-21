//! The data of the fake application: the answers of the export and of the import set by the
//! tests, and the zips the import received.

use std::sync::Mutex;

use d2r_app::collection::dated_restore::DatedChoice;
use d2r_app::data::data_dto::{DataImportInspection, DataImportResult};
use d2r_app::data::data_export::DataExportFile;
use d2r_app::data::data_folder::UnreadableDataFile;
use d2r_app::data::data_import::DataImportError;
use d2r_app::inbound::DataCommands;
use d2r_app::time::timestamp::Timestamp;

use super::FakeApp;

/// The answers of the data of the data folder.
pub(crate) struct FakeData {
    /// What each export answers.
    pub export: Result<DataExportFile, UnreadableDataFile>,
    /// What each inspection of an import answers.
    pub inspection: Result<DataImportInspection, DataImportError>,
    /// What each import answers.
    pub import: Result<DataImportResult, DataImportError>,
    /// The zips received by the inspections and the imports, in order.
    pub received: Mutex<Vec<Vec<u8>>>,
    /// The choices of the dated collection received by the imports, in order.
    pub choices: Mutex<Vec<Option<DatedChoice>>>,
}

impl Default for FakeData {
    /// An export of three bytes, an inspection of an empty export, an import of nothing.
    fn default() -> Self {
        FakeData {
            export: Ok(DataExportFile {
                name: "d2r-save-manager-data-20260101-000000.zip".to_owned(),
                bytes: b"zip".to_vec(),
            }),
            inspection: Ok(DataImportInspection {
                exported_at: Timestamp::from_millis(0),
                application_version: "1.7.0".to_owned(),
                settings: false,
                collections: Vec::new(),
                favourite_lists: Vec::new(),
                histories: Vec::new(),
                dated_collections: Vec::new(),
                trophies: Vec::new(),
            }),
            import: Ok(DataImportResult {
                settings: false,
                collections: 0,
                favourite_lists: 0,
                histories: 0,
                dated_collections: Vec::new(),
                trophies: Vec::new(),
            }),
            received: Mutex::default(),
            choices: Mutex::default(),
        }
    }
}

impl FakeData {
    /// Keeps `zip`, received.
    fn receive(&self, zip: &[u8]) {
        self.received.lock().expect("received").push(zip.to_vec());
    }
}

impl DataCommands for FakeApp {
    fn export_data(&self) -> Result<DataExportFile, UnreadableDataFile> {
        self.data.export.clone()
    }

    fn inspect_data_import(&self, zip: &[u8]) -> Result<DataImportInspection, DataImportError> {
        self.data.receive(zip);
        self.data.inspection.clone()
    }

    fn import_data(
        &self,
        zip: &[u8],
        dated: Option<DatedChoice>,
    ) -> Result<DataImportResult, DataImportError> {
        self.data.receive(zip);
        self.data.choices.lock().expect("choices").push(dated);
        self.data.import.clone()
    }
}
