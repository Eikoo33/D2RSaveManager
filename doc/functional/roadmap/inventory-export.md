# Inventory export (feature in progress)

- **Status**: in progress, increments 1 and 2a of 8 done (2026-12-11).
- **Branch**: `feature/item-export`, created from `main` on 2026-12-11.
- **Roadmap item**: [roadmap.md](../roadmap.md#features).

The user can export the whole inventory to CSV, JSON or Excel. The decisions below were made by the user on 2026-12-11. Once the feature is delivered, the functional rules move to [functional-specification.md](../functional-specification.md) and [business-rules.md](../business-rules.md), the route to [api.md](../../technical/api.md) and [openapi.yaml](../../technical/openapi.yaml), and this file is removed.

## Behaviour

- **Entry point**: an **Export** button in the Items tab, with the choice of the format: CSV, JSON or Excel (`.xlsx`).
- **Generation**: the backend builds the file, with the route `GET /api/items/export?format=csv|json|xlsx`, and sends it as a download (`Content-Disposition`). The file name is dated, for example `d2r-inventaire-2026-12-11.xlsx`.
- **Content**: every indexed item, whatever the search and the filters shown in the Items tab.
  - Items of archived characters are included, and an **Archived** column identifies them.
  - Potions, scrolls (Town Portal, Identify, Knowledge), tomes (Town Portal, Identify), arrows, bolts and the Horadric Cube are not exported (arrows, bolts and the cube: user decision of 2026-12-11).

## Sheets

Items are split into one sheet per type: one tab in the `.xlsx`, and one CSV file per type, grouped in a zip. A type with no items produces no sheet. The sheets come in this order:

| Sheet | Items |
|---|---|
| Uniques | unique quality |
| Sets | set quality |
| Runewords | runewords, whatever their quality |
| Rares | rare quality |
| Tempered | tempered quality (quality code 9, *Reign of the Warlock*, named with two affixes like rares) |
| Crafted | crafted quality |
| Magic | magic quality |
| Superior | superior quality |
| Normal and inferior | normal, inferior and unknown qualities |
| Runes, gems and materials | runes, gems, and miscellaneous items without a real quality: keys, essences, tokens, organs… |

## Columns

The CSV files and the `.xlsx` have the same columns:
- name, quality, base type, category;
- owner, folder, archived, location;
- item level, required level, defense, sockets, ethereal;
- properties, joined in one cell.

The headers are in the interface language (`language`). The item texts (names, properties) are in the item language (`itemLanguage`).

The JSON file holds the complete items, grouped by type: an array of sheets, in the order of the sheets, a sheet with no items being absent (user decision, 2026-12-11):

```json
[{ "sheet": "uniques", "label": "Uniques", "items": [ /* ItemRecord… */ ] }]
```

`sheet` is the key of the sheet, `label` its label in the interface language, and `items` the complete items as the item search returns them.

## Formats

- **CSV** (user decision, 2026-12-11): RFC 4180, separator `,`, `\r\n` line endings, UTF-8 with a BOM so that Excel reads the accents. One file per sheet in the zip, named after the label of the sheet in the interface language (orchestrator's choice).
- **Excel**: one tab per sheet, named after the label of the sheet. A cell whose text is an unsigned integer (item level, required level, defense, sockets) is written as a number, so that Excel sorts it as such (orchestrator's choice).

## Technical choices

- **New crates**: `rust_xlsxwriter` for the `.xlsx`, and `zip` for the CSV archive, both dependencies of `d2r-infra`. Both are under MIT / Apache-2.0, licences already allowed by `backend/deny.toml`.
- **Sheet labels**: the backend texts (`translations/en.json` and `fr.json`) hold the label of each sheet, the headers of the columns and the yes / no of the boolean columns.
- **Format writers behind a port** (user decision, 2026-12-11): `d2r-app` defines the port `TableWriter` (`export::table`), which turns the sheets (`ExportTable`: name, headers, rows of text) into the bytes of a file, in memory. `d2r-infra` holds one adapter per format (zip of CSV files, `.xlsx`), assembled by `d2r-server`. The JSON needs no writer: `d2r-app` builds a DTO and `d2r-http` serialises it like any other response.
- **Parallel work** (user request, 2026-12-11, for this request only): once the port is committed (increment 2a), increments 2b, 2c, 3a, 3b and 5 are independent and are developed by five agents at once, each in its own worktree; increment 4 follows their merge.

## Increments

| # | Increment | State |
|---|---|---|
| 1 | Backend: classification of an indexed item into a sheet, or its exclusion (potions, scrolls, tomes, arrows, bolts, Horadric Cube); labels of the sheets (`d2r-app` `export::sheet`) | done |
| 2a | Backend: sheet as text (`ExportTable`) and port `TableWriter` (`d2r-app` `export::table`); `zip` and `rust_xlsxwriter` added to `d2r-infra` | done |
| 2b | Backend: headers and row of an item, the columns of every sheet (`d2r-app` `export::rows`) | to do |
| 2c | Backend: items grouped by sheet, in order, exclusions dropped, archived included; DTO of the JSON export (`d2r-app` `export::grouping`) | to do |
| 3a | Backend: writer of the zip of CSV files (`d2r-infra`) | to do |
| 3b | Backend: writer of the `.xlsx` (`d2r-infra`) | to do |
| 4 | Backend: use case that assembles the export, route `GET /api/items/export`, errors (unknown format), golden files, `api.md` / `openapi.yaml` | to do |
| 5 | Front end: Export button and format choice in the Items tab, i18n | to do |
