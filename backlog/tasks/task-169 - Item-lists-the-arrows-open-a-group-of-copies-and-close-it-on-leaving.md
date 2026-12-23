---
id: TASK-169
title: 'Item lists: the arrows open a group of copies and close it on leaving'
status: In Progress
assignee: []
created_date: '2026-12-23T17:28:43Z'
updated_date: '2026-12-23T17:28:49Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 177000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Request of the user (2026-12-23). In the lists of items, the keyboard arrows select a group of copies (same unique, set item or runeword) without unfolding it. Decisions of the user (dialog): an arrow that arrives on a group opens it and selects its first copy (its last one when coming from below); the arrows walk through the copies; when the selection leaves the group by an arrow, the group closes; a group opened by a click stays open. Scope: every list that groups copies (the general Items tab, and any other list found in the code).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An arrow that arrives on a closed group of copies opens it and selects the first copy going down, the last one going up
- [ ] #2 The arrows walk through the copies of the open group, then go on to the next row
- [ ] #3 A group opened by an arrow closes when an arrow takes the selection out of it
- [ ] #4 A group opened by a click stays open when the arrows cross it and leave it
- [ ] #5 The behaviour is the same in every list that groups copies
- [ ] #6 functional-specification.md, frontend.md and ui-design.md describe the arrows on a group
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
