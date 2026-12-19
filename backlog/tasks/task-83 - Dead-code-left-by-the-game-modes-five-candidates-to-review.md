---
id: TASK-83
title: 'Dead code left by the game modes: five candidates to review'
status: In Progress
assignee: []
created_date: '2026-12-18T23:20:01Z'
updated_date: '2026-12-19T06:51:44Z'
labels:
  - backend
  - frontend
milestone: m-9
dependencies: []
type: refactor
ordinal: 91000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Candidates found during Backlog task TASK-76, after Classic stopped being supported and shared stashes of archive folders were ignored. All five were still in the code on 2026-12-19. Nothing is removed before the user has seen this list again and said which ones go (project rule on dead code). (1) The label Classic of a game version: key gameVersion.classic of en.json and fr.json and the branch '1 =>' of game_version_label in d2r-core scan_labels.rs; a Classic character (game version 1) is dropped by the scan, so the label is never computed for a character served; goes with it: the two keys and the test case of the label. (2) The refusal EquipRefusal::SwapSlotsNeedExpansion (the second weapon set needs a Lord of Destruction character): condition in d2r-core placement/equipment.rs, key error.itemMove.equip.swapSlotsNeedExpansion (en and fr), branch of d2r-app error_messages/item_move.rs, two tests; it only fires for a character without the expansion, hence Classic, which never reaches the move; it would be missing if Classic came back. (3) The field CharacterInfo.expansion (d2r-app models/saves.rs): always true since Classic is ignored, not read by the front end; removing it changes the API contract (openapi.yaml, data-model.md, golden files). (4) The parameter folder of scan_stash (d2r-app scan/stash_scan.rs) and what carries it in scan/snapshot.rs: a shared stash is only read in the saves folder, so the value should always be empty; the least certain one: scan_stash has three callers outside the tests (the scan, the move buffer, another one in snapshot.rs), each to check before touching it. (5) The export of GRIDS in frontend/src/freeSpace.ts: the constant is only used in its own file; only the word export goes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each candidate is checked again in the code (callers, tests, contract) and the numbered list, with its evidence and what goes with it, is shown to the user, who says which ones are removed
- [ ] #2 Only the candidates approved are removed, with their translation keys, tests, contract and golden files when they have some
- [ ] #3 For candidate 4, every caller of scan_stash is shown to pass an empty folder before the parameter is removed
- [ ] #4 The documents that name a removed item (api.md, data-model.md, openapi.yaml, business-rules.md, rules-implementation.md, procedures) are updated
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | Candidates 1 to 4 removed in the backend (label Classic, refusal SwapSlotsNeedExpansion, field expansion of the API with contract and golden files, parameter folder of scan_stash), documents that name them | | | In progress |
| 1 | 2 | frontend-developer | Field expansion of CharacterInfo in api.ts and its test data, export of GRIDS | | | In progress |
| 2 | 3 | orchestrator | Runners on the feature branch, documents checked, merge into main, groma | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The five candidates, checked again in the code, are all removed: (1) label Classic, (2) refusal SwapSlotsNeedExpansion, (3) field expansion of CharacterInfo and of the API, (4) parameter folder of scan_stash, (5) export of GRIDS | user |
| 2026-12-19 | Evidence for (4): scan_stash has one caller outside the tests (Walk::stash of scan/snapshot.rs; the ones of item_move/buffer.rs and of snapshot.rs line 1334 are in mod tests), and Walk::read_folder drops a shared stash of an archive folder before it is scanned, so the folder is always empty | orchestrator |
<!-- SECTION:NOTES:END -->
