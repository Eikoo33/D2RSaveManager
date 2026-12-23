---
id: TASK-157
title: Selected location shown with a vertical gold bar, as in the mockup
status: To Do
assignee: []
created_date: '2026-12-23T13:02:13Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 165000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23, with a crop of the mockup (doc/design/character-sheet-mockup/archived.png): in the Locations window of the Characters tab, the selected location (Retired in the crop) has a vertical gold bar on its left edge and a lighter background. The application only shows the background. Expected: the same bar on the selected location, as the selected row of the characters list already has. The developer lists the other selection lists of the application and says which ones have the bar and which do not, without changing them (to show to the user).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The selected location of the Locations window has a vertical gold bar on its left edge, for a folder and for the fixed locations
- [ ] #2 The bar does not move the text of the row: selected and unselected rows keep the same alignment
- [ ] #3 The look is described in ui-design.md and a test guards it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
