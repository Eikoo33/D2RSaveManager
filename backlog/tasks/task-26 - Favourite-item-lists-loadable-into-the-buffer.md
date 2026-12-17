---
id: TASK-26
title: Favourite item lists, loadable into the buffer
status: To Do
assignee: []
created_date: '2026-12-16T19:01:42Z'
updated_date: '2026-12-16T23:17:47Z'
labels:
  - backend
  - frontend
milestone: m-4
dependencies:
  - TASK-49
type: feature
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's idea (2026-12-12): one or several named lists of favourite items (a set to gather, the gear of a build, the runes of a runeword), to which an item is added from its row, its card or the buffer; each list can be put in the move buffer in one action, so that its items are ready to be moved. Possible since the item move was merged (2026-12-13, TASK-8).

To decide with the user before any development:
- what a list holds: references to precise items (like the buffer: file, identifier, content hash; an item moved, traded or destroyed then has to be found again or reported missing) or descriptions to look for (a unique, a set item, a rune, matching any copy);
- where the lists live (a file of the data folder, next to move-buffer.json) and where they are managed (a panel of the Transfer tab, a filter of the Items tab, both);
- "put in the buffer": add to the current buffer or replace it, and what to do with the items already there or missing.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

| Date | Decision | By |
|---|---|---|
| 2026-12-16 | A list holds precise items, keyed by their game identifier (TASK-49); compact items (no identifier) cannot be favourites | user |
| 2026-12-16 | Each list is its own file in a `favourites/` folder of the data folder (`favourites/<list name>.json`) | user |
| 2026-12-16 | An item not found any more stays in its list, greyed with "Not found"; ✕ removes it | user |
| 2026-12-16 | An identifier held by several items shows every copy (×N, duplicated identifier); "Put in the buffer" takes the first one and says so | user |
| 2026-12-16 | "Put in the buffer" adds the found items to the current buffer, skips those already in it, reports the others; the list is unchanged | user |
| 2026-12-16 | The lists are managed in a collapsible Favourites panel of the Transfer tab, under the buffer, collapsed by default | user |
| 2026-12-16 | An item is added to a list with a ★ button at the end of its row (sheets, Items results), the same menu on the item card, and "Add to a list…" in the pick bar | user |
| 2026-12-16 | Depends on TASK-49 (the game identifier as the item id), done first on its own branch | user |

### Increments (proposal, to be revised after TASK-49)

| # | Agent | Content | State |
|---|---|---|---|
| B1 | rust-developer | model of the named lists (create, rename, delete, add, remove), entries by game identifier | to do |
| B2 | rust-developer | port and JSON store: one file per list in `favourites/` of the data folder | to do |
| B3 | rust-developer | use cases and DTO: lists with their entries resolved through the snapshot (found, copies, not found kept) | to do |
| B5 | rust-developer | "Put in the buffer": adds the found items, skips those already there, reports the others | to do |
| B6 | rust-developer | routes `/api/favourites`, contract, golden files | to do |
| F1 | frontend-developer | `api.ts` types and client | to do |
| F2 | frontend-developer | collapsible Favourites panel under the buffer (list ▾, new, ✎, 🗑, tiles, not found greyed, ✕, put in the buffer) | to do |
| F3 | frontend-developer | ★ button at the end of a row, menu of the lists to tick, "New list…" | to do |
| F4 | frontend-developer | the same ★ menu on the item card | to do |
| F5 | frontend-developer | "Add to a list…" in the pick bar | to do |
| D1 | orchestrator | documentation, user guide, screenshots, PDF | to do |
<!-- SECTION:NOTES:END -->
