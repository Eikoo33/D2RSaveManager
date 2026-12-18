---
id: TASK-71
title: 'Stash view: narrow card column when a stash sheet is open'
status: In Progress
assignee: []
created_date: '2026-12-18T10:12:29Z'
labels:
  - frontend
milestone: m-9
dependencies: []
type: enhancement
ordinal: 79000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-18. On the Shared stash view of the Characters tab, the column of the stash cards keeps the width of its widest card (all its badges on one line, about 690 px at a 1440 px window) when a stash sheet is open, so the sheet only gets about 510 px and its layouts are cramped. Goal: when a stash sheet is open, the card column is 300 px wide, as the card column of the characters, and the sheet takes the rest. Without an open sheet, nothing changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With a stash sheet open, the column of the stash cards is 300 px wide, like the card column of the characters with a sheet open, and the sheet takes the rest of the width
- [ ] #2 In that state the badges of a stash card wrap on several lines and the name of the stash stays readable in full
- [ ] #3 Without an open sheet, the stash view is unchanged: one card per row, at the width of the widest card
- [ ] #4 The view of the characters and the closing of the sheet are unchanged
- [ ] #5 ui-design.md describes the new widths
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
