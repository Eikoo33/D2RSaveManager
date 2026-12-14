//! The export of the inventory: every indexed item of a snapshot, archived ones included,
//! sorted into sheets and written in the format asked for.

use d2r_core::language::Language;
use d2r_core::translations::text;

use crate::export::format::ExportFormat;
use crate::export::grouping::{group, json_sheets};
use crate::export::rows::{headers, row};
use crate::export::sheet::Sheet;
use crate::export::table::{ExportTable, ExportWriteError, TableWriter};
use crate::models::export::ExportSheet;
use crate::models::items::ItemRecord;
use crate::scan::snapshot::Snapshot;
use crate::time::clock::Clock;
use crate::time::local_time::DateTime;

/// A file of the export, ready to send.
#[derive(Debug, PartialEq)]
pub struct ExportFile<'a> {
    /// Name of the file, dated of the local day of the export.
    pub name: String,
    /// Media type of the file.
    pub media_type: &'static str,
    /// Content of the file.
    pub content: ExportContent<'a>,
}

/// Content of a file of the export.
#[derive(Debug, PartialEq)]
pub enum ExportContent<'a> {
    /// The bytes of the file, written by the writer of its format (CSV, `.xlsx`).
    Bytes(Vec<u8>),
    /// The sheets of the JSON export, the items borrowed from the snapshot, to serialize as the
    /// other answers of the API.
    Sheets(Vec<ExportSheet<'a>>),
}

/// The export of the inventory: the writers of the zip of CSV files and of the `.xlsx`, and
/// the clock that dates the file.
pub struct InventoryExport<Z, X, C> {
    csv: Z,
    xlsx: X,
    clock: C,
}

impl<Z: TableWriter, X: TableWriter, C: Clock> InventoryExport<Z, X, C> {
    /// Export that writes the CSV files with `csv`, the `.xlsx` with `xlsx`, and dates its
    /// files with `clock`.
    pub fn new(csv: Z, xlsx: X, clock: C) -> Self {
        InventoryExport { csv, xlsx, clock }
    }

    /// The file of `format` holding every exported item of `snapshot`, named and labelled in
    /// its interface language; a writer that fails gives its error.
    pub fn export<'a>(
        &self,
        snapshot: &'a Snapshot,
        format: ExportFormat,
    ) -> Result<ExportFile<'a>, ExportWriteError> {
        let language = snapshot.languages.ui;
        let content = match format {
            ExportFormat::Csv => ExportContent::Bytes(self.csv.write(&tables(snapshot))?),
            ExportFormat::Xlsx => ExportContent::Bytes(self.xlsx.write(&tables(snapshot))?),
            ExportFormat::Json => ExportContent::Sheets(json_sheets(groups(snapshot), language)),
        };
        let day = self.clock.local_date_time(self.clock.now());
        Ok(ExportFile {
            name: file_name(format, language, day),
            media_type: format.media_type(),
            content,
        })
    }
}

/// The sheets of `snapshot` as text, labelled in the interface language of the snapshot: one
/// table per sheet that holds items, in the order of the sheets, one row per item.
pub fn tables(snapshot: &Snapshot) -> Vec<ExportTable> {
    let language = snapshot.languages.ui;
    groups(snapshot)
        .into_iter()
        .map(|(sheet, items)| ExportTable {
            name: sheet.label(language).to_owned(),
            headers: headers(language),
            rows: items
                .into_iter()
                .map(|record| row(record, language))
                .collect(),
        })
        .collect()
}

/// The exported items of `snapshot`, archived ones included, grouped by sheet (see [`group`]).
fn groups(snapshot: &Snapshot) -> Vec<(Sheet, Vec<&ItemRecord>)> {
    group(snapshot.items.iter().map(|indexed| &indexed.record))
}

