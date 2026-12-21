---
id: TASK-49
title: 'Refactor: the game identifier as the item id'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-16T20:12:37Z'
updated_date: '2026-12-17T08:43:15Z'
labels:
  - backend
  - frontend
milestone: m-4
dependencies: []
references:
  - item-key
  - item-keys
  - duplicatemark
modified_files:
  - backend/crates/d2r-app/src/item_move/item_key.rs
  - backend/crates/d2r-app/src/item_move.rs
  - frontend/src/api.ts
  - frontend/src/components/ItemsView.test.ts
  - frontend/src/components/ItemMoveDialog.test.ts
  - frontend/src/components/MoveView.test.ts
  - frontend/src/components/OwnerPanel.test.ts
  - .groma/systems/d2rsavemanager/containers/backend/components/item-key.md
  - backend/crates/d2r-app/src/error_messages.rs
  - backend/crates/d2r-app/src/error_messages/buffer.rs
  - backend/crates/d2r-app/src/error_messages/item_move.rs
  - backend/crates/d2r-app/src/export/grouping.rs
  - backend/crates/d2r-app/src/export/inventory.rs
  - backend/crates/d2r-app/src/export/rows.rs
  - backend/crates/d2r-app/src/facade.rs
  - backend/crates/d2r-app/src/facade/tests.rs
  - backend/crates/d2r-app/src/inbound/buffer_commands.rs
  - backend/crates/d2r-app/src/inbound/move_commands.rs
  - backend/crates/d2r-app/src/item_move/buffer.rs
  - backend/crates/d2r-app/src/item_move/item_id.rs
  - backend/crates/d2r-app/src/item_move/move_service.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests/potions.rs
  - backend/crates/d2r-app/src/models/buffer.rs
  - backend/crates/d2r-app/src/models/items.rs
  - backend/crates/d2r-app/src/scan.rs
  - backend/crates/d2r-app/src/scan/character_scan.rs
  - backend/crates/d2r-app/src/scan/item_keys.rs
  - backend/crates/d2r-app/src/scan/item_search.rs
  - backend/crates/d2r-app/src/scan/read_queries.rs
  - backend/crates/d2r-app/src/scan/search_index.rs
  - backend/crates/d2r-app/src/scan/snapshot.rs
  - backend/crates/d2r-app/src/scan/stash_scan.rs
  - backend/crates/d2r-app/tests/grid_occupancy.rs
  - backend/crates/d2r-core/translations/en.json
  - backend/crates/d2r-core/translations/fr.json
  - backend/crates/d2r-http/src/api_error.rs
  - backend/crates/d2r-http/src/fakes.rs
  - backend/crates/d2r-http/src/fakes/buffer_commands.rs
  - backend/crates/d2r-http/src/fakes/move_commands.rs
  - backend/crates/d2r-http/src/router/buffer.rs
  - backend/crates/d2r-http/src/router/buffer/tests.rs
  - backend/crates/d2r-http/src/router/export/tests.rs
  - backend/crates/d2r-http/src/router/item_move.rs
  - backend/crates/d2r-http/src/router/item_move/tests.rs
  - backend/crates/d2r-http/src/router/item_move/tests/series.rs
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-http/src/views/of_snapshot.rs
  - backend/crates/d2r-http/src/views/saves.rs
  - backend/crates/d2r-server/src/services.rs
  - backend/testdata/openapi.yaml
  - backend/testdata/golden/api/
  - .groma/systems/d2rsavemanager/containers/backend/components/item-keys.md
  - frontend/src/components/BufferPanel.test.ts
  - frontend/src/components/BufferPanel.vue
  - frontend/src/components/BufferToggle.test.ts
  - frontend/src/components/BufferToggle.vue
  - frontend/src/components/CharacterDetail.test.ts
  - frontend/src/components/CharacterDetail.vue
  - frontend/src/components/CharacterLayout.vue
  - frontend/src/components/DuplicateMark.test.ts
  - frontend/src/components/DuplicateMark.vue
  - frontend/src/components/EquipmentDoll.test.ts
  - frontend/src/components/EquipmentDoll.vue
  - frontend/src/components/ItemGrid.test.ts
  - frontend/src/components/ItemGrid.vue
  - frontend/src/components/ItemTile.vue
  - frontend/src/components/ItemsView.vue
  - frontend/src/components/OwnerPanel.vue
  - frontend/src/components/StashDetail.test.ts
  - frontend/src/components/StashDetail.vue
  - frontend/src/itemDrag.test.ts
  - frontend/src/itemDrag.ts
  - frontend/src/locales/en.ts
  - frontend/src/locales/fr.ts
  - frontend/src/moveBuffer.test.ts
  - frontend/src/style.css
  - >-
    .groma/systems/d2rsavemanager/containers/frontend/components/duplicatemark.md
  - doc/technical/openapi.yaml
  - doc/technical/data-model.md
  - doc/technical/api.md
  - doc/functional/business-rules.md
  - doc/functional/functional-specification.md
  - doc/technical/architecture.md
  - doc/technical/frontend.md
  - doc/technical/ui-design.md
  - doc/development/testing.md
