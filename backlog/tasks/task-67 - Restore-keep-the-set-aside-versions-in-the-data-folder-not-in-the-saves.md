---
id: TASK-67
title: 'Restore: keep the set-aside versions in the data folder, not in the saves'
status: In Progress
assignee: []
created_date: '2026-12-17T19:01:19Z'
updated_date: '2026-12-17T19:10:45Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-4
dependencies: []
priority: medium
type: enhancement
ordinal: 75000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User decision (2026-12-17). A restore from a backup sets the current character aside in <saves>/backup/YYYYMMDD/<Name>-HHMMSS/. That folder inside the saves forces the name backup to be reserved, hidden from the scan and left out of the backups and of git, and an archive folder of the user named backup cannot be restored (found by the code review of TASK-52). The set-aside versions move to the data folder of the application, in the Windows profile of the user (the folder of settings.json), and the name backup becomes an ordinary archive folder name. The restore is not released yet (absent from 1.4), so no existing folder has to be migrated.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A restore sets every file of the current character aside under <data folder>/set-aside/YYYYMMDD/<Name>-HHMMSS/ and writes nothing to <saves>/backup
- [ ] #2 It works when the data folder and the saves are on different drives, and a failure while setting aside leaves the current character whole in the saves
- [ ] #3 backup is an ordinary archive folder name: created, renamed, listed, scanned, backed up, committed and restored like any other
- [ ] #4 The result of the restore gives the user the full path of the set-aside version
- [ ] #5 The contract, the golden files, the texts in both languages and the rules RG-RST, RG-ARC-05 and RG-COP describe the new place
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
| 1 | R5 | rust-developer | The restore copies, checks, then removes the current character into <data folder>/set-aside; full path in the API | | | In progress |
| 2 | R6 | rust-developer | backup is an ordinary folder name again: reservation, hiding and exclusions removed | | | To do |
| 2 | F6 | frontend-developer | Texts and display of the full path | | | To do |
| 3 | D1 | orchestrator | Rules, contract, user guide and its PDF | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | The set-aside versions leave the saves for the data of the application in the Windows profile | user |
| 2026-12-17 | They go to the existing data folder (%USERPROFILE%\.d2r-save-manager by default), not to a new folder under AppData\Local: one place for the data of the application | orchestrator, told to the user |
| 2026-12-17 | Copy, check, then delete the originals, never a rename: the two folders can be on different drives | orchestrator |
| 2026-12-17 | No migration: the restore is not in 1.4 | orchestrator |
<!-- SECTION:NOTES:END -->
