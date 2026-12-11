# Inventory export (feature in progress)

- **Status**: in progress, increment 1 of 5 done (2026-12-11).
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

The JSON file holds the complete items, grouped by type.

## Technical choices

- **New crates**: `rust_xlsxwriter` for the `.xlsx`, and `zip` for the CSV archive. Both are under MIT / Apache-2.0, licences already allowed by `backend/deny.toml`.
- **Sheet labels**: the backend texts (`translations/en.json` and `fr.json`) hold the label of each sheet.

## Increments

| # | Increment | State |
|---|---|---|
| 1 | Backend: classification of an indexed item into a sheet, or its exclusion (potions, scrolls, tomes, arrows, bolts, Horadric Cube); labels of the sheets (`d2r-app` `export::sheet`) | done |
| 2 | Backend: rows and columns of each sheet, from the snapshot of the scan (all items, archived included) | to do |
| 3 | Backend: writing the formats (CSV in a zip, JSON, `.xlsx`) | to do |
| 4 | Backend: route `GET /api/items/export`, errors (unknown format), golden files, `api.md` / `openapi.yaml` | to do |
| 5 | Front end: Export button and format choice in the Items tab, i18n | to do |
