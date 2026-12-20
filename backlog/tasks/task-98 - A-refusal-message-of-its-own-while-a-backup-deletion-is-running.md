---
id: TASK-98
title: A refusal message of its own while a backup deletion is running
status: In Progress
assignee: []
created_date: '2026-12-20T17:00:04Z'
updated_date: '2026-12-20T19:00:09Z'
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
- [ ] #1 Deleting a backup while another deletion runs shows a message that names the deletion in progress, in English and in French
- [ ] #2 A deletion refused while a backup really runs keeps the message of the running backup
- [ ] #3 The refusal is logged and listed in the table What the logs record
- [ ] #4 api.md, openapi.yaml, business-rules.md and functional-specification.md describe the refusal
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-20 | Release 1.7 | user |
| 2026-12-20 | A code of its own for a refusal while a backup deletion runs, like DATA_IMPORT_RUNNING and COLLECTION_RESTORE_RUNNING | user |
| 2026-12-20 | Every action really refused during a backup deletion names the deletion in progress | user |

Finding of the backend increment (2026-12-20): only three actions are refused while a backup deletion runs (another deletion, the restore of the collection, the data import). A backup asked meanwhile waits, the restore of a character is not concerned. No new refusal is created.
<!-- SECTION:NOTES:END -->
