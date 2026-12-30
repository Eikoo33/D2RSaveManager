//! Writer of the `.xlsx` export: one tab per sheet, built in memory by `rust_xlsxwriter`.

use d2r_app::export::table::{ExportTable, ExportWriteError, TableWriter};
use d2r_app::time::clock::Clock;
use d2r_app::time::timestamp::Timestamp;
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Format, Workbook, XlsxError};

/// Writes the sheets of the export as an `.xlsx` workbook, in memory: one tab per sheet named
/// after it, the headers in bold, then one row per item. A cell holding an unsigned integer is
/// written as a number, any other as text; an empty cell is left out (by the crate). Without any
/// sheet, the workbook holds the crate's default empty tab (`Sheet1`), Excel refusing a
/// workbook without a tab.
#[derive(Clone, Debug)]
pub struct XlsxWriter<C> {
    clock: C,
}

impl<C: Clock> XlsxWriter<C> {
    /// The writer dating each workbook by `clock`.
    pub fn new(clock: C) -> Self {
        XlsxWriter { clock }
    }
}

impl<C: Clock> TableWriter for XlsxWriter<C> {
    fn write(&self, tables: &[ExportTable]) -> Result<Vec<u8>, ExportWriteError> {
        workbook(tables, self.clock.now()).map_err(|error| ExportWriteError {
            reason: error.to_string(),
        })
    }
}

/// Bytes of the workbook holding `tables`, one tab per table, created at `now`.
fn workbook(tables: &[ExportTable], now: Timestamp) -> Result<Vec<u8>, XlsxError> {
    let bold = Format::new().set_bold();
    let mut workbook = Workbook::new();
    // the crate would read the time of the system itself; to the second, rounded down, the
    // precision of the properties of the workbook
    let created = ExcelDateTime::from_timestamp(now.as_millis().div_euclid(1000))?;
    workbook.set_properties(&DocProperties::new().set_creation_datetime(&created));
    for table in tables {
        let worksheet = workbook.add_worksheet().set_name(&table.name)?;
        for (column, header) in (0..).zip(&table.headers) {
            worksheet.write_string_with_format(0, column, header, &bold)?;
        }
        for (row, cells) in (1..).zip(&table.rows) {
            for (column, cell) in (0..).zip(cells) {
                match unsigned_integer(cell) {
                    Some(number) => worksheet.write_number(row, column, number)?,
                    None => worksheet.write_string(row, column, cell)?,
                };
            }
        }
    }
    workbook.save_to_buffer()
}

