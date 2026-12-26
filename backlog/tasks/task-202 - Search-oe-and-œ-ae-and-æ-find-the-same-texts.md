---
id: TASK-202
title: 'Search: oe and œ, ae and æ find the same texts'
status: In Progress
assignee: []
created_date: '2026-12-26T17:14:03Z'
updated_date: '2026-12-26T17:34:53Z'
labels:
  - backend
milestone: m-12
dependencies: []
type: enhancement
ordinal: 210000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's decision (2026-12-26): the search for 'oeil' does not find 'Œil' today, in the item search as in the catalogue search of the overlay, because the normalisation of the searched text does not split the ligatures. Make 'oe' and 'œ', 'ae' and 'æ' equivalent in every search (search::normalize of d2r-core). The catalogue search of TASK-181 lives on the overlay branch and gets the fix when that branch takes main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The search for oeil finds an item whose French name holds Œil
- [ ] #2 The search for œil finds the same items
- [ ] #3 business-rules.md says that the ligatures are searched as two letters
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
