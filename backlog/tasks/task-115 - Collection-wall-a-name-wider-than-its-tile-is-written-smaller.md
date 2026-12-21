---
id: TASK-115
title: 'Collection wall: a name wider than its tile is written smaller'
status: In Progress
assignee: []
created_date: '2026-12-21T14:30:09Z'
labels:
  - frontend
milestone: m-10
dependencies: []
type: enhancement
ordinal: 123000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the wall of the Collection tab, some item names are wider than their tile: a long word ("Messerschmidt's" of Messerschmidt's Reaver) leaves the 86 px tile on both sides. Requested by the user on 2026-12-21, with a screenshot: list the names that overflow, and write them in a slightly smaller font when it is the case.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The list of the names that overflow their tile, in English and in French, is given to the user
- [ ] #2 A name with a word wider than its tile is written in a slightly smaller font and stays inside the tile
- [ ] #3 The names that fit keep their size
- [ ] #4 ui-design.md and frontend.md describe the rule
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
