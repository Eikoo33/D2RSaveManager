---
id: TASK-153
title: >-
  Shared stash sheet: sub-tabs like a character, opened directly from its
  location
status: To Do
assignee: []
created_date: '2026-12-23T08:58:05Z'
updated_date: '2026-12-23T13:25:41Z'
labels:
  - frontend
milestone: m-11
dependencies:
  - TASK-131
type: enhancement
ordinal: 161000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Second half of TASK-131, split on the user's decision of 2026-12-23. The sheet of the shared stash is laid out like the sheet of a character (mockup of the character sheet in doc/design/). Increments 13 to 17 of the audit of TASK-131; it reuses the single filter rule, the dimming of the grids and the legend row delivered by TASK-131. User decisions of 2026-12-23: two shared stashes of one game mode cannot exist, so there is no chooser; the sheet of the stash has no close cross, the user changes place with the left column.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sheet of a shared stash has sub-tabs like a character (Overview with its grids and the dimming filter, Items, Runes, Gems, Materials) and the same short header line
- [ ] #2 The column that offered the choice of the shared stash is gone: its location opens the sheet directly, and the sheet has no close cross
- [ ] #3 A filter field in Overview dims the tiles of the grids that do not match, and a row of the Items list writes the place of its item
- [ ] #4 The windows fill the height of the browser window and each list scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [ ] #5 In the Items sub-tab the card of the item is a column docked at the right of the list, like the Items tab
- [ ] #6 The help line of the layouts is a legend row that starts with the word Legend, between two rules
- [ ] #7 The stash sheet has the Overview of the five tabs made by TASK-159, with the same component
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23, user (dialog): the shared stash sheet gets the same Overview of the five tabs as the Transfer tab (TASK-159).
<!-- SECTION:NOTES:END -->
