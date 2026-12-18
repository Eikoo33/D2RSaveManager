---
id: TASK-78
title: A character moved between folders stays twice in the backup of the day
status: In Progress
assignee: []
created_date: '2026-12-18T20:49:24Z'
updated_date: '2026-12-18T21:51:50Z'
labels:
  - backend
  - frontend
milestone: m-9
dependencies: []
type: bug
ordinal: 86000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User report (2026-12-18). A backup writes into the dated folder of the day and deletes nothing. When a character is archived (or given back to the game) after a backup of the same day, the next backup copies it to its new folder while its files copied earlier stay in the old folder of the dated backup: the backup then holds two different copies of the same character, one under the active characters and one under the archive folder, and the Restore sub-tab shows both. Expected by the user: during the backup, only the most recent copy of a character is kept in the dated backup, and the older one is deleted from it. To decide with the user before the first increment (question dialog): whether the character is recognised by its name inside one dated folder of one game mode only; whether a character that really exists twice in the saves (same name in the active folder and in an archive folder, the orange '2 copies' badge) keeps its two copies in the backup; whether the cleaning only concerns the dated folder of the day or also older days. Related: Backlog task TASK-77 (deleting backups), the rule 'the backup deletes nothing' changes. Event to log: the files of a character removed from a dated backup because it moved.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a backup, archiving a character and backing up again the same day leaves a single copy of that character in the dated folder of its mode, in its new folder
- [ ] #2 The same holds for a character given back from an archive folder to the active characters, and for a move between two archive folders
- [ ] #3 A character present twice in the saves themselves keeps both copies in the backup, or follows the answer of the user to the open question
- [ ] #4 Only the files of the moved character are removed from the dated backup; no other file of the backup is touched, and nothing is removed when the new copy failed to be written
- [ ] #5 The removal is logged, checked with log_capture and listed in the table 'What the logs record'
- [ ] #6 business-rules.md, rules-implementation.md, functional-specification.md and the user guide describe the rule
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
| 1 | 1 | rust-developer | One character per name and per mode copied (the most recent), older copies removed from the dated folder of the day, port BackupTarget (copy_files returns the files not up to date, delete_file), shared fake FakeBackupTarget, log lines | dcbf26ca, b27180ae / b8aa3afa | GATES OK, 2648 passed, 1 ignored, contract and golden files unchanged | Done |
| 1 | 2 | frontend-developer | Intro text of the Backups tab, en and fr | da73335b / 1ab8ae2d | 86 files, 1530 tests, coverage gate without any gap, build green | Done |
| 2 | 3 | orchestrator | Documents (5e91b6ec), screenshot of the Backups tab and PDF, check on a copy of the reference saves, groma, final runners, merge into main | | | In progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | When a name really exists twice in the saves of a mode, the backup keeps only the most recent character | user |
| 2026-12-18 | Only the dated folder of the day is cleaned | user |
| 2026-12-18 | A character deleted from the game stays in the backup of the day | user |
| 2026-12-18 | At the same date: the active character, then the archive folders in the order of their names | orchestrator |
| 2026-12-18 | Names of characters and of folders compared whatever the case; choice made per mode, in files_by_mode | developer, to be confirmed by the user |
| 2026-12-18 | No cleaning in a backup whose reading of the saves had a failure; nothing removed for a character whose copy is not up to date | developer, to be confirmed by the user |
| 2026-12-18 | A folder of the backup emptied by the cleaning stays, empty | developer, to be confirmed by the user |
| 2026-12-18 | BackupRun unchanged: the number of files removed is only in the log; open question for the user | developer |
| 2026-12-18 | testing/backup_target.rs added to the exclude_globs of .cargo/mutants.toml, like the other fakes; to be confirmed by the user | developer |
<!-- SECTION:NOTES:END -->