type: refactor
ordinal: 57000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User decision (2026-12-16, while preparing the favourite lists, TASK-26): the item id exchanged between the front end and the backend becomes the identifier the game gives a complete item when it is created (32 bits, never changed), instead of `<owner>#<number of the item in its file>`, which changes when the file is rewritten. Compact items (the 109 bases with `compactsave` = 1 of `misc.txt`: runes, gems, potions, elixir, scrolls, quest items, gold, torch, ear) have no such identifier: they keep the id `<file>#<rank>` and no longer leave their file. A complete item without identifier does not occur in offline play (user, 2026-12-16).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An item with a game identifier has the id of its identifier in hexadecimal (e.g. 1a2b3c4d), the same wherever the item is
- [x] #2 When two items share a game identifier (duplicated item), each copy has the id <file>#<identifier> and is marked as a duplicated identifier in the interface
- [x] #3 A compact item keeps the id <file>#<rank>
- [x] #4 A compact item moves only inside its own file: between the inventory, the personal stash and the cube of its character, or between the tabs of its shared stash; any other destination is refused with a message
- [x] #5 A compact item has no buffer button and cannot be put in the buffer
- [x] #6 Every item route (lists, sheets, search, move, preview, buffer) takes and returns the new id; contract, golden files and documentation updated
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
### Item id forms

| Item | Id | Example |
|---|---|---|
| Game identifier held once among the saves of the scan | 8 lower-case hexadecimal digits | `1a2b3c4d` |
| Game identifier held by several saves (duplicated item) | `<folder>/<name>#<8 hex digits>` | `/Lydia#1a2b3c4d` |
| Game identifier held twice by its own save | `<folder>/<name>#<rank>` | `/Lydia#12` |
| Compact item (no game identifier) | `<folder>/<name>#<rank>` | `/Lydia#12` |

### Increments

| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
|---|---|---|---|---|---|---|
| 1 | R1 | rust-developer | `d2r-app` `item_move/item_key.rs`: `ItemKey` (`Game`, `Duplicate`, `Compact`), `parse` and `Display` of the three forms, round trip; 6 tests | 71f8711 / 9dc1346 | GATES OK | done |
| 1 | F1 | frontend-developer | `api.ts`: `ItemRecord.compact` and `duplicateId` (hidden items inherit them); test fixtures | f2554b2 / 1bea06b | 1261 tests, 100% | done |
| 2 | R2 | rust-developer | `scan/item_keys.rs` `ItemKeys` in the snapshot, built before the items are described from every top-level item of every readable save; `ItemRecord.id`, `compact`, `duplicateId`; `BufferedItem.duplicateId`; golden request bodies rewritten | b9576e0 / a43733f | GATES OK, 2311 tests | done |
| 2 | R3 | rust-developer | move, preview, series and buffer take an `ItemKey`, resolved by the facade through the snapshot; unknown key 404 `NOT_FOUND`; contract `openapi.yaml` | b9576e0 / a43733f | (with R2) | done |
| 2 | R4 | rust-developer | compact rule: `COMPACT_ITEM_STAYS_IN_FILE` (move out of its save, each item of a series) and `COMPACT_ITEM_NOT_BUFFERABLE`, 409, one message en / fr; checked after the Horadric Cube rules, before the hidden item rule | bede8f7 / a43733f | (with R2) | done |
| 2 | R5 | rust-developer | same identifier twice in one save: each copy `<folder>/<name>#<rank>`, `duplicateId` true, `compact` false, movable (user decision) | 4357cd6 / a43733f | (with R2) | done |
| 2 | F2 | frontend-developer | no buffer button on a compact item; buffer panel does not offer its drop; red footprint on another owner (`itemDrag.stayIn`, `outOfFile`, prop `owner`); `DuplicateMark` orange ⧉ on rows, layout tiles and buffer tiles; `--duplicate` | 313069a / 8bf84a3 | 1279 tests, 100% | done |
| 3 | F3 | frontend-developer | ⧉ on the banner of a group of copies of the Items tab (user decision) | 6633490 / ade1d94 | 1280 tests, 100% | done |
| 3 | D1 | orchestrator | documentation: openapi.yaml, data-model, api, business-rules, functional-specification (RG-DEP-19), architecture, frontend, ui-design, testing | 83a5324, 7d0a891 | — | done |
| 3 | C1 | orchestrator | check on a copy of the user's saves (port 18192): 2868 items, 6 marked ⧉ on 3 identifiers | — | — | done |
| 4 | D2 | orchestrator | user guide (compact items, ⧉ mark, two troubleshooting entries), PDF regenerated; screenshots unchanged (no duplicated identifier in the reference saves, their compact items all in the Runes and Gems tabs, which had no buffer button already) | 037ab45 | — | done |
| 4 | V1 | runners | final check of the branch: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build` | — | GATES OK, 2311 Rust tests, openapi.yaml copies identical; 1280 front tests, 100%, build OK | done |
| 4 | M1 | orchestrator | merge into `main` (`--no-ff`), push, branch deleted, task Done (user: "merge", 2026-12-17) | — / 355ab22 | GATES OK, 2311 Rust tests; front 1280/1280, 100%, build OK (one intermittent failure under load, not reproduced in 5 isolated runs and a full rerun) | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

| Date | Decision | By |
|---|---|---|
| 2026-12-16 | The item id exchanged between the front end and the backend is the identifier the game gives a complete item when it creates it, everywhere (not only for the favourites) | user |
| 2026-12-16 | Done before the favourite lists (TASK-26), on its own branch `feature/game-item-id` | user |
| 2026-12-16 | Compact items (the 109 bases with `compactsave` = 1 of `misc.txt`) move only inside their own save: their character, or the tabs of their shared stash; never into the buffer | user |
| 2026-12-16 | A compact item keeps the id `<folder>/<name>#<rank>` | user |
| 2026-12-16 | A complete item without identifier does not occur in offline play | user |
| 2026-12-16 | Duplicated identifier: the id is qualified by the file, `<folder>/<name>#<identifier>` | user |
| 2026-12-16 | Same identifier twice in one save: each copy is `<folder>/<name>#<rank>`, movable | user |
| 2026-12-16 | Refusal message of a compact item: "The item cannot be moved out of its character." / "L'objet n'est pas déplaçable hors du personnage.", for the move and the buffer | user |
| 2026-12-16 | Duplicated identifier mark: orange ⧉ badge with a tooltip; also on the buffer tiles | user |
| 2026-12-17 | The ⧉ mark also on the banner of a group of copies | user |
| 2026-12-17 | Two copies of one character must not exist: follow-up task TASK-50 | user |
| 2026-12-17 | The items found ⧉ in the user's saves (Eikard / Eikrop, two Eternity with identifier 0) stay as they are | user |
| 2026-12-16 | `ItemKey` is `pub`, like its neighbour `item_id` | orchestrator |
| 2026-12-16 | A duplicate is counted over every top-level item of every readable save (mercenary, corpses, golem, belt, materials tab included; socketed items not counted) | developer, accepted |
| 2026-12-16 | The compact rule is checked before the hidden item rule: a potion to a shared stash is refused even when the miscellaneous items are shown | developer, accepted |
| 2026-12-16 | A compact item is not offered to the buffer panel (no outline, no drop, no server call) | developer, accepted |

