---
id: TASK-199
title: 'Overlay: try an item on a character'
status: To Do
assignee: []
created_date: '2026-12-26T17:13:37Z'
labels:
  - backend
  - frontend
milestone: m-13
dependencies: []
type: feature
ordinal: 207000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's decision (2026-12-26, questions of TASK-181): the try-on leaves TASK-181 and is done later, after release 1.9, with the advanced statistics of TASK-194. It compares a found item with the one a character wears at the same place and shows what changes. Open points, to ask when the task is launched: which character (pills of the active characters without the mules, or the last saved one), which slot for a ring or a weapon set, what is compared (main statistics, advanced lines, the mercenary).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card of an item shows what changes for the chosen character when the item replaces the one worn at the same place
- [ ] #2 An item the character cannot wear says why, by the rules of the item move
- [ ] #3 business-rules.md and functional-specification.md describe the comparison
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
