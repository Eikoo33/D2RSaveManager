# Inventory export (feature in progress)

- **Status**: the first 12 increments are done (2026-12-11), so is increment 6 (changes asked by the user after their trial), increment 7 is in progress; the feature then waits for the user to declare it finished before it is merged into `main`.
- **Branch**: `feature/item-export`, created from `main` on 2026-12-11.
- **Roadmap item**: [roadmap.md](../roadmap.md#features).

The user can export the whole inventory to CSV, JSON or Excel. The decisions below were made by the user on 2026-12-11. Once the feature is delivered, the functional rules move to [functional-specification.md](../functional-specification.md) and [business-rules.md](../business-rules.md), the route to [api.md](../../technical/api.md) and [openapi.yaml](../../technical/openapi.yaml), and this file is removed.

## Behaviour

- **Entry point**: a **Full export** button (`Export complet` in French; renamed from Export on 2026-12-11, user decision, since it exports the whole inventory) in the Items tab, with the choice of the format: CSV, JSON or Excel (`.xlsx`).
- **Generation**: the backend builds the file, with the route `GET /api/items/export?format=csv|json|xlsx`, and sends it as a download (`Content-Disposition`). The file name follows the interface language and carries the local day of the export (orchestrator's choice, 2026-12-11): `d2r-inventaire-2026-12-11.xlsx` in French, `d2r-inventory-2026-12-11.xlsx` in English; the CSV export is a `.zip`.
- **Errors**: an unknown format is refused with the existing code `BAD_REQUEST` (400), naming the formats (`Invalid value of format: 'pdf' (csv, json or xlsx expected)`); the value is compared as is (`CSV` is refused). A file that cannot be written is an `IO_ERROR` (500), logged like the other input / output errors.
- **Content**: every indexed item, whatever the search and the filters shown in the Items tab.
  - Items of archived characters are included, and an **Archived** column identifies them.
  - Potions, scrolls (Town Portal, Identify, Knowledge), tomes (Town Portal, Identify), arrows, bolts, the Horadric Cube and the Key that opens the chests (code `key`) are not exported (arrows, bolts, the cube and the key: user decisions of 2026-12-11). The three keys of the Pandemonium (Terror, Hate, Destruction) are exported with the materials.

## Sheets

Items are split into one sheet per type: one tab in the `.xlsx`, and one CSV file per type, grouped in a zip. A type with no items produces no sheet. The sheets come in this order:

| Sheet | Items |
|---|---|
| Uniques | unique quality |
| Sets | set quality |
| Runewords | runewords, whatever their quality (the rule comes before the one of the charms) |
| Rares | rare quality |
| Tempered | tempered quality (quality code 9, *Reign of the Warlock*, named with two affixes like rares) |
| Crafted | crafted quality |
| Magic | magic quality |
| Normal (`Normaux` in French) | superior, normal, inferior and unknown qualities, in one sheet (user decision, 2026-12-11; the Quality column still tells them apart) |
| Charms (`Charmes` in French) | every charm (small, large, grand), whatever its quality: the unique charms are here and not in Uniques (user decision, 2026-12-11) |
| Runes, gems and materials | runes, gems, and miscellaneous items without a real quality: keys of the Pandemonium, essences, tokens, organs… |

## Columns

The CSV files and the `.xlsx` have the same 14 columns, in this order (`d2r-app` `export::rows`):

| Column | Content |
|---|---|
| Name | name of the item |
| Quality | label of the quality (`Runeword` for a runeword) |
| Base type | name of the base |
| Category | label of the category |
| Owner | name of the character or of the stash |
| Folder | archive folder of the owner, empty for an active one |
| Archived | yes / no |
| Location | label of the location |
| Item level | always written, even 0 |
| Required level | empty when there is none |
| Defense | empty when the item has none |
| Sockets | empty for 0 |
| Ethereal | yes / no |
| Properties | the properties of the item (those of its runeword included), then its set bonuses, then its socketed gems and jewels, joined by ` \| ` in one cell |

- The headers, the yes / no and the location are in the interface language (`language`). The item texts (name, base, properties) are in the item language (`itemLanguage`); so are the quality and the category, which are the labels of the search facets and of the item card (user decision, 2026-12-11).
- The gems and jewels socketed in an item that is not a runeword are added to the Properties cell, after its properties and its set bonuses, in the order of the item card (`ItemTooltip`): `<name of the socketed item>: <its properties joined by ", ">`, each socketed item being one segment between ` | ` (user decision, 2026-12-11). A gem or a rune has no property of its own (its effect is already in the properties of the item): only its name is written; only jewels carry properties. The runes of a runeword are not repeated.
- Numbers are written in digits, without a separator.
- Not exported: durability, quantity, class of the owner, position in the grid.

The JSON file holds the complete items, grouped by type: an array of sheets, in the order of the sheets, a sheet with no items being absent (user decision, 2026-12-11):

```json
[{ "sheet": "uniques", "label": "Uniques", "items": [ /* ItemRecord… */ ] }]
```

`sheet` is the key of the sheet, `label` its label in the interface language, and `items` the complete items as the item search returns them (`ExportSheet`, `d2r-app` `models/export.rs`, built by `export::grouping::json_sheets`).

## Formats

- **CSV** (user decision, 2026-12-11): RFC 4180, separator `,`, `\r\n` line endings, UTF-8 with a BOM so that Excel reads the accents. One file per sheet in the zip, named after the label of the sheet in the interface language (orchestrator's choice); no label holds a character forbidden in a Windows file name. The entries of the zip are deflated and dated 1980-01-01, so that the bytes depend on the sheets only.
- **Excel**: one tab per sheet, named after the label of the sheet. A cell whose text is an unsigned integer (item level, required level, defense, sockets) is written as a number, so that Excel sorts it as such (orchestrator's choice); an empty cell is not written; the headers are in bold. The creation date written in the properties of the workbook is the date and time of the export, given by the clock of the application (port `Clock`; user decision, 2026-12-11), in UTC, to the second; an instant outside the years 1900 to 9999 is refused (`ExportWriteError`). An inventory with nothing to export gives a workbook with the default empty tab of the crate, since Excel refuses a workbook without a tab.
- **Interface**: the Export button is at the end of the toolbar of the Items tab, after the sort; the formats are in a menu under it, each one a download link (see [frontend.md](../../technical/frontend.md)).

## Technical choices

- **New crates**: `rust_xlsxwriter` for the `.xlsx`, and `zip` for the CSV archive, both dependencies of `d2r-infra`. Both are under MIT / Apache-2.0, licences already allowed by `backend/deny.toml`.
- **Sheet labels**: the backend texts (`translations/en.json` and `fr.json`) hold the label of each sheet, the headers of the columns and the yes / no of the boolean columns.
- **Format writers behind a port** (user decision, 2026-12-11): `d2r-app` defines the port `TableWriter` (`export::table`), which turns the sheets (`ExportTable`: name, headers, rows of text) into the bytes of a file, in memory. `d2r-infra` holds one adapter per format (zip of CSV files, `.xlsx`), assembled by `d2r-server`. The JSON needs no writer: `d2r-app` builds a DTO and `d2r-http` serialises it like any other response.
- **Route** (`d2r-http` `router/export.rs`): the format is checked before the snapshot is read, so an unknown format starts no scan; an empty `format=` is a `BAD_REQUEST`, a missing one a `MISSING_PARAMETER`. The answer carries `Content-Disposition: attachment; filename="…"` and the media type of the format. `d2r-server` builds `InventoryExport::new(CsvZipWriter, XlsxWriter::new(clock), clock)` with the system clock.
- **Golden files**: the JSON export and the two parameter errors, in en and fr (99 requests per language). The zip and the `.xlsx` are binary and stay out: they are checked by the tests of the router with the fake writers (exact bytes and headers) and by an integration test of `d2r-server` on the reference saves with the real writers (the zip opens, its files and the tabs of the workbook are the sheets, in en and fr).
- **Use case** (`d2r-app` `export::inventory`): `InventoryExport<Z, X, C>` owns the two writers and the clock; `export(snapshot, format)` gives an `ExportFile` (name, media type, content). The content is the bytes of the writer for CSV and Excel, and the sheets (`ExportSheet`, which borrow the items of the snapshot) for JSON, serialised by the route. `export::format` holds `ExportFormat` (key, extension, media type, `parse`); `parse` refuses an unknown key with `UnknownExportFormat { value }`, which names no HTTP parameter: the route (`d2r-http` `router::export`, `invalid_format`) turns it into the `InvalidParameter` of the `format` parameter, hence the same `BAD_REQUEST` text. The interface language is the one of the snapshot.
- **Parallel work** (user request, 2026-12-11, for this request only): once the port is committed (increment 2a), increments 2b, 2c, 3a, 3b and 5 are independent and are developed by five agents at once, each in its own worktree; increment 4 follows their merge.

## Increments

| # | Increment | State |
|---|---|---|
| 1 | Backend: classification of an indexed item into a sheet, or its exclusion (potions, scrolls, tomes, arrows, bolts, Horadric Cube); labels of the sheets (`d2r-app` `export::sheet`) | done |
| 2a | Backend: sheet as text (`ExportTable`) and port `TableWriter` (`d2r-app` `export::table`); `zip` and `rust_xlsxwriter` added to `d2r-infra` | done |
| 2b | Backend: headers and row of an item, the columns of every sheet (`d2r-app` `export::rows`) | done |
| 2c | Backend: items grouped by sheet, in order, exclusions dropped, archived included; DTO of the JSON export (`d2r-app` `export::grouping`) | done |
| 3a | Backend: writer of the zip of CSV files (`d2r-infra`) | done |
| 3b | Backend: writer of the `.xlsx` (`d2r-infra`) | done |
| 2d | Backend: socketed gems and jewels in the Properties cell (`export::rows`) | done |
| 3c | Backend: creation date of the `.xlsx` given by the clock (`d2r-infra` `xlsx_writer`) | done |
| 4a | Backend: use case that assembles the export (`d2r-app` `export::format`, `export::inventory`), errors (unknown format, write failure), fake of the writer port | done |
| 4b | Backend: route `GET /api/items/export`, assembly of the writers in `d2r-server`, golden files, `api.md` / `openapi.yaml` | done |
| 4c | Backend: `ExportFormat::parse` returns a typed error that carries the refused value, without the name of the HTTP parameter; the route names the parameter and answers the same `BAD_REQUEST` text (user decision, 2026-12-11, after the review of the refactoring backlog against the hexagonal architecture: no error of `d2r-app` names an HTTP parameter) | done |
| 6 | Backend: the Key of the chests is no longer exported; the Superior sheet and the Normal and inferior sheet become one sheet `normal` ("Normal" / "Normaux"); the charms get their own sheet `charms` ("Charms" / "Charmes"), before the materials: 10 sheets; contract and golden files of the JSON export updated | done |
| 7 | Front end: the button is labelled "Full export" / "Export complet" (`items.export`) | in progress |
| 5 | Front end: Export button and format choice in the Items tab, i18n | done |
