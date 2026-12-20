//! The data of the fake application: the answer of the export set by the tests.

use d2r_app::data::data_export::DataExportFile;
use d2r_app::data::data_folder::UnreadableDataFile;
use d2r_app::inbound::DataCommands;

use super::FakeApp;

/// The answers of the data of the data folder.
pub(crate) struct FakeData {
    /// What each export answers.
    pub export: Result<DataExportFile, UnreadableDataFile>,
}

impl Default for FakeData {
    /// An export of three bytes.
    fn default() -> Self {
        FakeData {
            export: Ok(DataExportFile {
                name: "d2r-save-manager-data-20260101-000000.zip".to_owned(),
                bytes: b"zip".to_vec(),
            }),
        }
    }
}

impl DataCommands for FakeApp {
    fn export_data(&self) -> Result<DataExportFile, UnreadableDataFile> {
        self.data.export.clone()
    }
}
