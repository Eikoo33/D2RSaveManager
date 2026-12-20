---
id: TASK-88
title: 'Collection: protect the collection files'
status: To Do
assignee: []
created_date: '2026-12-19T19:03:04Z'
updated_date: '2026-12-20T06:24:56Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-10
dependencies: []
type: enhancement
ordinal: 96000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The collection of each game mode lives only in the data folder (collection/<mode>.json). Neither the save backups nor the git sync of the saves cover it: a lost or damaged data folder loses the collection (on Reign of the Warlock the Chronicle rebuilds most of it, on Expansion nothing does). Goal: the collection can be recovered after a loss. Open questions for the user: how (copied with each save backup into the dated folder, pushed with the git sync, a manual export / import, or several of these); whether the restore is automatic or by hand; which milestone. To check first: what the backup and the git sync really cover today (stated here from the orchestrator's memory, not verified in the code).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What the save backups and the git sync cover today is checked in the code and written in the task
- [ ] #2 The user chose how the collection files are protected and how they are restored
- [ ] #3 A collection file is protected by the chosen means without any change to the real saves
- [ ] #4 A protected collection can be restored, and an unreadable or older copy never overwrites a newer collection without a confirmation
- [ ] #5 The protection and the restore are logged, and the rule is in storage.md, business-rules.md and the user guide
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
