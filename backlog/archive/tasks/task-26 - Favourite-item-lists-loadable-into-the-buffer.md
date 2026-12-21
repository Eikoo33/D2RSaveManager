---
id: TASK-26
title: Favourite item lists, loadable into the buffer
status: Done
assignee:
  - '@claude'
created_date: '2026-12-16T19:01:42Z'
updated_date: '2026-12-17T15:47:22Z'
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

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Named lists are created, renamed and deleted in Transfer › Favourites; names follow the Windows name rules (backup allowed), unique regardless of case, sorted by name
- [x] #2 Each list is its own file favourites/<name>.json of the data folder, and survives a restart of the application
- [x] #3 An item is added to a list from + at the end of its row, from the pick bar, or from the search field of the Favourites sub-tab; its card shows the lists it is in (read only); a compact or hidden item cannot be added
- [x] #4 ★ is full and gold when the item is in a list, its tooltip names the lists, and a click opens Transfer › Favourites on those lists
- [x] #5 An item no longer in the saves stays in its list, greyed with Not found, with its name and image; ✕ removes it
- [x] #6 A duplicated identifier shows every copy (×N); Put in the buffer takes the first copy and says so
- [x] #7 Put in the buffer adds the found items to the current buffer, skips those already there, reports the others, and leaves the list unchanged
- [x] #8 The collapsible Favourites panel under the buffer of Transfer › Move shows a list and puts it in the buffer
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Contract (orchestrator, 2026-12-17)

**Storage** (data folder, next to `move-buffer.json`): `favourites/<list name>.json`, one file per list, written like the other files of the data folder (temporary file then rename). Content: `{ "name": "<list name as typed>", "entries": [FavouriteEntry, …] }`, entries in the order they were added. An unreadable file is logged and skipped (never deleted).

**Stored entry** `FavouriteEntry` (snapshot taken when the item is added, in the item language of that moment): `id` (game identifier, 8 lower-case hexadecimal digits), `name`, `baseName`, `quality`, `code`, `category`, `graphic`, `uniqueId`, `setItemId`, `invWidth`, `invHeight`.

**List names**: the Windows name rules (`d2r_core` `validate_windows_name`: trimmed, 1 to 80 UTF-16 units, Windows-valid, not a reserved device name; `backup` allowed, user decision), unique regardless of case; lists sorted by name, regardless of case.

**DTO** `FavouritesView { lists: FavouriteList[] }`, `FavouriteList { name, entries: FavouriteItem[] }`, `FavouriteItem` = the stored entry + `copies: ItemRecord[]` (the listed items of the last scan holding that game identifier: 0 = not found, 1, or several = duplicated identifier; hidden items are not listed so not counted).

**Routes** (every write answers the whole `FavouritesView`, like the buffer):

| Method | Path | Body / query | Errors |
|---|---|---|---|
| GET | `/api/favourites` | — | — |
| POST | `/api/favourites` | `{ name }` → **201** | 400 `BAD_REQUEST` invalid name; 409 `FAVOURITE_LIST_EXISTS` |
| PATCH | `/api/favourites/{name}` | `{ newName }` | 404 `NOT_FOUND`; 400; 409 `FAVOURITE_LIST_EXISTS` (a case-only rename is allowed) |
| DELETE | `/api/favourites/{name}` | — | 404 |
| POST | `/api/favourites/{name}/items` | `{ itemId }` (any API item id: `1a2b3c4d`, `<file>#<hex>` of a duplicated identifier) | 404 list or item; 409 `COMPACT_ITEM_NOT_FAVOURITE`, `HIDDEN_ITEM_NOT_FAVOURITE`; an item already in the list changes nothing |
| DELETE | `/api/favourites/{name}/items/{id}` | `id` = game identifier | 404 |
| POST | `/api/favourites/{name}/buffer` | — → `{ favourites: FavouritesView, buffer: BufferView, added: string[], alreadyInBuffer: string[], notFound: string[], firstCopyOnly: string[] }` (names) | 404; `GAME_RUNNING` never (the buffer writes no save) |

### Increments

| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
|---|---|---|---|---|---|---|
| 1 | B1 | rust-developer | `d2r-app` `favourites/`: model (lists, stored entries), name rules, port `FavouritesStore` (list, save, rename, delete), use cases create / rename / delete / add / remove, fake store, translations of the errors | 7a53e4f / 933a73f | GATES OK, 2346 tests | done |
| 2 | B1b | rust-developer | the name `backup` accepted for a list (Windows rules only), archive folders unchanged | de6e791 / f738a76 | GATES OK | done |
| 1 | F1 | frontend-developer | `api.ts` types and client of the contract; Transfer tab in two sub-tabs **Move** (today's screen, default) and **Favourites** (empty view for now), keys `transfer.*` | 3740b08 / 90571e6 | 1301 tests, 100%, build OK | done |
| 1 | B4a | rust-developer | `BufferService`: several items added in one call, one load and one save, each item with its outcome (added, already in the buffer, refused with its reason); `add_item` shares its path | 5859659 / 74ec9f4 | GATES OK, 2324 tests | done |
| 1 | F3a | frontend-developer | `FavouriteButtons` component, alone: ★ (full gold when in a list, tooltip naming the lists, emits `open`) and + (menu of the lists to tick, "New list…") | d5cc738 / 253aaff | green, 100%, build OK | done |
| 1 | F5a | frontend-developer | `ItemSearchPicker` component, alone: search field on the engine of the Items tab, copies one by one, + emitting the item, reasons to disable it | 982059e / 4bec09e | green, 100%, build OK | done |
| 2 | B2 | rust-developer | `d2r-infra` `JsonFavouritesStore`: `favourites/` folder of the data folder, one file per list, unreadable file logged and skipped | 4fb8009, a037e13 / 22cb3c9 | GATES OK | done |
| 2 | B3 | rust-developer | resolution through the snapshot: `FavouritesView` with the copies of each entry; add refused for a compact or hidden item; snapshot of the entry taken from the described item | 2dfd4bd, ba92649 / 51c32d2 | GATES OK | done |
| 2 | F2 | frontend-developer | Favourites sub-tab: lists on the left (new, ✎ rename, 🗑 delete), entries of the chosen list (tiles or rows, not found greyed "Not found", ×N copies, ✕ remove), card of the hovered item, "Put in the buffer" | de107f8, b0091a7 / 0c13cba | green, 100%, build OK | done |
| 2 | F3b | frontend-developer | `FavouriteButtons` wired at the end of the item rows (sheets, Items tab) through `ItemFavourites` and the shared module `favourites.ts`: ★ opens Transfer › Favourites on the lists of the item, + adds / removes / creates | 44b2c41, 06de0f2 / 52d75cf | 1380 tests, 100%, build OK | done |
| 3 | B4b | rust-developer | "Put in the buffer" of a list through B4a: found items added, already there skipped, not found (or refused) reported, first copy of a duplicated identifier taken and reported; list unchanged | 3d38cd2 / cb48d14 | GATES OK, 2395 tests | done |
| 3 | B5 | rust-developer | routes `/api/favourites…`, error codes, contract `openapi.yaml`, golden files (18 cases per language) | f2831b7 / cb48d14 | GATES OK, 2395 tests | done |
| 3 | F4 | frontend-developer | collapsible Favourites panel under the buffer in Move (list choice, tiles, put in the buffer), collapsed by default; FavouritesView on the shared module | 8edacd6 / fa33892 | 1395 tests, 100%, build OK | done |
| 3 | F5b | frontend-developer | `ItemSearchPicker` in the Favourites sub-tab, + adds to the list shown | c1a48ad / 0251822 | green, 100%, build OK | done |
| 3 | F6 | frontend-developer | "Add to a list…" in the pick bar (menu `FavouriteListMenu` shared with +); duplicate key `itemPicker.compact` removed; lists read once whatever the number of views | 7c4ff95, 29a006a, 0e91087 / d293d58 | 1406 tests, 100%, build OK | done |
| 4 | B6 | rust-developer | adding an item: the list looked up before the item (unknown list → NOT_FOUND whatever the item); removing an entry: identifier compared regardless of ASCII case | 078fc56 / 8be9da8 | GATES OK, 2398 tests | done |
| 4 | F7 | frontend-developer | read-only line "★ In: <lists>" at the end of the item card (user decision: the card follows the hover, so no buttons on it); a list read failure shown once (toast); Put in the buffer of the sub-tab disabled when no item is found | 342b40c / c013812 | 1408 tests, 100%, build OK | done |
| 5 | D1 | orchestrator | documentation: functional-specification, business-rules, api, openapi, data-model, storage, architecture, frontend, ui-design, golden README (testing after V1) | 3319f88 / 2ffaac8, 526cff3 / a9b1021, 481a8d7 | — | done (testing.md after V1) |
| 5 | D2 | orchestrator | user guide, screenshots (Transfer › Favourites), PDF | 20b07cc / a3f016b | — | done |
| 5 | V1 | runners | final check of the branch | b3700a8 | GATES OK 2398; front 1408, 100%, build OK | done |
| 6 | B7 | rust-developer | favourites refreshed after every scan (`RecordedScans::after_each_scan`): stored snapshot updated from the first copy, `lastSeen` (last known location) kept; only the changed lists saved, a failure logged; the view refreshes in memory; golden files and contract with `lastSeen` | 8f4d864 / b7390b4 | GATES OK, 2406 tests, cmp identical | done |
| 6 | F8a | frontend-developer | screenshot defects: archive folder in the search results (`recordPlace`), quality colour of the names (global `.item-name`), readable ✎ / 🗑 / ▸▾ and new-list field; location under the name in the panel tiles | b1f7aa0 / 54a176a | 1414 tests, 100%, build OK | done |
| 6 | F8b | frontend-developer | `FavouriteMark` ★ wherever `BufferMark` is shown (tiles of the layouts, rows, ★×N on group rows); no marks on a backup sheet (`readOnly`); SVG chevron of the group rows (stray comma) | 13269a0 / ed3fba0 | 1423 tests, 100%, build OK | done |
| 6 | D3 | orchestrator | documentation of B7 / F8: ui-design, frontend, architecture, functional-specification (EF-FAV-02/03/04, EF-DEP-05, EF-RST-02) | 31c18a6 / 6b63da1 | — | done |
| 7 | F9 | frontend-developer | "Not found" entries show their last known location (`lastSeen`, `notFoundText`, `locationLabel`) | f581060 / 2f5e93a | 1437 tests, 100%, build OK | done |
| 7 | D2b | orchestrator | user guide (★ mark, refresh after each scan, last known place), eight screenshots retaken, PDF; frontend, ui-design and functional-specification for F9 | 7c2fbd1 / e08d6bd | — | done |
| 7 | V2 | runners | final check of the branch after wave 6-7 | 21935c7 (testing.md) | GATES OK, 2406 passed, 1 ignored, cmp identical; front 81 files, 1437 tests, 100%, build OK | done |
| 8 | G1 | orchestrator | groma scan, lint and curation of the 19 favourites components (3 components, relationships, 2 flows) | 3dd6338, a1a2f5c | — | done |
| 8 | R1 | rust-developer | `ApiError::logging_failure`: one refusal helper for the buffer, favourites and item move routers (duplicate found by groma lint) | 796b04a / e65f6eb | GATES OK, 2408 tests, golden unchanged | done |
| 8 | F10 | frontend-developer | a click on a search result of the Favourites sub-tab opens the list menu (no +, only compact items disabled), hover shows the card; "★ Favourite lists" box under every item card (line removed from the card) | f4bf43a / 01f7952 | 1447 tests, 100%, build OK | done |
| 8 | D2c | orchestrator | item-search.png retaken with the lists box, PDF | e26a615 / 825adbf | — | done |
| 8 | B8 | rust-developer | an item in several lists is found in each of them (the view consumed the copies of the first list) | 90d70e3 / f11c559 | GATES OK, 2410 tests, golden unchanged | done |
| 8 | F11 | frontend-developer | Transfer tab centred like Backups: sub-tab bar and Favourites at 1180 px, Move at 1600 px (`.centred-page`) | 12d5525 / b6738f8 | 1449 tests, 100%, build OK | done |
| 8 | D2d | orchestrator | Transfer screenshots (favourites.png, transfer.png) after F10, B8, F11; PDF | 9437345 / c00a123 | — | done |
| 8 | V3 | runners | final check of the branch | c00a123 | GATES OK, 2410 passed, 1 ignored, golden unchanged, cmp identical; front 82 files, 1449 tests, 100%, build OK | done |
| 9 | F12 | frontend-developer | Move content back to full width (sub-tab bar and Favourites stay centred at 1180 px); Favourite lists box after the size line; card column of Move and Favourites ends with its content and sticks at the top | 13a1474, 2126074, b580341 / b00a69c | 1449 tests, 100%, build OK | done |
| 9 | D2e | orchestrator | item-search.png and transfer.png retaken, card column checked on screen (ends with its content, stays at the top while scrolling), PDF | bc99f5d / 7aa7b89 | — | done |
| 9 | V4 | runners | final check after F12 (front; backend unchanged since V3) | 7aa7b89 | front 82 files, 1449 tests, 100%, build OK | done |
| 10 | F13 | frontend-developer | a click on a search result of the Favourites sub-tab adds it directly to the shown list (no menu); a result already in it marked "✓ Already in the list", not greyed | 25fb673 / 659b8e4 | 1447 tests, 100%, build OK | done |
| 10 | F14 | frontend-developer | Favourites panel tiles laid out like the buffer tiles (`ItemTile`, shared `.tile-grid`: size, image, font, owner and place on their own lines), no ✕ | f5b4e20, c823cfb / d469712 | 1448 tests (with F13), 100%, build OK | done |
| 10 | D2f | orchestrator | favourites.png and transfer.png retaken, favourites caption rewritten, PDF | 197c07f / 6890aed | — | done |
| 10 | V5 | runners | final front check after F13 / F14 (backend unchanged since V3) | 64fa825 | front 82 files, 1448 tests, 100%, build OK | done |
| 11 | M1 | orchestrator | merge into `main`, runners on the merged result, groma scan, push of `main`, branch deleted | 5c8f41e | GATES OK, 2410 passed, 1 ignored, cmp identical; front 82 files, 1448 tests, 100%, build OK | done |
<!-- SECTION:PLAN:END -->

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
| 2026-12-17 | A stored entry keeps a snapshot for the "Not found" display: name, base, quality, image (code, category, graphic, unique, set item) and size | user |
| 2026-12-17 | List names follow the rules of the archive folder names, unique regardless of case, lists sorted by name; then the Windows name rules only, `backup` allowed | user |
| 2026-12-17 | ★ full and gold when the item is in at least one list, its tooltip naming the lists | user |
| 2026-12-17 | Hidden items cannot be favourites, like the buffer; compact items neither | user |
| 2026-12-17 | The Transfer tab gets two sub-tabs, **Move** (default) and **Favourites**: consult the lists, delete them, remove items, add items; the Favourites panel under the buffer stays in Move | user (replaces the panel as the only place, decision of 2026-12-16) |
| 2026-12-17 | Two buttons at the end of a row: ★ opens Transfer › Favourites on the lists of the item; **+** opens the menu of the lists to tick | user (replaces the ★ menu of 2026-12-16) |
| 2026-12-17 | Items are added in the Favourites sub-tab through a search field (engine of the Items tab), "+" on each result | user |
| 2026-12-17 | The API contract (routes, DTO, storage, error codes) is fixed first so that the backend and the front end advance in parallel | orchestrator |
| 2026-12-17 | A list may be named "backup": only the Windows rules apply to list names | user |
| 2026-12-17 | The name of an unreadable list file stays taken (never overwritten); a folder `favourites/` that cannot be listed is an error, an absent one means no list | developer, accepted by the orchestrator |
| 2026-12-17 | ★ and + stay visible on a compact or hidden item, disabled, tooltip "Cannot be a favourite" | developer, accepted by the orchestrator |
| 2026-12-17 | The search field searches nothing while empty, shows the first page (20 items) copy by copy, owners as plain text | developer, accepted by the orchestrator |
| 2026-12-17 | The item card follows the hover, so it gets no ★ / + buttons: a read-only line "★ In: <lists>" instead (F7) | user |
| 2026-12-17 | A favourite list put in the buffer reports a refused item in notFound, without its reason (no fifth list) | orchestrator |
| 2026-12-17 | `followFavourites` reads the lists once when the first view mounts, then on each new scan while a view is open | orchestrator |
| 2026-12-17 | Adding an item looks up the list before checking the item; removing an entry compares the identifier regardless of ASCII case | orchestrator |
| 2026-12-17 | A failure to read the lists is an error toast only; Put in the buffer is disabled when no item of the list is found, in the sub-tab as in the panel | orchestrator |
| 2026-12-17 | An unreadable list file keeps its name taken and cannot be renamed nor deleted from the interface (by hand in `favourites/`); a hand-edited list file is read leniently (unknown field ignored) | orchestrator, reported to the user |
| 2026-12-17 | Screenshot defects fixed before the merge: archive folder in the search results, quality colour of the names, small controls, stray comma of the group rows | user |
| 2026-12-17 | The favourite is updated from the item found, and we must always know where the item is: snapshot refreshed from the first copy, last known location kept and shown | user |
| 2026-12-17 | A small ★ on the item image in the layouts when it is in at least one list, done like the buffer mark | user |
| 2026-12-17 | The favourites are refreshed after every scan (not only when the view is built), so the last known location follows the saves in real time; only the lists that changed are saved | user |
| 2026-12-17 | No buffer nor favourite mark on a backup sheet (read-only layout): the buffer mark leaves the backup tiles | orchestrator, accepted by the user |
| 2026-12-17 | Equipment places are named like the doll ("Equipment — Head", "Belt"); a shared stash is named by its owner name | orchestrator |
| 2026-12-17 | The duplicated refusal helper of the routers (groma lint) is fixed before the merge (R1) | user |
| 2026-12-17 | A click on a search result of the Favourites sub-tab opens the menu of the lists to tick; no + button; a result already in a list is not greyed (a favourite is only a reference, the same one may be in several lists); hover shows its card on the right | user |
| 2026-12-17 | The lists of an item leave the card: a separate box under it lists every list the item is in | user |
| 2026-12-17 | The lists box: card frame, more compact; its title in the interface language; the search results scroll with the page | developer, reported to the user |
| 2026-12-17 | The Transfer tab gets the ergonomics of Backups: centred, Favourites and the bar at 1180 px, Move wider (1600 px) to keep its two layouts side by side | user (widths), developer (1600 px) |
| 2026-12-17 | Move goes back to its full width; the sub-tab bar stays centred at 1180 px on both sub-tabs, Favourites too | user (replaces the 1600 px of Move) |
| 2026-12-17 | The Favourite lists box comes after the "Size in the inventory" line | user |
| 2026-12-17 | The card column of Move ends with its content instead of reaching the bottom of the page; it sticks at the top while the page scrolls | user |
| 2026-12-17 | A click on a search result adds it directly to the list shown (replaces the menu of F10); a result already in that list is marked ✓, not greyed, and its click does nothing | user |
| 2026-12-17 | The Favourites panel tiles look exactly like the buffer tiles (same size, image, font, information in the same place) | user |
| 2026-12-17 | Panel tiles: no ✕ (removal in the sub-tab), the panel grows with its list, a missing entry shows "Not found — last seen: <owner>" then its place on line 3 | developer, reported to the user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Favourite item lists, loadable into the buffer, merged into main by 5c8f41e (feature/favourite-lists), shipped in release 1.5 (milestone m-4).

- Named lists (one file per list in favourites/ of the data folder, Windows name rules, backup allowed) created, renamed and deleted in the new Transfer › Favourites sub-tab; an entry is a reference by game identifier, the same item may be in several lists.
- Items added from + at the end of a row, Add to a list… of the pick bar, or a click on a result of the sub-tab search (a result already in the shown list marked ✓); compact and hidden items refused.
- ★ full and gold on rows and on layout images (★×N on group rows), a read-only Favourite lists box after the size line of the item card; ★ opens the sub-tab on the item's lists.
- Lists refreshed after every scan: snapshot updated from the first copy, last known place kept, Not found entries greyed with their last place.
- Put in the buffer from the sub-tab or the collapsible panel under the buffer of Transfer › Move (tiles like the buffer tiles): found items added, already there skipped, others reported, first copy of a duplicated identifier taken.
- Favourites sub-tab centred at 1180 px like Backups; d2r-http routers share one refusal helper (found by groma lint).
- Checks on the merged result: cargo xtask verify --without-mutants GATES OK (2410 passed, 1 ignored), npm run test:coverage 1448 tests 100% and build OK; golden files 18 cases per language, contract at 344 exchanges.
- Follow-up outside this task: TASK-51 (card column of the stash sheet).
<!-- SECTION:FINAL_SUMMARY:END -->
