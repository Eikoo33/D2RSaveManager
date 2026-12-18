---
id: TASK-73
title: 'Bug: the list of the backup copies is slow at its first opening'
status: In Progress
assignee: []
created_date: '2026-12-18T11:17:56Z'
updated_date: '2026-12-18T11:18:03Z'
labels:
  - backend
milestone: m-9
dependencies: []
type: bug
ordinal: 81000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User report of 2026-12-18. The Restore sub-tab of the Backups tab takes long to show the dated copies the first time it is opened after the application or the machine started; later openings are fast. Cause read in the code: backup::copies::list_copies counts the characters of each dated folder with one disk query per file (is_directory for each entry that may be an archive folder, is_regular_file for each .d2s), in the dated folder and in its archive folders, and nothing is kept. Measured on the user's copies folder (read-only): 35 dated folders, 100 sub-folders, 19,226 files, 3,059 .d2s, so about 20,000 queries; 0.08 s once the folders are in the cache of Windows, long when they are not. The listing of a folder already gives the kind of each entry: one listing per folder is enough. No file content is read at this step.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Listing the copies makes one listing per dated folder and per archive folder, and no disk query per file: checked by a test that counts the calls of the store
- [ ] #2 The answer of GET /api/backup/copies is unchanged: same dated folders, newest first, same numbers of characters, an unlistable dated or archive folder still counts none, an unlistable copies folder is still the only error; the golden files do not change
- [ ] #3 A .d2s entry that is not a regular file, and a folder whose name cannot be an archive folder, are still not counted
- [ ] #4 The other uses of the store (scan of the saves, backup, restore) behave as before
- [ ] #5 architecture.md describes the listing with the kind of each entry if the port changes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
- [ ] #6 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #7 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #8 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #9 groma scan and groma lint run after the merge and reported
- [ ] #10 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The slowness is at the opening of the Restore sub-tab, the first time only | user |
| 2026-12-18 | Measured first on the running application, read-only: list 0.08 s warm, a date 0.06 to 0.6 s, a sheet 0.02 s | user asked, orchestrator measured |
| 2026-12-18 | Fix now, for the release 1.6: one listing per folder, the count of characters kept on the screen | user (task), orchestrator (approach) |
<!-- SECTION:NOTES:END -->
