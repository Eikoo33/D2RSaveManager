---
id: TASK-67
title: 'Restore: keep the set-aside versions in the data folder, not in the saves'
status: To Do
assignee: []
created_date: '2026-12-17T19:01:19Z'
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
