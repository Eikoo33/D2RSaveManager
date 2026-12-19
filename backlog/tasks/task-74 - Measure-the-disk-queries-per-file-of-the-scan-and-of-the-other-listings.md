---
id: TASK-74
title: Measure the disk queries per file of the scan and of the other listings
status: Done
assignee: []
created_date: '2026-12-18T11:42:00Z'
updated_date: '2026-12-19T07:23:47Z'
labels:
  - backend
milestone: m-9
dependencies: []
modified_files:
  - backend/crates/d2r-infra/tests/measure_store_queries.rs
  - doc/development/development.md
  - doc/development/testing.md
type: spike
ordinal: 82000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of Backlog task TASK-73, which made the list of the backup copies use one listing per folder (SaveStore::list_with_kinds) instead of one disk query per file. Other callers still list a folder and then query each entry: scan/snapshot.rs (Walk::read_folder and quick_fingerprint, two queries per save file, plus with_archive_folders), scan/save_files.rs (character_files), backup/restore.rs (current), item_move/buffer.rs (folders), item_move/save_items.rs. The listing only gives the kind of an entry; the scan also needs the date and the size of each file, so the gain is not certain. Goal: measure before deciding, on a copy of the saves, never on the real ones. The user decides what is changed from the figures.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The number of disk queries and the time of a cold and of a warm scan are measured on a copy of the saves (cargo xtask measure), before any change, and written in the notes
- [x] #2 For each caller listed in the description, the notes give the queries it makes per folder and per file and what a listing with kinds (or with metadata) would save
- [x] #3 The figures and a recommendation per caller are shown to the user, who decides what is changed; each change decided becomes an increment of this task or a task of its own
- [x] #4 No behaviour changes without that decision: the golden files and the answers of the API are unchanged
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
| 1 | 1 | rust-developer | Copy of the saves, cold and warm scan timed, disk queries counted per method of SaveStore, queries per caller and what a listing with kinds or with metadata would save, recommendations | not committed | measures in the notes | Done |
| 2 | 2 | orchestrator | Figures and recommendations shown to the user: nothing changed in the code, the counting test kept | | | Done |
| 3 | 3 | rust-developer | Ignored test measure_store_queries without the prototypes, development.md and testing.md, copy of the saves deleted | a5acbbf1 / aa254b91 | GATES OK, 2 ignored; on main 2666 passed 2 ignored | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Measures of 2026-12-19 on a copy of the saves (628 files, 3 archive folders, 99 saves: 95 .d2s and 4 .d2i; 89 characters, 2,868 items), nothing changed in the code.

| Operation | list | is_regular_file | is_directory | metadata | read | Total | Duration (median) |
|---|---|---|---|---|---|---|---|
| Cold scan | 5 | 99 | 38 | 99 | 99 | 340 | 96 ms in its own process (60.5 ms once the process is warm) |
| Warm scan | 5 | 99 | 38 | 99 | 0 | 241 | 56 ms |
| Quick check (refresh_if_changed, nothing changed) | 5 | 99 | 38 | 99 | 0 | 241 | 5.88 ms |

| Listing (prototype, not committed) | Disk queries cold / warm / quick check | Cold scan | Warm scan | Quick check |
|---|---|---|---|---|
| Current | 340 / 241 / 241 | 60.5 ms | 56.7 ms | 5.88 ms |
| With kinds (list_with_kinds) | 204 / 105 / 105 | 57.2 ms | 55.6 ms | 3.28 ms |
| With kinds and metadata | 105 / 6 / 6 | 55.9 ms | 51.6 ms | 1.10 ms |

| Caller | Queries | Measured | With kinds | With metadata |
|---|---|---|---|---|
| snapshot.rs Walk (with_archive_folders, read_folder) | 1 is_directory + 1 list + 1 is_directory per candidate entry of the root (37) + 1 list per folder (4) + metadata and is_regular_file per save (+ 1 read when new or changed) | 241 warm, 340 cold | 105 warm | 6 warm |
| snapshot.rs quick_fingerprint (every liveScanSeconds while the game runs) | the same as the warm scan | 241 | 105 | 6 |
| save_files.rs character_files | 1 list + 1 is_regular_file per file of the character (k) | 9 (8 files) | 1 | no further gain |
| restore.rs current | 1 list + 37 is_directory + character_files per folder | 50 | 5 | no further gain |
| item_move/buffer.rs folders | 1 list + 37 is_directory | 38 | 1 | no further gain |
| item_move/save_items.rs owner_file | 1 is_directory + character_files (character) or 1 list + 1 is_regular_file (stash) | 10 / 3 | 2 / 2 | no further gain |

One query costs about 20 microseconds with the system cache warm. Recommendation of the developer: a listing with metadata for the scan and the quick check (the caller where it counts: about 120 queries per second while the game runs), list_with_kinds for the others (low priority, under 1 ms per action). Risks of the listing with metadata: the size and date of a directory entry may lag on NTFS while the game keeps the file open (not checked), and DirEntry::metadata does not follow symbolic links (same fallback as list_with_kinds needed). Found beside: the warm scan takes 56 ms where development.md notes 15 ms (2026-12-09); the disk explains about 5 ms of it. Instrumentation: untracked test backend/crates/d2r-infra/tests/measure_store_queries.rs of the worktree 74-spike.

| Date | Decision | By |
|---|---|---|
| 2026-12-19 | Nothing is changed in the scan nor in the quick check: the gain is a few milliseconds | user |
| 2026-12-19 | The other callers stay as they are | user |
| 2026-12-19 | No task for the warm scan at 56 ms; the measure of development.md is updated | user |
| 2026-12-19 | The counting test is kept in the repository as a measuring tool, without the listing prototypes | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The disk queries of the scan and of the other listings were measured on a copy of the saves (340 cold, 241 warm and per quick check; under 1 ms per action for the other callers). Decision of the user: no change of the production code. Kept: the ignored test measure_store_queries of d2r-infra, which counts the queries per method of SaveStore, documented in development.md with the reference figures. No golden file nor API answer changed. Runners green on main (GATES OK, 2666 passed, 2 ignored); groma: 28 findings, all accepted. Merge commit aa254b91, ships in release 1.6.
<!-- SECTION:FINAL_SUMMARY:END -->