/// Name of the file of `format` exported on `day`: `<base>-YYYY-MM-DD.<extension>`, its base
/// in `language`, the interface language.
pub fn file_name(format: ExportFormat, language: Language, day: DateTime) -> String {
    format!(
        "{}-{:04}-{:02}-{:02}.{}",
        text(language, "export.fileName"),
        day.year,
        day.month,
        day.day,
        format.extension()
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::PathBuf;

    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language::{self, En, Fr};
    use d2r_core::scan_labels::Location;
    use d2r_save::item::{Item, QualityData};

    use super::{ExportContent, ExportFile, InventoryExport, file_name, tables};
    use crate::export::format::ExportFormat;
    use crate::export::rows::{headers, row};
    use crate::export::table::ExportTable;
    use crate::export::table::ExportWriteError;
    use crate::models::export::ExportSheet;
    use crate::models::items::{ContentHash, ItemRecord, OwnerKind};
    use crate::scan::search_index::IndexedItem;
    use crate::scan::snapshot::Snapshot;
    use crate::scan::{Languages, MiscItems};
    use crate::testing::clock::FakeClock;
    use crate::testing::table_writer::FakeTableWriter;
    use crate::time::local_time::DateTime;
    use crate::time::timestamp::Timestamp;

    /// Row of no unique and no set item: the item keeps the name of its base.
    const NO_ROW: u16 = 4095;
    // quality data without affix nor known row
    const NORMAL: QualityData = QualityData::Normal { charm_affix: None };
    const MAGIC: QualityData = QualityData::Magic {
        prefix: 0,
        suffix: 0,
    };
    const UNIQUE: QualityData = QualityData::Unique { row: NO_ROW };

    /// The item `id` of `code` and `quality`, held by Lydia, archived in `folder` unless it is
    /// empty.
    fn record(id: &str, code: &str, quality: QualityData, folder: &str) -> ItemRecord {
        ItemRecord {
            id: id.to_owned(),
            item: ItemDescriber::game().describe_item(
                &Item {
                    code: code.to_owned(),
                    quality,
                    ..Item::new(0)
                },
                50,
                En,
            ),
            owner_type: OwnerKind::Character,
            owner_id: format!("{folder}/Lydia"),
            owner_name: "Lydia".to_owned(),
            owner_class: Some("Amazon".to_owned()),
            folder: folder.to_owned(),
            archived: !folder.is_empty(),
            location: Location::Inventory,
            location_label: "Inventaire".to_owned(),
            x: 0,
            y: 0,
            content_hash: ContentHash(0),
        }
    }

    /// A snapshot of `items`, scanned with `ui` as the interface language.
    fn snapshot(items: &[ItemRecord], ui: Language) -> Snapshot {
        Snapshot {
            scanned_at: Timestamp::from_millis(0),
            fingerprint: 0,
            root: PathBuf::from("saves"),
            languages: Languages { ui, items: En },
            misc_items: MiscItems::Hidden,
            root_exists: true,
            folders: Vec::new(),
            characters: Vec::new(),
            stashes: Vec::new(),
            items: items.iter().cloned().map(IndexedItem::new).collect(),
            hidden_cells: HashMap::new(),
            hidden_items: HashMap::new(),
            inventory_carry_conflicts: HashMap::new(),
            experiences: HashMap::new(),
            stats: HashMap::new(),
            mercenary_stats: HashMap::new(),
            mercenaries: HashMap::new(),
            signatures: Vec::new(),
        }
    }

    /// Items of three sheets, an archived one among them, and a potion, which is not exported.
    fn inventory() -> [ItemRecord; 5] {
        // Hand Axe, El rune, Super Healing Potion
        [
            record("magic axe", "hax", MAGIC, ""),
            record("rune", "r01", NORMAL, ""),
            record("potion", "hp5", NORMAL, ""),
            record("archived unique axe", "hax", UNIQUE, "Mules"),
            record("unique axe", "hax", UNIQUE, ""),
        ]
    }

    #[test]
    fn the_tables_hold_the_rows_of_every_exported_item_sheet_by_sheet() {
        let items = inventory();
        let table = |name: &str, records: &[&ItemRecord]| ExportTable {
            name: name.to_owned(),
            headers: headers(Fr),
            rows: records.iter().map(|record| row(record, Fr)).collect(),
        };
        assert_eq!(
            tables(&snapshot(&items, Fr)),
            [
                table("Uniques", &[&items[3], &items[4]]),
                table("Magiques", &[&items[0]]),
                table("Runes, gemmes et matériaux", &[&items[1]]),
            ]
        );
    }

    #[test]
    fn the_tables_are_in_the_interface_language_of_the_snapshot() {
        let items = inventory();
        let english = tables(&snapshot(&items, En));
        assert_eq!(english[0].name, "Uniques");
        assert_eq!(english[1].name, "Magic");
        assert_eq!(english[0].headers, headers(En));
        assert_eq!(english[0].rows[1], row(&items[4], En));
    }

    #[test]
    fn nothing_to_export_gives_no_table() {
        let potion = record("potion", "hp5", NORMAL, "");
        assert_eq!(tables(&snapshot(&[potion], En)), []);
    }

    /// Midnight of `year`-`month`-`day`.
    fn day(year: i64, month: i64, day: i64) -> DateTime {
        DateTime {
            year,
            month,
            day,
            hour: 0,
            minute: 0,
            second: 0,
        }
    }

    #[test]
    fn the_file_is_named_after_the_inventory_in_the_interface_language_and_dated() {
        let names = [En, Fr].map(|language| {
            ExportFormat::ALL.map(|format| file_name(format, language, day(2026, 12, 11)))
        });
        assert_eq!(
            names,
            [
                [
                    "d2r-inventory-2026-12-11.zip",
                    "d2r-inventory-2026-12-11.json",
                    "d2r-inventory-2026-12-11.xlsx",
                ],
                [
                    "d2r-inventaire-2026-12-11.zip",
                    "d2r-inventaire-2026-12-11.json",
                    "d2r-inventaire-2026-12-11.xlsx",
                ],
            ]
        );
    }

    #[test]
    fn the_month_and_the_day_of_the_file_name_have_two_digits() {
        assert_eq!(
            file_name(ExportFormat::Json, En, day(2027, 3, 5)),
            "d2r-inventory-2027-03-05.json"
        );
    }

    /// 2026-12-10T23:30:00Z, already 2026-12-11 an hour ahead of UTC.
    const LATE_EVENING: i64 = 1_796_945_400_000;

    /// The writers of an export, and the export, whose clock is an hour ahead of UTC.
    fn export(
        csv: FakeTableWriter,
        xlsx: FakeTableWriter,
    ) -> InventoryExport<FakeTableWriter, FakeTableWriter, FakeClock> {
        let clock = FakeClock::new(LATE_EVENING, 0).in_zone(|_| 3600);
        InventoryExport::new(csv, xlsx, clock)
    }

    /// Writers whose files are `csv` and `xlsx`.
    fn writers() -> (FakeTableWriter, FakeTableWriter) {
        (
            FakeTableWriter::returning(b"csv files"),
            FakeTableWriter::returning(b"workbook"),
        )
    }

    #[test]
    fn the_csv_export_is_the_zip_written_from_the_tables_dated_of_the_local_day() {
        let (csv, xlsx) = writers();
        let snapshot = snapshot(&inventory(), Fr);
        assert_eq!(
            export(csv.clone(), xlsx.clone()).export(&snapshot, ExportFormat::Csv),
            Ok(ExportFile {
                name: "d2r-inventaire-2026-12-11.zip".to_owned(),
                media_type: "application/zip",
                content: ExportContent::Bytes(b"csv files".to_vec()),
            })
        );
        assert_eq!(csv.received(), [tables(&snapshot)]);
        assert_eq!(xlsx.received(), Vec::<Vec<_>>::new());
    }

    #[test]
    fn the_excel_export_is_the_workbook_written_from_the_tables() {
        let (csv, xlsx) = writers();
        let snapshot = snapshot(&inventory(), En);
        assert_eq!(
            export(csv.clone(), xlsx.clone()).export(&snapshot, ExportFormat::Xlsx),
            Ok(ExportFile {
                name: "d2r-inventory-2026-12-11.xlsx".to_owned(),
                media_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                content: ExportContent::Bytes(b"workbook".to_vec()),
            })
        );
        assert_eq!(xlsx.received(), [tables(&snapshot)]);
        assert_eq!(csv.received(), Vec::<Vec<_>>::new());
    }

    #[test]
    fn the_json_export_is_the_sheets_of_the_items_of_the_snapshot_without_writer() {
        let (csv, xlsx) = writers();
        let snapshot = snapshot(&inventory(), Fr);
        let items = |indexes: &[usize]| -> Vec<&ItemRecord> {
            indexes
                .iter()
                .map(|&index| &snapshot.items[index].record)
                .collect()
        };
        assert_eq!(
            export(csv.clone(), xlsx.clone()).export(&snapshot, ExportFormat::Json),
            Ok(ExportFile {
                name: "d2r-inventaire-2026-12-11.json".to_owned(),
                media_type: "application/json",
                content: ExportContent::Sheets(vec![
                    ExportSheet {
                        sheet: "uniques",
                        label: "Uniques",
                        items: items(&[3, 4]),
                    },
                    ExportSheet {
                        sheet: "magic",
                        label: "Magiques",
                        items: items(&[0]),
                    },
                    ExportSheet {
                        sheet: "materials",
                        label: "Runes, gemmes et matériaux",
                        items: items(&[1]),
                    },
                ]),
            })
        );
        assert_eq!(csv.received(), Vec::<Vec<_>>::new());
        assert_eq!(xlsx.received(), Vec::<Vec<_>>::new());
    }

    #[test]
    fn a_writer_that_fails_gives_its_error() {
        let snapshot = snapshot(&inventory(), En);
        let failure = || {
            Err(ExportWriteError {
                reason: "out of memory".to_owned(),
            })
        };
        let csv = export(
            FakeTableWriter::failing("out of memory"),
            FakeTableWriter::returning(b""),
        );
        assert_eq!(csv.export(&snapshot, ExportFormat::Csv), failure());
        let xlsx = export(
            FakeTableWriter::returning(b""),
            FakeTableWriter::failing("out of memory"),
        );
        assert_eq!(xlsx.export(&snapshot, ExportFormat::Xlsx), failure());
    }
}
