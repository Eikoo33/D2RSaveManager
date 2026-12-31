---
id: TASK-144
title: A surviving mutant in the backup snapshot of the facade
status: Done
assignee: []
created_date: '2026-12-21T22:02:16Z'
updated_date: '2026-12-21T22:58:41Z'
labels:
  - backend
milestone: m-11
dependencies: []
references:
  - backend/crates/d2r-app/src/facade/restore_commands.rs
modified_files:
  - backend/crates/d2r-app/src/facade/restore_commands.rs
type: bug
ordinal: 152000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
cargo-mutants reports a survivor that no line of backend/quality/mutants-survivors.txt lists. It was seen twice during the mutation runs of TASK-132, on code that TASK-132 to TASK-143 did not change:

`crates/d2r-app/src/facade/restore_commands.rs:33:13: delete field game_mode from struct ScanSettings expression in AppFacade<P>::backup_snapshot`

No test fails when `backup_snapshot` builds its `ScanSettings` without the game mode of the request. Either a test is missing (a snapshot asked for one game mode must hold the saves of that mode, not those of the default mode), or the field is not needed there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test fails when backup_snapshot drops the game mode of its ScanSettings, or the task notes show why the mutant is equivalent and the user approved what to do with it
- [x] #2 cargo-mutants on facade/restore_commands.rs (--re, count checked with --list) reports no missed mutant
- [x] #3 No line is added to backend/quality/mutants-survivors.txt without the user's approval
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
| 1 | 1 | rust-developer | Remove the redundant game_mode field of the ScanSettings of backup_snapshot; backup_dir returns the folder only | 1bb7208a / to come | cargo xtask verify --without-mutants: GATES OK, 3338 passed, 0 failed, 2 ignored; golden files and openapi.yaml unchanged; cargo-mutants on facade/restore_commands.rs: 12 mutants, 7 caught, 0 missed, 5 unviable | validated |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-21 | The mutant is equivalent: the mode of the snapshot shown is always the mode of the settings (scan_saves_and_characters copies it from ScanSettings, is_fresh refuses a snapshot of another mode), so game_mode: mode repeats what ..ScanSettings::of(&settings) already carries. The redundant line is removed, no ledger line. | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The mutant was equivalent: the mode of the snapshot shown is always the mode of the settings. The redundant game_mode field of the ScanSettings of backup_snapshot is removed and backup_dir returns the folder only (commit 1bb7208a). No behaviour change, no ledger line. Checked: cargo xtask verify --without-mutants GATES OK (3338 passed, 0 failed, 2 ignored), golden files and openapi.yaml unchanged; cargo-mutants on facade/restore_commands.rs: 7 caught, 0 missed, 5 unviable. The front end is unchanged since its last green run (2006 tests, build ok). No document needed a change; nothing visible to the user. groma scan after the merge: created 0, refreshed 122; lint: 31 findings, all accepted, 0 new. Merged into main by commit 2ddcd0d6; ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
