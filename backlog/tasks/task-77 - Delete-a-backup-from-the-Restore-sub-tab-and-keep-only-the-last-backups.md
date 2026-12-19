---
id: TASK-77
title: Delete a backup from the Restore sub-tab and keep only the last backups
status: In Progress
assignee: []
created_date: '2026-12-18T20:46:20Z'
updated_date: '2026-12-19T07:12:47Z'
labels:
  - backend
  - frontend
milestone: m-9
dependencies: []
type: feature
ordinal: 85000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request (2026-12-18). The Restore sub-tab of the Backups tab lists the dated backups of the game mode shown (Backlog task TASK-76: one folder per mode, YYYYMMDD-<suffix>). Today nothing ever deletes a backup. Two additions: (1) a button to delete a backup from the Restore sub-tab, after a confirmation; (2) an automatic deletion of the oldest backups once more than X are kept, X being a setting, 10 by default. To decide with the user before the first increment (question dialog): whether X counts the dated backups per game mode or the days over all modes; whether 0 or an empty value turns the automatic deletion off; whether the automatic deletion applies to the folders written before the game modes (YYYYMMDD without a suffix), which the application no longer lists; whether a deleted backup goes to the recycle bin or is removed for good; when the automatic deletion runs (after each backup). The rule 'the backup deletes nothing' of the documents changes with this task. Events to log: a backup deleted by the user, the backups deleted automatically, a deletion that failed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A delete button on each backup of the Restore sub-tab removes the dated folder of the game mode shown after a confirmation naming the day, and the list is read again
- [ ] #2 Only a folder that the Restore sub-tab lists can be deleted: a name that is not a dated backup of the mode shown, or a path outside the backup folder, is refused
- [ ] #3 A setting gives the number of backups kept, 10 by default, editable in the Backups tab, stored in settings.json and described in configuration.md
- [ ] #4 After a backup, the oldest dated backups beyond the number kept are deleted; the backup just written is never deleted
- [ ] #5 The open questions of the description are answered by the user and recorded in the decisions table before the first increment
- [ ] #6 Each deletion (manual, automatic, failed) writes its line to the log, checked with log_capture and listed in the table 'What the logs record'
- [ ] #7 business-rules.md, functional-specification.md, api.md, openapi.yaml, storage.md, the user guide and the golden files describe the deletion; the sentences saying that nothing is ever deleted are corrected
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | DELETE /api/backup/copies/{day} to the recycle bin (new port, adapter with the trash crate), setting keptCopies (10, 0 keeps everything), automatic deletion after each backup per game mode and for the folders without a suffix, log lines, contract, golden files, technical documents | | | In progress |
| 2 | 2 | frontend-developer | Delete button with a confirmation on each backup of the Restore sub-tab, field of the number kept in the Backups tab, i18n (after the merge of TASK-79, same component) | | | To do |
| 3 | 3 | orchestrator | functional-specification.md, business rules, user guide with its screenshots and PDF, CLAUDE.md, runners, check on a copy, merge into main, groma | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The number of backups kept counts the dated backups of each game mode: each mode keeps its N most recent dated folders | user |
| 2026-12-19 | 0 (or an empty value, stored as 0) keeps everything: the automatic deletion is off; default 10 | user |
| 2026-12-19 | The folders YYYYMMDD without a mode suffix (written before the game modes) are counted too, as a group of their own: the N most recent are kept; they have no button since they are not listed | user |
| 2026-12-19 | The delete button sends the dated folder to the Windows recycle bin; the automatic deletion removes for good | user |
| 2026-12-19 | The automatic deletion runs after each backup; the backup just written is never deleted | user (description of the task) |

| 2026-12-19 | The manual deletion is refused while a backup runs; a failed automatic deletion is logged and does not fail the backup | orchestrator |
| 2026-12-19 | Dependency: the trash crate (MIT) for the recycle bin, behind a new port of d2r-app | orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The interface says clearly, next to the field of the number of backups kept, that the count is per game mode | user |
<!-- SECTION:NOTES:END -->
