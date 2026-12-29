---
id: TASK-262
title: >-
  Transfer tab: the items in rounded gold tiles, with their picture without a
  frame
status: In Progress
assignee: []
created_date: '2026-12-29T23:37:26Z'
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
- [ ] #1 A tile has a thin gold frame with rounded corners, the darkened stone of the buttons as its background, the picture of the item without a frame and the name in semi-bold
- [ ] #2 The four places have this look: the buffer, the favourites panel, the window Move to and the open list of the Favourites sub-tab
- [ ] #3 The item whose card is open keeps its gold highlight, and an item not found, a duplicate and an item dragged stay recognisable
- [ ] #4 The height of the tiles, their three lines and their buttons do not change
- [ ] #5 The names in the colours of the qualities and the muted texts stay readable on the stone, checked by a test of contrast
- [ ] #6 The result is compared with the mockup on a screenshot shown to the user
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
| 1 | 1 | frontend-developer | The look of the tiles at the four places, tests of contrast, documents | | | in progress |
| 2 | 2 | orchestrator | User guide, its pictures and its PDF, with those of TASK-261. Merge | | | to do |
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
<!-- SECTION:NOTES:END -->
