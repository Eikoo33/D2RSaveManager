---
id: TASK-168
title: >-
  Character sheet, Items tab: a horizontal line between the rows, as in the
  general Items tab
status: In Progress
assignee: []
created_date: '2026-12-23T17:20:32Z'
updated_date: '2026-12-23T17:28:43Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 176000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Request of the user (2026-12-23): in the Items tab of the character sheet the rows of the list follow each other without a separation. The general Items tab draws a horizontal line between its rows. The list of the sheet takes the same line.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each row of the list of the Items tab of the character sheet is separated from the next by the same horizontal line as a row of the general Items tab (same colour and thickness, one shared rule)
- [ ] #2 The line does not change the selected row, its gold bar nor the hover of a row
- [ ] #3 The Items tab of the stash sheet takes the same line if it uses the same list
- [ ] #4 ui-design-character-sheet.md describes the line
- [ ] #5 The rows of the list of the Items tab of the sheet show the words of their status badges when the room allows, as the rows of the general Items tab do (request of the user, 2026-12-23)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
