---
id: TASK-49
title: 'Refactor: the game identifier as the item id'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-16T20:12:37Z'
updated_date: '2026-12-16T20:38:30Z'
labels:
  - backend
  - frontend
milestone: m-4
dependencies: []
references:
  - item-key
modified_files:
  - backend/crates/d2r-app/src/item_move/item_key.rs
  - backend/crates/d2r-app/src/item_move.rs
  - frontend/src/api.ts
  - frontend/src/components/ItemsView.test.ts
  - frontend/src/components/ItemMoveDialog.test.ts
  - frontend/src/components/MoveView.test.ts
  - frontend/src/components/OwnerPanel.test.ts
  - .groma/systems/d2rsavemanager/containers/backend/components/item-key.md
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
<!-- SECTION:NOTES:END -->
