---
id: TASK-143
title: The DTOs of the API move to their domains and models disappears
status: To Do
assignee: []
created_date: '2026-12-21T17:58:51Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
  - TASK-141
type: refactor
ordinal: 151000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Move T11, chosen by the user against the recommendation of the study (which kept models as a shared module): after the views of the move, the buffer and the favourites have moved, the fourteen files left in models/ go to their domains (items, saves, quests, skills, statistics, sets_and_uniques to scan; collection, dated_collections to collection; and so on), and models disappears. 59 files of d2r-app and 27 of the other crates cite models:: (194 places). The documentation names models about 40 times, CLAUDE.md included. Open points to ask at the start: the domain of each of the fourteen files, shown as a table; where the DTOs that belong to no single domain go; whether the layers of the gate change.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The module models no longer exists: each DTO is defined in the domain that builds it
- [ ] #2 The layers file of the gate no longer lists models, and the ledger stays empty
- [ ] #3 data-model.md, architecture.md, the procedures, llm.md and CLAUDE.md name each DTO at its new place
- [ ] #4 The golden files and openapi.yaml are unchanged, and the test names of d2r-app are the same as before, apart from their module path
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
