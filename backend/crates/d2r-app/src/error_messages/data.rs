//! Messages of the refusals of the export of the data, each with its code. The technical
//! details (reason of a failed read) stay in the logs.

use d2r_core::language::Language;
use d2r_core::translations::text_with;

use super::{ErrorCode, ErrorReport, ToErrorReport, error};
use crate::data::data_folder::UnreadableDataFile;

impl ToErrorReport for UnreadableDataFile {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        error(
            ErrorCode::DataExportFailed,
            text_with(language, "error.data.exportFailed", &[("path", &self.path)]),
        )
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::language::Language::{En, Fr};

    use super::super::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::data::data_folder::UnreadableDataFile;

    #[test]
    fn a_file_that_cannot_be_read_fails_the_export_with_its_own_code_and_its_path() {
        let unreadable = UnreadableDataFile {
            path: "history/scans.json".to_owned(),
            reason: "access denied".to_owned(),
        };
        assert_eq!(
            [En, Fr].map(|language| unreadable.to_error_report(language)),
            [
                "The data could not be exported: the file history/scans.json could not be read.",
                "Les données n'ont pas pu être exportées : le fichier history/scans.json n'a pas \
                 pu être lu.",
            ]
            .map(|message| ErrorReport {
                code: ErrorCode::DataExportFailed,
                message: message.to_owned(),
            })
        );
    }
}
