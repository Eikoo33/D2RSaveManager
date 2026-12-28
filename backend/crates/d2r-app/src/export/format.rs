//! Formats of the export: their key, the extension and the media type of the file.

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

    /// Key of the format.
    pub fn key(self) -> &'static str {
        match self {
            ExportFormat::Csv => "csv",
            ExportFormat::Json => "json",
            ExportFormat::Xlsx => "xlsx",
        }
    }

    /// The format whose key is `value`, compared exactly.
    pub fn parse(value: &str) -> Result<ExportFormat, UnknownExportFormat> {
        ExportFormat::ALL
            .into_iter()
            .find(|format| format.key() == value)
            .ok_or_else(|| UnknownExportFormat {
                value: value.to_owned(),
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

/// A value that is the key of no format.
#[derive(Debug, PartialEq, Eq)]
pub struct UnknownExportFormat {
    /// The value refused.
    pub value: String,
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{ExportFormat, UnknownExportFormat};

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_format_is_parsed_from_its_key() {
        for format in ExportFormat::ALL {
            assert_eq!(ExportFormat::parse(format.key()), Ok(format));
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_format_is_refused_with_its_value() {
        for value in ["pdf", "CSV", " csv", ""] {
            assert_eq!(
                ExportFormat::parse(value),
                Err(UnknownExportFormat {
                    value: value.to_owned(),
                }),
                "{value}"
            );
        }
    }
}
