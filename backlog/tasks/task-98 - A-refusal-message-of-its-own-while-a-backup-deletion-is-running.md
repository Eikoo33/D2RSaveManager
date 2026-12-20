---
id: TASK-98
title: A refusal message of its own while a backup deletion is running
status: Done
assignee: []
created_date: '2026-12-20T17:00:04Z'
updated_date: '2026-12-20T20:09:20Z'
labels:
  - backend
  - frontend
milestone: m-10
dependencies: []
type: enhancement
ordinal: 106000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Deleting a dated backup while another deletion is running is refused with the code and the message of a running backup (BACKUP_RUNNING). The user reads 'a backup is running' although none is. The refusal gets a message that names the deletion in progress.

Open questions, to ask when the task is launched:
- which release (milestone) it goes into;
- a new error code of the API, or the same code with another message;
- whether a backup or a restore started during a deletion gets the same message.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Deleting a backup while another deletion runs shows a message that names the deletion in progress, in English and in French
- [x] #2 A deletion refused while a backup really runs keeps the message of the running backup
- [x] #3 The refusal is logged and listed in the table What the logs record
- [x] #4 api.md, openapi.yaml, business-rules.md and functional-specification.md describe the refusal
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-20 | Release 1.7 | user |
| 2026-12-20 | A code of its own for a refusal while a backup deletion runs, like DATA_IMPORT_RUNNING and COLLECTION_RESTORE_RUNNING | user |
| 2026-12-20 | Every action really refused during a backup deletion names the deletion in progress | user |

Finding of the backend increment (2026-12-20): only three actions are refused while a backup deletion runs (another deletion, the restore of the collection, the data import). A backup asked meanwhile waits, the restore of a character is not concerned. No new refusal is created.

| 2026-12-20 | The user guide does not list the actions refused during a backup deletion: it only keeps the troubleshooting entry of the message | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by 426dc538, ships in release 1.7. A backup deletion in progress refuses another deletion, a restore of the collection and an import of the data with the code BACKUP_DELETION_RUNNING (409) and a message that names the deletion, in English and in French. A backup asked during a deletion waits. Documents: api.md, openapi.yaml, business-rules.md, rules-implementation.md, functional-specification.md, configuration.md (log table), user-guide.md and its PDF. No screenshot changed. Runners on the merged code (branch tip 1a34c6a4, identical code on main): Rust GATES OK, 3065 passed, 2 ignored; front end 105 files, 1798 tests, 100% lines and branches, build OK. groma after the merges: 30 findings, 30 accepted, 0 new, 0 stale line.
<!-- SECTION:FINAL_SUMMARY:END -->
