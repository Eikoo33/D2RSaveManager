---
id: TASK-72
title: 'Bug: arrow keys do not move the selection in the item list of a stash sheet'
status: In Progress
assignee: []
created_date: '2026-12-18T10:43:24Z'
updated_date: '2026-12-18T10:43:39Z'
labels:
  - frontend
milestone: m-9
dependencies: []
type: bug
ordinal: 80000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User report of 2026-12-18. On the sheet of a shared stash, the up and down arrow keys do not change the selected item of the list, while they do on the Items tab of a character sheet (EF-PERS-06) and in the Items view (EF-RECH-06). Cause read in the code: StashDetail.vue has no keyboard handler; CharacterDetail.vue has one (onKey, navigable). The user guide says that the selection works with the keyboard everywhere.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a stash sheet, the down and up arrows select the next and the previous item of the list, in the displayed order, through the expanded groups and sub-groups only; they stop at the first and at the last item
- [ ] #2 The list scrolls so that the selected item stays visible, and the item card and the layout follow the selection
- [ ] #3 The keyboard navigation of the character sheet and of the Items view is unchanged
- [ ] #4 The functional specification and frontend.md describe the navigation of the stash sheet
- [ ] #5 The arrows keep their own behaviour in a drop-down list, and typing in the filter field still works; with no item shown nothing happens
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
- [ ] #6 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #7 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #8 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #9 groma scan and groma lint run after the merge and reported
- [ ] #10 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
