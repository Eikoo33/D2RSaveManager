---
id: TASK-163
title: >-
  Favourites touch-ups: gold bar on the chosen list, one bar width everywhere,
  tiles of Move to with a background
status: To Do
assignee: []
created_date: '2026-12-23T14:26:38Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: low
type: enhancement
ordinal: 171000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Three small visual points left open by TASK-157 and TASK-158, taken by the user on 2026-12-23. 1) In the Favourites sub-tab, the chosen favourite list has no vertical gold bar, unlike the chosen location of the Characters tab (TASK-157). 2) The gold bar of a selection is 3 px wide on the rows of items and in the star menu, and 2 px elsewhere. 3) The tiles of the window Move to… kept their 64 px and no background, while the tiles of the buffer and of the favourites panel got 72 px and a background (TASK-158). Orchestrator's choices, to confirm with the user on the screenshots: the bar is 2 px everywhere; the tiles of Move to… take the look of the tiles of TASK-158.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The chosen list of the Favourites sub-tab carries the same vertical gold bar as the chosen location of the Characters tab
- [ ] #2 Every vertical gold bar of a selection has the same width, written once (a variable), and a guard test fails on another width
- [ ] #3 The tiles of the window Move to… have the background and the size of the tiles of the buffer, and the picture of a tall item stays inside
- [ ] #4 ui-design.md describes the bar and the tiles
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
