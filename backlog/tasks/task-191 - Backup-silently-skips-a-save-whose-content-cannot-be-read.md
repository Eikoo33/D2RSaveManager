---
id: TASK-191
title: Backup silently skips a save whose content cannot be read
status: In Progress
assignee: []
created_date: '2026-12-25T21:00:44Z'
updated_date: '2026-12-25T21:07:46Z'
labels:
  - backend
milestone: m-14
dependencies: []
type: bug
ordinal: 199000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while reviewing the documents of TASK-188, by reading backup/mode_files.rs of d2r-app; it already existed in 1.8. A backup sorts each character into the dated folder of its game mode, read from its save (character_mode). A save file that cannot be opened is a failure of the backup. But a save that opens and whose content cannot be parsed, a Classic character, or a character of an unknown game version, gives no mode: the character is skipped without a failure, without a log line, and its files are copied to no dated folder. So a damaged save is exactly the one the backup does not keep, and nothing tells the user. Side effect on TASK-188: a mode whose only character is in that case counts as without character (kept as it is, user decision 2026-12-25). User decision 2026-12-25: a bug task in milestone 1.8.1, fixed on the patch branch 1.8.x. Open points to ask at the start: (1) only report it (failure of the backup, log line, shown in the backup history), or also copy the files; (2) if copied, where: a folder of its own without a mode suffix, or the folder of the mode shown; (3) whether a Classic character is treated like a damaged save or stays silently out, since the application does not handle Classic; (4) what the Restore window shows for such a copy; (5) whether the scan history or the Characters tab should also say that the save cannot be read.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A backup no longer skips in silence a save whose content cannot be read: the backup history and the log say which file and why
- [ ] #2 What happens to the files of such a save (copied or not, and where) follows the user's answer to the open points, and is tested
- [ ] #3 A Classic character and a character of an unknown game version follow the rule the user chose, and are tested
- [ ] #4 The log line is checked by a test with log_capture and added to the table What the logs record of configuration.md
- [ ] #5 The rule is written in business-rules.md, functional-specification.md and rules-implementation.md, and the user guide says what the user sees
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
Decisions at the start (2026-12-25):

| Date | Decision | By |
|---|---|---|
| 2026-12-25 | Report only: the files of a save whose content cannot be read are still copied nowhere | user |
| 2026-12-25 | It is reported as a failure of the backup: the backup ends with errors, its history names the file and the reason, the log writes it | user |
| 2026-12-25 | A Classic character and a character of an unknown game version stay ignored as today, without a failure nor a message | user |
| 2026-12-25 | Unchanged from TASK-188: such a character does not count as a character of its mode | user |

Work branch wt/t191 from 1.8.x (4f87a207), rust-developer at work.
<!-- SECTION:NOTES:END -->
