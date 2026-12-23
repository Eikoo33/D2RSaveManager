---
id: TASK-171
title: 'Items tab: the arrows go on from a group whose banner was clicked'
status: In Progress
assignee: []
created_date: '2026-12-23T18:27:25Z'
updated_date: '2026-12-23T18:27:46Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 179000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of the front end (2026-12-23). In ItemsView.vue, toggleGroup no longer selects a copy (opening selects nothing, closing clears the selection) and resumeFrom only knows the row left by the cross of the card, so useListKeys starts from index -1: after a click on a banner, ArrowDown selects the first row of the list and the list scrolls back to the top. In 1.7 the click selected the first copy of the group, so the arrows went on from the group.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a click that opens or closes a group, with nothing selected, an arrow goes on from that group, not from the top of the list
- [ ] #2 The rules of TASK-169 still hold (a group opened by a click stays open; a group opened by an arrow closes on leaving)
- [ ] #3 functional-specification.md and frontend.md say where the arrows start after a click on a banner
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
