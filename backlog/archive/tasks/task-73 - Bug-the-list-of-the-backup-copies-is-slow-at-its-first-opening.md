---
id: TASK-73
title: 'Bug: the list of the backup copies is slow at its first opening'
status: Done
assignee: []
created_date: '2026-12-18T11:17:56Z'
updated_date: '2026-12-18T11:53:21Z'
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
- [x] #1 Listing the copies makes one listing per dated folder and per archive folder, and no disk query per file: checked by a test that counts the calls of the store
- [x] #2 The answer of GET /api/backup/copies is unchanged: same dated folders, newest first, same numbers of characters, an unlistable dated or archive folder still counts none, an unlistable copies folder is still the only error; the golden files do not change
- [x] #3 A .d2s entry that is not a regular file, and a folder whose name cannot be an archive folder, are still not counted
- [x] #4 The other uses of the store (scan of the saves, backup, restore) behave as before
- [x] #5 architecture.md describes the listing with the kind of each entry if the port changes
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | `SaveStore::list_with_kinds` (`ListedEntry`, `EntryKind`), `FsSaveStore` takes the kind from the listing, `list_copies` makes one listing per folder, `FakeDisk` counts the calls | 72cbcaed, 5fc711dc (coverage of a test closure) / 1ea29026 | first run refused: 2 missed lines in fs_save_store.rs; second run GATES OK, 2466 passed, 1 ignored | Done |
| 1 | 2 | orchestrator | architecture.md, testing.md | 33de8a4c / 1ea29026 | front end on 1ea29026: 83 files, 1467 tests, no gap, build OK | Done |
| 2 | 3 | rust-developer | `list_with_kinds` without a default: `FakeStore`, `GatedStore`, `Changing`, `MemoryStore` write their own | bc616117 / f8f7ab88 | GATES OK, 2468 passed, 1 ignored, golden files unchanged | Done |
| 2 | 4 | rust-developer | `read_folder` shared by `list` and `list_with_kinds` of `FsSaveStore` | bd7b6abf / f8f7ab88 | same run | Done |
| 2 | 5 | orchestrator | architecture.md, testing.md | 38214e36 / f8f7ab88 | groma scan: created 0; lint: 29 findings, 29 accepted, 0 new | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The slowness is at the opening of the Restore sub-tab, the first time only | user |
| 2026-12-18 | Measured first on the running application, read-only: list 0.08 s warm, a date 0.06 to 0.6 s, a sheet 0.02 s | user asked, orchestrator measured |
| 2026-12-18 | Fix now, for the release 1.6: one listing per folder, the count of characters kept on the screen | user (task), orchestrator (approach) |

| 2026-12-18 | groma finding on `list` + `list_with_kinds` of fs_save_store.rs: factorised (`read_folder`), no accepted line | user |
| 2026-12-18 | `list_with_kinds` is mandatory in the port, no default implementation | user |
| 2026-12-18 | The other callers that query each file (scan, restore, buffer, item move) are measured first: Backlog task TASK-74 | user |
| 2026-12-18 | Not checked: the gain at a cold start on the user's machine (needs a restart of Windows) | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The list of the backup copies makes one listing per folder (the folder of the copies, each dated folder, each archive folder) and no disk query per file: about 136 listings instead of about 20,000 queries on the user's folder. `SaveStore::list_with_kinds` is a mandatory method of the port; `FsSaveStore` takes the kind of an entry from the listing and follows only links and unknown kinds. The answer of GET /api/backup/copies and the golden files are unchanged.

Merge commits on main: 1ea29026 and f8f7ab88. Ships in release 1.6.

Checks: cargo xtask verify --without-mutants GATES OK (2468 passed, 0 failed, 1 ignored); front end 83 files, 1467 tests, coverage gate without gap, build OK; groma scan created 0, groma lint 29 findings, 29 accepted, 0 new. Documents modified: doc/technical/architecture.md, doc/development/testing.md. Not user-visible: user guide unchanged. Follow-up: TASK-74.
<!-- SECTION:FINAL_SUMMARY:END -->