/// The value of `cell` if it is an unsigned integer: ASCII digits only, fitting in a `u32`.
fn unsigned_integer(cell: &str) -> Option<u32> {
    if cell.bytes().all(|byte| byte.is_ascii_digit()) {
        cell.parse().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use d2r_app::export::sheet::Sheet;
    use d2r_app::testing::clock::FakeClock;
    use d2r_game_data::language::Language;
    use d2r_test_tag::tag;
    use std::io::{Cursor, Read};

    /// A sheet named `name`, with `headers` and `rows`.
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

    /// Text of the part `name` of the workbook `bytes`.
    fn part(bytes: &[u8], name: &str) -> String {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a zip");
        let mut text = String::new();
        archive
            .by_name(name)
            .expect("the part")
            .read_to_string(&mut text)
            .expect("UTF-8 text");
        text
    }

    #[tag(unit)]
    #[test]
    fn writes_one_tab_per_sheet_in_order_named_after_the_sheet() {
        let tables = [
            table("Uniques", &["Name"], &[]),
            table("Sets", &["Name"], &[]),
            table("Runes, gems and materials", &["Name"], &[]),
        ];

        let bytes = writer().write(&tables).expect("a workbook");

        assert_eq!(
            tab_names(&part(&bytes, "xl/workbook.xml")),
            ["Uniques", "Sets", "Runes, gems and materials"]
        );
    }

    #[tag(unit)]
    #[test]
    fn writes_the_headers_in_bold_then_one_row_per_item_as_text() {
        let tables = [table(
            "Uniques",
            &["Name", "Owner"],
            &[&["Shako", "Sorc"], &["Arreat's Face", "Mule1"]],
        )];

        let bytes = writer().write(&tables).expect("a workbook");

        assert_eq!(
            sheet_data(&part(&bytes, "xl/worksheets/sheet1.xml")),
            "<sheetData>\
             <row r=\"1\" spans=\"1:2\">\
             <c r=\"A1\" s=\"1\" t=\"s\"><v>0</v></c><c r=\"B1\" s=\"1\" t=\"s\"><v>1</v></c>\
             </row>\
             <row r=\"2\" spans=\"1:2\">\
             <c r=\"A2\" t=\"s\"><v>2</v></c><c r=\"B2\" t=\"s\"><v>3</v></c>\
             </row>\
             <row r=\"3\" spans=\"1:2\">\
             <c r=\"A3\" t=\"s\"><v>4</v></c><c r=\"B3\" t=\"s\"><v>5</v></c>\
             </row>\
             </sheetData>"
        );
        assert_eq!(
            shared_strings(&part(&bytes, "xl/sharedStrings.xml")),
            ["Name", "Owner", "Shako", "Sorc", "Arreat's Face", "Mule1"]
        );
        assert!(
            part(&bytes, "xl/styles.xml").contains("<font><b/>"),
            "the second font, of the style 1, is bold"
        );
    }

    #[tag(unit)]
    #[test]
    fn writes_a_cell_holding_an_unsigned_integer_as_a_number_and_any_other_as_text() {
        let tables = [table(
            "Rares",
            &["Level"],
            &[
                &["0"],
                &["85"],
                &["007"],
                &["4294967295"],
                &["4294967296"],
                &["+5"],
                &["-1"],
                &["1.5"],
                &["12a"],
                &["٣"],
            ],
        )];

        let bytes = writer().write(&tables).expect("a workbook");

        let data = sheet_data(&part(&bytes, "xl/worksheets/sheet1.xml")).to_string();
        let cells: Vec<&str> = data
            .split("<row ")
            .skip(2)
            .map(|row| &row[row.find("<c ").expect("a cell")..row.find("</row>").expect("end")])
            .collect();
        assert_eq!(
            cells,
            [
                "<c r=\"A2\"><v>0</v></c>",
                "<c r=\"A3\"><v>85</v></c>",
                "<c r=\"A4\"><v>7</v></c>",
                "<c r=\"A5\"><v>4294967295</v></c>",
                "<c r=\"A6\" t=\"s\"><v>1</v></c>",
                "<c r=\"A7\" t=\"s\"><v>2</v></c>",
                "<c r=\"A8\" t=\"s\"><v>3</v></c>",
                "<c r=\"A9\" t=\"s\"><v>4</v></c>",
                "<c r=\"A10\" t=\"s\"><v>5</v></c>",
                "<c r=\"A11\" t=\"s\"><v>6</v></c>",
            ]
        );
        assert_eq!(
            shared_strings(&part(&bytes, "xl/sharedStrings.xml")),
            ["Level", "4294967296", "+5", "-1", "1.5", "12a", "٣"]
        );
    }

    #[tag(unit)]
    #[test]
    fn does_not_write_an_empty_cell() {
        let tables = [table(
            "Magic",
            &["Name", "Sockets", "Owner"],
            &[&["", "", "Sorc"]],
        )];

        let bytes = writer().write(&tables).expect("a workbook");

        let data = sheet_data(&part(&bytes, "xl/worksheets/sheet1.xml")).to_string();
        assert_eq!(
            &data[data.find("<row r=\"2\"").expect("the item row")..],
            "<row r=\"2\" spans=\"1:3\"><c r=\"C2\" t=\"s\"><v>3</v></c></row></sheetData>"
        );
    }

    #[tag(unit)]
    #[test]
    fn dates_the_workbook_with_the_instant_of_the_clock_in_utc_to_the_second() {
        // 2026-12-11T14:30:45.999Z, then one millisecond before 1970
        let clock = FakeClock::new(1_796_999_445_999, 0);
        let writer = XlsxWriter::new(clock.clone());
        let tables = [table("Sets", &["Name"], &[])];

        let first = writer.write(&tables).expect("a workbook");
        let again = writer.write(&tables).expect("a workbook");
        clock.set(-1);
        let before_1970 = writer.write(&tables).expect("a workbook");

        assert_eq!(first, again, "the same instant gives the same bytes");
        assert_eq!(dates(&first), "2026-12-11T14:30:45Z");
        assert_eq!(dates(&before_1970), "1969-12-31T23:59:59Z");
    }

    #[tag(unit)]
    #[test]
    fn refuses_an_instant_out_of_the_years_of_excel_with_the_reason_given_by_the_crate() {
        // one millisecond before 1899-12-31, and 10000-01-01
        let reasons = [-2_209_075_200_001, 253_402_300_800_000].map(|millis| {
            XlsxWriter::new(FakeClock::new(millis, 0))
                .write(&[table("Sets", &["Name"], &[])])
                .err()
                .map(|error| error.reason)
        });

        assert_eq!(
            reasons,
            [
                "Date range error: 'Unix timestamp: '-2209075201' outside converted Excel year \
                 range of 1900-9999'",
                "Date range error: 'Unix timestamp: '253402300800' outside converted Excel year \
                 range of 1900-9999'",
            ]
            .map(|reason| Some(reason.to_string()))
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_a_tab_name_that_excel_forbids_with_the_reason_given_by_the_crate() {
        let error = writer()
            .write(&[table("Runes/gems", &["Name"], &[])])
            .expect_err("a forbidden name");

        assert_eq!(
            error.reason,
            "Worksheet name 'worksheet.set_name(\"Runes/gems\")' cannot contain invalid \
             characters: '[ ] : * ? / \\' or the null character."
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_two_tabs_of_the_same_name_whatever_their_case() {
        let error = writer()
            .write(&[table("Sets", &["Name"], &[]), table("SETS", &["Name"], &[])])
            .expect_err("a name used twice");

        assert_eq!(
            error.reason,
            "Worksheet name 'sets' has already been used in this workbook."
        );
    }

    #[tag(unit)]
    #[test]
    fn writes_without_any_sheet_a_workbook_holding_the_default_empty_tab_of_the_crate() {
        let bytes = writer().write(&[]).expect("a workbook");

        assert_eq!(tab_names(&part(&bytes, "xl/workbook.xml")), ["Sheet1"]);
        assert!(part(&bytes, "xl/worksheets/sheet1.xml").contains("<sheetData/>"));
    }

    #[tag(unit)]
    #[test]
    fn accepts_the_labels_of_the_sheets_as_tab_names_in_every_language() {
        for language in [Language::En, Language::Fr] {
            let tables: Vec<ExportTable> = Sheet::ALL
                .iter()
                .map(|sheet| table(sheet.label(language), &["Name"], &[]))
                .collect();

            let bytes = writer().write(&tables).expect("a workbook");

            let labels: Vec<&str> = Sheet::ALL
                .iter()
                .map(|sheet| sheet.label(language))
                .collect();
            assert_eq!(tab_names(&part(&bytes, "xl/workbook.xml")), labels);
        }
    }

    /// A writer whose clock is stopped at 2026-01-01T00:00:00Z.
    fn writer() -> XlsxWriter<FakeClock> {
        XlsxWriter::new(FakeClock::new(1_767_225_600_000, 0))
    }

    /// The creation date of the workbook `bytes`, checked to be also its modification date.
    fn dates(bytes: &[u8]) -> String {
        let core = part(bytes, "docProps/core.xml");
        let created = element(&core, "dcterms:created");
        assert_eq!(element(&core, "dcterms:modified"), created, "{core}");
        created
    }

    /// Text of the element `name` of `xml`, declared as a W3C date.
    fn element(xml: &str, name: &str) -> String {
        let start = format!("<{name} xsi:type=\"dcterms:W3CDTF\">");
        let rest = &xml[xml.find(&start).expect("the element") + start.len()..];
        rest[..rest.find(&format!("</{name}>")).expect("its end")].to_string()
    }

    /// The `<sheetData>` element of a worksheet.
    fn sheet_data(worksheet: &str) -> &str {
        let start = worksheet.find("<sheetData").expect("sheet data");
        let end = worksheet
            .find("</sheetData>")
            .expect("end of the sheet data");
        &worksheet[start..end + "</sheetData>".len()]
    }

    /// The shared strings of the workbook, in the order of their index.
    fn shared_strings(table: &str) -> Vec<String> {
        table
            .split("<t>")
            .skip(1)
            .map(|rest| rest[..rest.find("</t>").expect("end of the string")].to_string())
            .collect()
    }

    /// Names of the tabs declared by `xl/workbook.xml`, in order.
    fn tab_names(workbook: &str) -> Vec<String> {
        workbook
            .split("<sheet name=\"")
            .skip(1)
            .map(|rest| rest[..rest.find('"').expect("closing quote")].to_string())
            .collect()
    }
}
