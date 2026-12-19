---
id: TASK-83
title: 'Dead code left by the game modes: five candidates to review'
status: Done
assignee: []
created_date: '2026-12-18T23:20:01Z'
updated_date: '2026-12-19T07:23:47Z'
labels:
  - backend
  - frontend
milestone: m-9
dependencies: []
modified_files:
  - backend/crates/d2r-app/src/error_messages/item_move.rs
  - backend/crates/d2r-app/src/item_move/buffer.rs
  - backend/crates/d2r-app/src/models/saves.rs
  - backend/crates/d2r-app/src/scan/character_scan.rs
  - backend/crates/d2r-app/src/scan/homonyms.rs
  - backend/crates/d2r-app/src/scan/read_queries.rs
  - backend/crates/d2r-app/src/scan/snapshot.rs
  - backend/crates/d2r-app/src/scan/stash_scan.rs
  - backend/crates/d2r-core/src/placement/equipment.rs
  - backend/crates/d2r-core/src/scan_labels.rs
  - backend/crates/d2r-core/translations/en.json
  - backend/crates/d2r-core/translations/fr.json
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-http/src/views/of_snapshot.rs
  - backend/crates/d2r-http/src/views/saves.rs
  - backend/testdata/openapi.yaml
  - doc/functional/business-rules.md
  - doc/functional/functional-specification.md
  - doc/procedures/new-item-location.md
  - doc/technical/architecture.md
  - doc/technical/data-model.md
  - doc/technical/openapi.yaml
  - frontend/src/api.ts
  - frontend/src/components/BackupRestore.test.ts
  - frontend/src/components/CharacterCard.test.ts
  - frontend/src/components/CharacterDetail.test.ts
  - frontend/src/components/CharactersView.test.ts
  - frontend/src/components/ItemMoveDialog.test.ts
  - frontend/src/components/MoveView.test.ts
  - frontend/src/components/OwnerPanel.test.ts
  - frontend/src/freeSpace.ts
type: refactor
ordinal: 91000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Candidates found during Backlog task TASK-76, after Classic stopped being supported and shared stashes of archive folders were ignored. All five were still in the code on 2026-12-19. Nothing is removed before the user has seen this list again and said which ones go (project rule on dead code). (1) The label Classic of a game version: key gameVersion.classic of en.json and fr.json and the branch '1 =>' of game_version_label in d2r-core scan_labels.rs; a Classic character (game version 1) is dropped by the scan, so the label is never computed for a character served; goes with it: the two keys and the test case of the label. (2) The refusal EquipRefusal::SwapSlotsNeedExpansion (the second weapon set needs a Lord of Destruction character): condition in d2r-core placement/equipment.rs, key error.itemMove.equip.swapSlotsNeedExpansion (en and fr), branch of d2r-app error_messages/item_move.rs, two tests; it only fires for a character without the expansion, hence Classic, which never reaches the move; it would be missing if Classic came back. (3) The field CharacterInfo.expansion (d2r-app models/saves.rs): always true since Classic is ignored, not read by the front end; removing it changes the API contract (openapi.yaml, data-model.md, golden files). (4) The parameter folder of scan_stash (d2r-app scan/stash_scan.rs) and what carries it in scan/snapshot.rs: a shared stash is only read in the saves folder, so the value should always be empty; the least certain one: scan_stash has three callers outside the tests (the scan, the move buffer, another one in snapshot.rs), each to check before touching it. (5) The export of GRIDS in frontend/src/freeSpace.ts: the constant is only used in its own file; only the word export goes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each candidate is checked again in the code (callers, tests, contract) and the numbered list, with its evidence and what goes with it, is shown to the user, who says which ones are removed
- [x] #2 Only the candidates approved are removed, with their translation keys, tests, contract and golden files when they have some
- [x] #3 For candidate 4, every caller of scan_stash is shown to pass an empty folder before the parameter is removed
- [x] #4 The documents that name a removed item (api.md, data-model.md, openapi.yaml, business-rules.md, rules-implementation.md, procedures) are updated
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | Candidates 1 to 4 removed in the backend (label Classic, refusal SwapSlotsNeedExpansion and Slot::is_swap, field expansion of the API with contract and 34 golden files, parameter folder of scan_stash and Source.folder), documents that name them | 86bb5f49 | GATES OK, about 2666 passed, 1 ignored | Done |
| 1 | 2 | frontend-developer | Field expansion of CharacterInfo in api.ts and its test data, export of GRIDS | 6132c9ff / a3180e12 | 87 files, 1554 tests, gate without any gap, build green | Done |
| 2 | 3 | orchestrator | Merge into main 7f4ef7ba; runners on main with TASK-74: GATES OK 2666 passed 2 ignored, front 87 files 1554 tests gate without any gap build green; groma 28 findings 28 accepted 0 new | 7f4ef7ba | green | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The five candidates, checked again in the code, are all removed: (1) label Classic, (2) refusal SwapSlotsNeedExpansion, (3) field expansion of CharacterInfo and of the API, (4) parameter folder of scan_stash, (5) export of GRIDS | user |
| 2026-12-19 | Evidence for (4): scan_stash has one caller outside the tests (Walk::stash of scan/snapshot.rs; the ones of item_move/buffer.rs and of snapshot.rs line 1334 are in mod tests), and Walk::read_folder drops a shared stash of an archive folder before it is scanned, so the folder is always empty | orchestrator |

Left in place: the field expansion of d2r_save::Character (the reading of the save format, still in the parse golden files). No user guide change: nothing visible to the user.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The five candidates approved by the user are removed: the label Classic of a game version, the refusal SwapSlotsNeedExpansion (with Slot::is_swap), the field expansion of CharacterInfo (API contract, golden files, api.ts), the parameter folder of scan_stash, and the export of GRIDS. Documents: openapi.yaml, data-model.md, business-rules.md, functional-specification.md, architecture.md, new-item-location.md, testing.md. Runners green on main (GATES OK, 2666 passed, 2 ignored; front 1554 tests, coverage gate without any gap, build green); groma: 28 findings, all accepted. Merge commit 7f4ef7ba, ships in release 1.6.
<!-- SECTION:FINAL_SUMMARY:END -->
