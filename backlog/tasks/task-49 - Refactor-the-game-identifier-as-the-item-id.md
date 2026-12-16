---
id: TASK-49
title: 'Refactor: the game identifier as the item id'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-16T20:12:37Z'
updated_date: '2026-12-16T23:15:49Z'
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
- [ ] #1 An item with a game identifier has the id of its identifier in hexadecimal (e.g. 1a2b3c4d), the same wherever the item is
- [ ] #2 When two items share a game identifier (duplicated item), each copy has the id <file>#<identifier> and is marked as a duplicated identifier in the interface
- [ ] #3 A compact item keeps the id <file>#<rank>
- [ ] #4 A compact item moves only inside its own file: between the inventory, the personal stash and the cube of its character, or between the tabs of its shared stash; any other destination is refused with a message
- [ ] #5 A compact item has no buffer button and cannot be put in the buffer
- [ ] #6 Every item route (lists, sheets, search, move, preview, buffer) takes and returns the new id; contract, golden files and documentation updated
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Id forms: game identifier as 8 hex digits (1a2b3c4d); duplicated identifier: <folder>/<name>#1a2b3c4d; compact item: <folder>/<name>#<rank> (decimal, as today). A duplicate is an identifier held by several items among the saves read by the scan (active and archive folders).
R1 (rust) ItemKey type: parse and write the three forms
R2 (rust) scan: ItemRecord.id by the rule, fields compact and duplicateId, golden files
R3 (rust) item routes (move, preview, series, buffer): id resolved through the scan snapshot
R4 (rust) compact rule: outside its file refused (COMPACT_ITEM_STAYS_IN_FILE); buffer refused (COMPACT_ITEM_NOT_BUFFERABLE)
F1 (front) api.ts types: compact, duplicateId
F2 (front) no buffer button on a compact item; red outline outside its file while dragging; duplicated identifier mark
Then documentation (functional-specification RG-DEP, business-rules, api, openapi, golden), user guide if visible
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
R1 done (runner green, GATES OK): ItemKey in d2r-app item_move/item_key.rs, pub like its neighbour item_id (pub(crate) would fail dead_code until R2); parse and Display of the three forms; a rank never has 8 digits, so /Lydia#00000012 reads as a duplicate.
F1 done (runner green, 1261 tests, 100%): ItemRecord.compact and duplicateId in api.ts (hiddenItems inherit them); BufferedItem unchanged for now.
Decision (user, 2026-12-16): the duplicated identifier mark is also shown on the tile of the buffer panel, so BufferedItem gets duplicateId served by the backend (R2/R3, F2).

R2, R3, R4 done (runner green, GATES OK, 2311 tests): ItemKeys (scan/item_keys.rs) in the snapshot, built in a two-phase scan from every top-level item of every readable save (mercenary, corpses, golem, belt and materials tab included; socketed items not counted); records get id, compact, duplicateId; BufferedItem.duplicateId; the facade resolves an ItemKey to the ItemId through the snapshot (unknown key: 404 NOT_FOUND); compact rule: COMPACT_ITEM_STAYS_IN_FILE and COMPACT_ITEM_NOT_BUFFERABLE (409), one message "The item cannot be moved out of its character." / "L'objet n'est pas déplaçable hors du personnage." (user text, 2026-12-16), checked before the hidden-item rule (a potion to a shared stash is refused even when misc items are shown).
Decision (user, 2026-12-16): the same identifier twice in one save: each copy gets <folder>/<name>#<rank>, duplicateId true, compact false, movable like any complete item.
Golden: request bodies use the new ids; error-item-move-unknown-character/folder now name a valid item to an unknown destination; error-buffer-unknown-folder answers 404 NOT_FOUND.

F2 done (runner green, 1279 tests, 100% lines and branches): no buffer button on a compact item (BufferToggle); a compact item is not offered to the buffer panel (no white outline, dragover not accepted); itemDrag.stayIn + outOfFile: red footprint on a grid or doll of another owner (new owner prop of ItemGrid, EquipmentDoll, passed by CharacterLayout and OwnerPanel); DuplicateMark.vue (orange ⧉, --duplicate #ff9a3c in style.css, key badge.duplicateId) after the name in rows, top left corner of layout tiles and buffer tiles (ItemTile duplicateId prop), BufferedItem.duplicateId.
Decision (user, 2026-12-17): the ⧉ mark also on the banner of a group of copies of the Items tab (F3).
Decision (user, 2026-12-17): two copies of one character must not exist; follow-up TASK-50.

F3 done (runner green, 1280 tests, 100%): ⧉ on the banner of a group of copies of the Items tab when one copy has duplicateId.
Documentation of R1 to F3 written (commits 83a5324, 7d0a891).
Check on a copy of the user's saves (2026-12-17, 2868 items): 6 items marked ⧉ on 3 identifiers (a charm and Spirit shared by Eikard and Eikrop, two Eternity with identifier 00000000); the user keeps them as they are.
Left (2026-12-17): user guide (compact items without buffer button, ⧉ mark) with its screenshots and PDF, final runners on the branch, then the merge into main when the user says the task is finished.
<!-- SECTION:NOTES:END -->
