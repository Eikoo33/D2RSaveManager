---
id: TASK-113
title: One reader of the files of an import zip by kind
status: In Progress
assignee: []
created_date: '2026-12-21T13:57:55Z'
updated_date: '2026-12-21T13:58:21Z'
labels:
  - backend
milestone: m-10
dependencies: []
type: refactor
ordinal: 121000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
groma lint reports `dated_collections`, `trophies` and `collections` of `CheckedImport` (backend/crates/d2r-app/src/data/data_import.rs) as the same shape: each filters the files of the zip by kind and gives the game mode with the content. Found after the merge of TASK-86. The user asked for a refactor task on 2026-12-21.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The three readings of the zip by kind share one piece of code
- [ ] #2 The inspection and the import give the same answers: golden files and contract unchanged
- [ ] #3 groma lint no longer reports the finding, and no line of tools/groma-accepted.txt is added for it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
