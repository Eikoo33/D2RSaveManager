---
id: TASK-159
title: >-
  Shared stash of the Transfer tab: an Overview sub-tab that shows the five tabs
  together
status: To Do
assignee: []
created_date: '2026-12-23T13:25:36Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 167000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23, on a screenshot of the Move sub-tab: the panel of the shared stash shows one tab at a time (Tab 1 to Tab 5, each with its count of free cells) and leaves most of the panel empty. Wanted: one more sub-tab, Overview / Vue d'ensemble, that shows the five normal tabs together. User decisions (dialog of 2026-12-23): Overview is the first sub-tab and the stash opens on it; in it each grid behaves as a normal grid (hover for the card, click to select, drag and drop between tabs and with the other panel); the shared stash sheet of the Characters tab (TASK-153) gets the same view, with the same component. Open points for the developer to settle and report: the size of a cell so that five grids of 10 x 10 fit the panel at 1440 x 900 and at 1100 px (wrap or scroll), the title of each grid (name of the tab and its free cells), the materials tab (not a grid: left to its own sub-tab if the panel shows one).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The shared stash panel of the Move sub-tab has a first sub-tab Overview, open by default, that shows the five normal tabs together, each with its name and its free cells
- [ ] #2 In Overview an item can be hovered, selected, dragged to another tab of the stash and to or from the other panel, like in the grid of one tab
- [ ] #3 The sub-tabs Tab 1 to Tab 5 still show one grid at its full size
- [ ] #4 The five grids fit the panel without overlapping at 1440 x 900 and at 1100 px of width; what does not fit scrolls inside the panel
- [ ] #5 The texts exist in English and in French, and the view is described in ui-design.md, frontend-item-move.md and functional-specification.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
