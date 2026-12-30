---
id: TASK-262
title: >-
  Transfer tab: the items in rounded gold tiles, with their picture without a
  frame
status: Done
assignee: []
created_date: '2026-12-29T23:37:26Z'
updated_date: '2026-12-29T23:56:05Z'
labels:
  - frontend
milestone: m-15
dependencies:
  - TASK-261
references:
  - backlog/assets/item-tiles.png
priority: medium
type: enhancement
ordinal: 270000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-30, with a screenshot of a tile. In the same spirit as the box of TASK-261, the items of the buffer and of the favourites in Transfer › Move get a new look. The black square behind the picture goes away.

![The look chosen by the user. The last tile is the item whose card is open](/assets/item-tiles.png)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A tile has a thin gold frame with rounded corners, the darkened stone of the buttons as its background, the picture of the item without a frame and the name in semi-bold
- [x] #2 The four places have this look: the buffer, the favourites panel, the window Move to and the open list of the Favourites sub-tab
- [x] #3 The item whose card is open keeps its gold highlight, and an item not found, a duplicate and an item dragged stay recognisable
- [x] #4 The height of the tiles, their three lines and their buttons do not change
- [x] #5 The names in the colours of the qualities and the muted texts stay readable on the stone, checked by a test of contrast
- [x] #6 The result is compared with the mockup on a screenshot shown to the user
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
| 1 | 1 | frontend-developer | The look of the tiles at the four places, tests of contrast, documents | d303293f7 / 4b8bc20a7 | 4794 tests (675 unit, 2982 component, 1137 integration), 100 %, build OK | done |
| 2 | 2 | doc-reviewer, orchestrator | Wording of the documents, test figures | 3285e2966, 587a5e330 / 4b8bc20a7 | doc_links: 0 problem | done |
| 2 | 3 | guide pictures agent | Pictures transfer, favourites and move-to, then the PDF | 4b8bc20a7 | looked at | done |
| 3 | 4 | orchestrator | Merge with TASK-261, both runners on the merged result, Groma | 4b8bc20a7 | front end 4794 tests, Rust 4148 | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | Tile with a thin gold frame, the picture without a frame, the name in semi-bold (variant 2) | user |
| 2026-12-30 | Rounded corners | user |
| 2026-12-30 | Background: the stone of the buttons, darkened (variant c of six) | user |
| 2026-12-30 | Everywhere in Transfer: buffer, favourites panel, Move to, open list of the Favourites sub-tab | user |
| 2026-12-30 | The box of TASK-261 keeps its square corners | user |
| 2026-12-30 | A task of its own, in release 1.10 | user |

| 2026-12-30 | Veil of the stone from 58 % to 72 % black, instead of 55 % to 72 % on the mockup: at 55 % the grey of the inferior quality had a contrast of 4.42 | developer, shown to the user, accepted |
| 2026-12-30 | The item asked in the Favourites sub-tab has a gold frame of 2 px, its neighbours have 1 px | developer, shown to the user, accepted |
| 2026-12-30 | A dragged item has no look of its own, as before: the browser shows a copy of the tile. Not checked on a picture | developer |
| 2026-12-30 | Merged with TASK-261 | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The items of the buffer, of the favourites panel, of the window Move to and of the open list of the Favourites sub-tab are in rounded tiles with a thin gold frame, on the darkened stone of the buttons, with a larger picture without a frame. Merge commit 4b8bc20a7, with TASK-261. Ships in 1.10. Runners green on the merge 4b8bc20a7: front end 4794 tests (675 unit, 2982 component, 1137 integration), 224 files, 100 % of lines and branches, build OK; Rust GATES OK, 4148 passed, 2 ignored. Groma: 32 findings, all accepted, BackButton put with the shared interface parts (user).
<!-- SECTION:FINAL_SUMMARY:END -->
