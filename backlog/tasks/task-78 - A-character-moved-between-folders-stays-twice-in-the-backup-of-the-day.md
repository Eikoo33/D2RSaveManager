---
id: TASK-78
title: A character moved between folders stays twice in the backup of the day
status: To Do
assignee: []
created_date: '2026-12-18T20:49:24Z'
labels:
  - backend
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
