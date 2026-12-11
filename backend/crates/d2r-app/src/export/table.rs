//! Port to the writers of the export formats: the sheets, as text ready to write, become the
//! bytes of a file (CSV files in a zip, `.xlsx`); one adapter per format lives in `d2r-infra`.

/// A sheet of the export, as text ready to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportTable {
    /// Label of the sheet, in the interface language (name of the `.xlsx` tab, of the CSV file).
    pub name: String,
    /// Column headers, in the interface language.
    pub headers: Vec<String>,
    /// Rows, one cell per header.
    pub rows: Vec<Vec<String>>,
}

/// A file of the export that could not be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportWriteError {
    /// Reason given by the writing library, for the logs.
    pub reason: String,
}

/// Port to the writer of one export format.
pub trait TableWriter {
    /// Bytes of the file holding `tables`, in their order.
    fn write(&self, tables: &[ExportTable]) -> Result<Vec<u8>, ExportWriteError>;
}
