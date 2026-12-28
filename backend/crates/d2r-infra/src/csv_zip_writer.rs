//! The zip of CSV files of the inventory export (`TableWriter` port): one CSV file per sheet.

use std::borrow::Cow;
use std::io::{Cursor, Write};

use d2r_app::export::table::{ExportTable, ExportWriteError, TableWriter};
use zip::ZipWriter;
use zip::result::ZipResult;
use zip::write::SimpleFileOptions;

/// Byte order mark, so that Excel reads the CSV files as UTF-8.
const BOM: &str = "\u{FEFF}";

/// End of a line of a CSV file (RFC 4180).
const LINE_END: &str = "\r\n";

/// Writer of the export as a zip of CSV files, in memory: one file `<sheet>.csv` per sheet, in
/// their order, deflated and dated 1980-01-01 (default options of the `zip` crate without its
/// `time` feature), so that the same sheets always give the same bytes.
#[derive(Clone, Copy, Debug)]
pub struct CsvZipWriter;

impl TableWriter for CsvZipWriter {
    fn write(&self, tables: &[ExportTable]) -> Result<Vec<u8>, ExportWriteError> {
        zip_of(tables).map_err(|error| ExportWriteError {
            reason: error.to_string(),
        })
    }
}

/// Bytes of the zip of `tables`.
fn zip_of(tables: &[ExportTable]) -> ZipResult<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for table in tables {
        zip.start_file(format!("{}.csv", table.name), SimpleFileOptions::default())?;
        zip.write_all(csv_of(table).as_bytes())?;
    }
    Ok(zip.finish()?.into_inner())
}

/// Text of the CSV file of `table`: the BOM, the headers, then the rows, each line ended by
/// `\r\n`.
fn csv_of(table: &ExportTable) -> String {
    let mut csv = String::from(BOM);
    for line in std::iter::once(&table.headers).chain(&table.rows) {
        let fields: Vec<Cow<'_, str>> = line.iter().map(|text| field(text)).collect();
        csv.push_str(&fields.join(","));
        csv.push_str(LINE_END);
    }
    csv
}

/// `text` as a CSV field (RFC 4180): between quotes, its quotes doubled, if it holds a comma,
/// a quote or a line break; as is otherwise.
fn field(text: &str) -> Cow<'_, str> {
    if text.contains([',', '"', '\r', '\n']) {
        Cow::Owned(format!("\"{}\"", text.replace('"', "\"\"")))
    } else {
        Cow::Borrowed(text)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read};

    use d2r_app::export::table::{ExportTable, ExportWriteError, TableWriter};
    use d2r_test_tag::tag;
    use zip::{CompressionMethod, DateTime, ZipArchive};

    use super::CsvZipWriter;

    /// The zip written for `tables`, read back.
    fn archive_of(tables: &[ExportTable]) -> ZipArchive<Cursor<Vec<u8>>> {
        let bytes = CsvZipWriter.write(tables).expect("zip written");
        ZipArchive::new(Cursor::new(bytes)).expect("valid zip")
    }

    /// A sheet named `name`, with the headers `headers` and the rows `rows`.
    fn table(name: &str, headers: &[&str], rows: &[&[&str]]) -> ExportTable {
        ExportTable {
            name: name.to_string(),
            headers: headers.iter().map(|header| header.to_string()).collect(),
            rows: rows
                .iter()
                .map(|row| row.iter().map(|cell| cell.to_string()).collect())
                .collect(),
        }
    }

    /// Names of the entries of `archive`, in their order.
    fn names(archive: &mut ZipArchive<Cursor<Vec<u8>>>) -> Vec<String> {
        (0..archive.len())
            .map(|index| archive.by_index(index).unwrap().name().unwrap().to_string())
            .collect()
    }

    /// Bytes of the entry `index` of `archive`.
    fn content(archive: &mut ZipArchive<Cursor<Vec<u8>>>, index: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        archive
            .by_index(index)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    }

    #[tag(unit)]
    #[test]
    fn no_sheet_gives_a_valid_empty_zip() {
        assert_eq!(archive_of(&[]).len(), 0);
    }

    #[tag(unit)]
    #[test]
    fn one_csv_file_per_sheet_named_after_its_label_in_the_order_of_the_sheets() {
        let mut archive = archive_of(&[
            table("Supérieurs", &["Nom"], &[]),
            table("Runes, gemmes et matériaux", &["Nom"], &[]),
            table("Mots runiques", &["Nom"], &[]),
        ]);

        assert_eq!(
            names(&mut archive),
            [
                "Supérieurs.csv",
                "Runes, gemmes et matériaux.csv",
                "Mots runiques.csv"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_csv_file_holds_the_bom_the_headers_then_the_rows_each_line_ended_by_crlf() {
        let mut archive = archive_of(&[
            table(
                "Uniques",
                &["Nom", "Niveau"],
                &[&["Shako", "62"], &["Arreat", ""]],
            ),
            table("Sets", &["Nom", "Niveau"], &[&["Tal Rasha", "66"]]),
        ]);

        assert_eq!(
            content(&mut archive, 0),
            b"\xEF\xBB\xBFNom,Niveau\r\nShako,62\r\nArreat,\r\n"
        );
        assert_eq!(
            content(&mut archive, 1),
            b"\xEF\xBB\xBFNom,Niveau\r\nTal Rasha,66\r\n"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_field_holding_a_comma_a_quote_or_a_line_break_is_quoted_with_its_quotes_doubled() {
        let mut archive = archive_of(&[table(
            "Runes, gemmes et matériaux",
            &["Nom, type", "Propriétés"],
            &[
                &["Pierre \"Jah\"", "+1 à la vie\n+2 à l'énergie"],
                &["a\rb", "\"", "Épée longue à deux mains"],
            ],
        )]);

        assert_eq!(
            String::from_utf8(content(&mut archive, 0)).unwrap(),
            "\u{FEFF}\"Nom, type\",Propriétés\r\n\
             \"Pierre \"\"Jah\"\"\",\"+1 à la vie\n+2 à l'énergie\"\r\n\
             \"a\rb\",\"\"\"\",Épée longue à deux mains\r\n"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_entries_are_deflated_and_dated_1980_01_01_so_that_the_zip_does_not_depend_on_the_time() {
        let tables = [
            table("Uniques", &["Nom"], &[&["Shako"]]),
            table("Sets", &["Nom"], &[]),
        ];
        let mut archive = archive_of(&tables);

        for index in 0..archive.len() {
            let entry = archive.by_index(index).unwrap();
            assert_eq!(entry.compression(), CompressionMethod::Deflated);
            assert_eq!(entry.last_modified(), Some(DateTime::DEFAULT));
        }
        assert_eq!(CsvZipWriter.write(&tables), CsvZipWriter.write(&tables));
    }

    #[tag(unit)]
    #[test]
    fn an_error_of_the_zip_library_is_an_export_write_error_with_its_reason() {
        let tables = [table("Rares", &["Nom"], &[]), table("Rares", &["Nom"], &[])];

        assert_eq!(
            CsvZipWriter.write(&tables),
            Err(ExportWriteError {
                reason: "invalid Zip archive: Duplicate filename: EscapeAscii { .. }".to_string()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_sheet_without_rows_holds_its_headers() {
        let mut archive = archive_of(&[table("Rares", &["Nom"], &[])]);

        assert_eq!(content(&mut archive, 0), b"\xEF\xBB\xBFNom\r\n");
    }
}
