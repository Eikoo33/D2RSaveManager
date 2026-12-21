---
id: TASK-112
title: One write with its log for the global and the dated collection
status: In Progress
assignee: []
created_date: '2026-12-21T13:57:47Z'
updated_date: '2026-12-21T13:58:20Z'
labels:
  - backend
milestone: m-10
dependencies: []
type: refactor
ordinal: 120000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
groma lint reports `write` (backend/crates/d2r-app/src/collection/collection_service.rs) and `write_dated` (collection/dated_service.rs) as the same shape. Each writes its collection through its own port and logs a failure the same way: an error the first time, debug while the disk keeps failing. Found after the merge of TASK-86. The user asked for a refactor task on 2026-12-21.

Open question, to ask when the task is launched: one shared function for the log of a failed write, or one generic write over the two ports.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The rule of the log of a failed write (error first, debug while it keeps failing) is written once
- [ ] #2 The log lines of both collections keep their exact text and level, checked by the existing log_capture tests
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
