//! Formats of the export: the value of the `format` parameter, the extension and the media type
//! of the file.

use crate::error_messages::{InvalidParameter, ParameterType};

/// A format of the export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    /// One CSV file per sheet, in a zip.
    Csv,
    /// The items grouped by sheet, in JSON.
    Json,
    /// An Excel workbook, one tab per sheet.
    Xlsx,
}

impl ExportFormat {
    /// The formats.
    pub const ALL: [ExportFormat; 3] = [ExportFormat::Csv, ExportFormat::Json, ExportFormat::Xlsx];

    /// Key of the format, the value of the `format` parameter.
    pub fn key(self) -> &'static str {
        match self {
            ExportFormat::Csv => "csv",
            ExportFormat::Json => "json",
            ExportFormat::Xlsx => "xlsx",
        }
    }

    /// The format whose key is `value`, compared exactly; an unknown value is an invalid
    /// `format` parameter.
    pub fn parse(value: &str) -> Result<ExportFormat, InvalidParameter> {
        ExportFormat::ALL
            .into_iter()
            .find(|format| format.key() == value)
            .ok_or_else(|| InvalidParameter {
                name: "format",
                value: value.to_owned(),
                expected: ParameterType::ExportFormat,
            })
    }

    /// Extension of the file, without its dot.
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Csv => "zip",
            ExportFormat::Json => "json",
            ExportFormat::Xlsx => "xlsx",
        }
    }

    /// Media type of the file.
    pub fn media_type(self) -> &'static str {
        match self {
            ExportFormat::Csv => "application/zip",
            ExportFormat::Json => "application/json",
            ExportFormat::Xlsx => {
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::language::Language::{En, Fr};

    use super::ExportFormat;
    use crate::error_messages::{
        ErrorCode, ErrorReport, InvalidParameter, ParameterType, ToErrorReport,
    };

    #[test]
    fn each_format_has_its_key_its_extension_and_its_media_type() {
        assert_eq!(
            ExportFormat::ALL.map(|format| (format.key(), format.extension(), format.media_type())),
            [
                ("csv", "zip", "application/zip"),
                ("json", "json", "application/json"),
                (
                    "xlsx",
                    "xlsx",
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                ),
            ]
        );
    }

    #[test]
    fn a_format_is_parsed_from_its_key() {
        for format in ExportFormat::ALL {
            assert_eq!(ExportFormat::parse(format.key()), Ok(format));
        }
    }

    #[test]
    fn an_unknown_format_is_an_invalid_parameter_naming_the_formats() {
        for value in ["pdf", "CSV", " csv", ""] {
            assert_eq!(
                ExportFormat::parse(value),
                Err(InvalidParameter {
                    name: "format",
                    value: value.to_owned(),
                    expected: ParameterType::ExportFormat,
                }),
                "{value}"
            );
        }
        let error = ExportFormat::parse("pdf").expect_err("unknown format");
        assert_eq!(
            [En, Fr].map(|language| error.to_error_report(language)),
            [
                "Invalid value of format: 'pdf' (csv, json or xlsx expected)",
                "Valeur invalide pour format : « pdf » (csv, json ou xlsx attendu)",
            ]
            .map(|message| ErrorReport {
                code: ErrorCode::BadRequest,
                message: message.to_owned(),
            })
        );
    }
}
