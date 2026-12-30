//! Message of an export file that could not be written, with the code `IO_ERROR`.

use d2r_core::translations::text_with;
use d2r_game_data::language::Language;

use crate::error_messages::{ErrorReport, ToErrorReport, io_error};
use crate::export::table::ExportWriteError;

impl ToErrorReport for ExportWriteError {
    fn to_error_report(&self, language: Language) -> ErrorReport {
        io_error(text_with(
            language,
            "error.export.writeFailed",
            &[("reason", &self.reason)],
        ))
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;

    use crate::error_messages::{ErrorCode, ErrorReport, ToErrorReport};
    use crate::export::table::ExportWriteError;

    /// The error in English and in French.
    fn both(error: &impl ToErrorReport) -> [ErrorReport; 2] {
        [En, Fr].map(|language| error.to_error_report(language))
    }

    /// `code` with the English then the French message.
    fn expected(code: ErrorCode, english: &str, french: &str) -> [ErrorReport; 2] {
        [english, french].map(|message| ErrorReport {
            code,
            message: message.to_owned(),
        })
    }

    #[tag(unit)]
    #[test]
    fn an_export_file_that_cannot_be_written_is_an_input_output_error_with_its_reason() {
        let error = ExportWriteError {
            reason: "out of memory".to_owned(),
        };
        assert_eq!(
            both(&error),
            expected(
                ErrorCode::IoError,
                "Cannot write the export file: out of memory",
                "Écriture du fichier d'export impossible : out of memory",
            )
        );
    }
}
