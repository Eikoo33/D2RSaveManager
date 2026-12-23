---
id: TASK-167
title: 'Skills tab: the level of a skill shows its composition under the pointer again'
status: Done
assignee: []
created_date: '2026-12-23T17:14:07Z'
updated_date: '2026-12-23T17:34:23Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 175000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since TASK-131 (criterion 6) the level of a skill in the trees of the character sheet no longer opens its composition: it shows in the side detail only, after a click on the skill. The user misses the bubble (request of 2026-12-23) and chose in a dialog: the bubble comes back under the pointer; no pinning by a click; the side detail stays as it is. The composition is the one StatSources draws (SourcedValue shows it under the pointer for the values of the Statistics tab).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The pointer on the level of a skill of a tree, or of a skill given by the items, shows the composition of this level for the weapon set shown, as the side detail gives it
- [x] #2 A level without a source shows no bubble
- [x] #3 The bubble goes away when the pointer leaves, is not cut by the frame of the tree and does not catch the pointer
- [x] #4 A click on the skill still opens the side detail with the same composition
- [x] #5 functional-specification.md, frontend-character-sheet.md and ui-design-character-sheet.md describe the bubble, and the README of the mockup of the sheet says that the application adds it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | New `SkillLevel.vue` (the level of a skill and its bubble, content by `StatSources`, place by `floatingPlace` and `measureFloating`), used by `SkillTreesPanel.vue` for the trees and the skills given by the items; documents | 25fe9c5e, efdcb446, c7d7989d / merge of main a65b8320 | PASS on a65b8320: 3959 tests in 162 files, 100% lines (4827) and branches (3693), ledger empty, build OK | Done |
| 2 | review | doc-reviewer | Wording of frontend-character-sheet.md, functional-specification.md, ui-design-character-sheet.md, frontend.md, architecture.md; three facts sent back to the developer | be9af6d6 / merge 4e78ec12 | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The bubble comes back under the pointer; no pinning by a click, no link; the side detail stays | user |
| 2026-12-23 | The bubble opens beside the level (4 px), not under it, and stays 12 px inside the visible part of the sheet when it fits | developer, shown to the user |
| 2026-12-23 | No underline (the square is 16 px high) and the cursor of a click instead of `help`: a click on the level chooses the skill, as a click on the icon | developer, shown to the user |
| 2026-12-23 | `SourcedValue` is not reused: its click pins the detail and makes links | developer |
| 2026-12-23 | No keyboard stop on the level: the icon leads to the same composition | developer |
| 2026-12-23 | The help sentence above the trees is unchanged | developer, shown to the user |

| Check | Result |
|---|---|
| Final runner | PASS on a65b8320, head of the branch merged: 3959 tests in 162 files, 100% lines and branches, ledger empty, build OK; the commit after it holds documents only |
| Bubble not cut | proved by tests: the computation of the place with simulated measures, and style guards (no `overflow` on the trees); checked by the developer in headless Edge on `CharacterDetail` alone with invented data, at 1100, about 1440, 1920 and 2560 px, zooms 1.15 and 1.45 |
| Facts found by the reviewer | three, all right and fixed: the bubble stays whole only when it fits, the 12 px limit, the two exceptions of the click (skill already chosen, level 0) |
| Backend | not touched by the task |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge, result in the report of the orchestrator |

Not proved: the whole application with real data. A bubble too wide for either side would partly cover its own level. For TASK-147: the user guide already says "Hovering a level shows how it is made up", true again; it says "Close goes back to the summary" while the button of a skill is "← Summary".

Documents modified: functional-specification.md (RG-SKL-01, RG-SKL-03), frontend-character-sheet.md (diagram), ui-design-character-sheet.md, frontend.md, ui-design.md, architecture.md, testing.md, character-sheet-mockup/README.md. Definition of Done item 3: the user guide is updated by TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In the Skills tab of the character sheet, the pointer on the level of a skill shows the composition of this level again, in the three trees and for the skills given by the items. The bubble has no link and leaves with the pointer; a click still opens the side detail. Merge commit 4e78ec12 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
