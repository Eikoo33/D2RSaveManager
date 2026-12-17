---
id: TASK-67
title: 'Restore: keep the set-aside versions in the data folder, not in the saves'
status: Done
assignee: []
created_date: '2026-12-17T19:01:19Z'
updated_date: '2026-12-17T20:21:02Z'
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
- [x] #1 A restore sets every file of the current character aside under <data folder>/set-aside/YYYYMMDD/<Name>-HHMMSS/ and writes nothing to <saves>/backup
- [x] #2 It works when the data folder and the saves are on different drives, and a failure while setting aside leaves the current character whole in the saves
- [x] #3 backup is an ordinary archive folder name: created, renamed, listed, scanned, backed up, committed and restored like any other
- [x] #4 The result of the restore gives the user the full path of the set-aside version
- [x] #5 The contract, the golden files, the texts in both languages and the rules RG-RST, RG-ARC-05 and RG-COP describe the new place
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | R5 | rust-developer | The restore copies, checks, then removes the current character into <data folder>/set-aside; full path in the API | 19605960 / 7b5faf38 | red confirmed (19 failures); GATES OK, 2432 passed; 25 mutants: 22 caught, 3 unviable, 0 missed | Done |
| 2 | R6 | rust-developer | backup is an ordinary folder name again: reservation, hiding and exclusions removed | db77bf2d, d520ba39 / abdc243c | red confirmed (13 failures); first gate red (4 request counts of xtask compare), fixed by d520ba39; 21 mutants: 19 caught, 2 unviable, 0 missed | Done |
| 2 | F6 | frontend-developer | Texts and display of the full path | 0e76c688 / ec3c23b9 | red confirmed (5 failures); 1461 tests, 100%, build OK | Done |
| 3 | D1 | orchestrator | Rules, contract, user guide, its screenshot and its PDF; installer question on the deletion of the data | 7db4911d, c0fbedb8 | restore run on a disposable copy: the replaced character is in set-aside | Done |
| 4 | M | orchestrator | Merged result, TASK-40 and TASK-59 included | 677b2873 / 2fa8ea46 | GATES OK, 2451 passed, 0 failed, 1 ignored; front 1455 tests, 100%, build OK | Done |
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

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A restore sets the replaced character aside in <data folder>/set-aside/YYYYMMDD/<Name>-HHMMSS, outside the saves: copied, compared, then removed from the saves, so the two folders can be on different drives; the result gives the full path. The name backup is an ordinary archive folder name again. If an interrupted restore cannot put a file back, its copy is kept and the message says where. Merged into main by 2fa8ea46, ships in 1.5. Documents: functional-specification (RG-RST-04, 05, 07, RG-ARC-05, RG-COP-06), business-rules, api, data-model, storage, architecture, frontend, ui-design, windows-installer, development, testing, new-language, user guide, its screenshot and PDF, openapi.yaml, golden README. Removed: the reserved name, the detection of the set-aside folder, its exclusion from the backups and git, two error texts, one golden exchange.
<!-- SECTION:FINAL_SUMMARY:END -->