### Changed behaviour and golden files

| Case | Before | After |
|---|---|---|
| Request bodies of 46 golden files (en, fr) | `<folder>/<name>#<n>` | the new ids |
| `error-item-move-unknown-character` / `-folder` | an item of an unknown owner | a valid item (`f4a3bc82`) to an unknown destination, same answer |
| `error-buffer-unknown-folder` | "Character not found: Lydia" | 404 `NOT_FOUND` "Item not found in the save." |

### Check on a copy of the user's saves (2026-12-17)

| Identifier | Item | Where |
|---|---|---|
| `bb558fa6` | Fine Small Charm of Sustenance | inventory of Eikard, inventory of Eikrop |
| `ae68537b` | Spirit | secondary weapon of Eikard and of Eikrop |
| `00000000` | Eternity | right hand of Valhara, mercenary of Picsou |

### Checks on `main` after the merge (2026-12-17)

| Check | Result |
|---|---|
| `cargo xtask verify --without-mutants` | GATES OK, 2311 tests passed, 1 ignored (`measure_scan`); `openapi.yaml` copies identical |
| `npm run test:coverage` (first run, machine loaded by the Rust check and `groma lint`) | 1279/1280: `CharacterDetail.test.ts` « lit le tampon à l'ouverture de la fiche… », row `Jah` not yet rendered |
| `CharacterDetail.test.ts` alone, 5 runs | 139/139 each time |
| `npm run test:coverage` (rerun) | 1280/1280, 100% lines and branches, gate without gap |
| `npm run build` | vue-tsc and vite build OK |
| `groma scan` | 0 created, 66 refreshed, `.groma/` unchanged |
| `groma lint` | 11 possible duplicates, all older than TASK-49 |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The item id exchanged between the front end and the backend is now the game identifier of a complete item (8 hexadecimal digits), the same wherever the item moves; a duplicated identifier is qualified by its file and marked with an orange ⧉ (rows, tiles, buffer tiles, group banners); compact items (runes, gems, potions, scrolls, quest items, ears…) keep `<file>#<rank>`, move only inside their own save and never go into the buffer (`COMPACT_ITEM_STAYS_IN_FILE`, `COMPACT_ITEM_NOT_BUFFERABLE`, RG-DEP-19). Every item route, the contract, the golden files, the documentation and the user guide (and its PDF) are updated. Merged into `main` by 355ab22 (`--no-ff`), runners green on the merged result; ships in release 1.5. Follow-ups: TASK-26 (favourite lists, unblocked), TASK-50 (one copy of a character at a time). Risk: one front-end test (`CharacterDetail.test.ts`, buffer read at sheet opening) failed once under heavy load and was not reproduced.
<!-- SECTION:FINAL_SUMMARY:END -->
