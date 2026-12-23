---
id: TASK-149
title: Facade tests wait without limit for a backup that never starts
status: Done
assignee: []
created_date: '2026-12-22T18:01:30Z'
updated_date: '2026-12-23T15:31:40Z'
labels:
  - backend
milestone: m-11
dependencies: []
priority: low
type: bug
ordinal: 157000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found on 2026-12-22 by the developer of the backend increment of TASK-121, on the code before that increment.

Four tests of `facade::tests` (crate `d2r-app`) wait without limit for a backup copy to start:
- `a_collection_is_not_restored_while_a_copy_runs`
- `an_import_is_refused_while_a_backup_runs`
- `a_dated_collection_is_neither_started_nor_deleted_while_a_backup_or_a_work_runs`
- `a_backup_is_not_deleted_while_a_copy_runs`

Under the mutant `delete !` on `if !self.saves.is_directory(&source)` in `BackupService::run`, the copy never starts and these tests never end. cargo-mutants reports a timeout, which the full mutation run counts as a survivor. This mutant is not in `backend/quality/mutants-survivors.txt`.

Consequence: the full mutation run (`cargo xtask mutants`, disabled for releases today) would fail on it the day it is turned back on. The same wait would also hang the test suite, instead of failing it, if a real regression stopped the copy from starting.

Fix expected: these tests wait with a limit and fail with a clear message when the copy has not started in time. No line is added to the ledgers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each of the four tests waits for the start of the copy with a limit and fails with a message that names what was awaited
- [x] #2 Under the mutant delete ! on the is_directory test of BackupService::run, the four tests fail instead of hanging: cargo-mutants reports it caught, checked with --re on backup.rs
- [x] #3 No other test of d2r-app waits without limit for the same signal: checked by a search, the result written in the task
- [x] #4 No line is added to backend/quality/mutants-survivors.txt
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
| 1 | 1 | rust-developer | New helper `d2r_app::testing::bounded_wait::received` (limit of 10 s, failure message naming what was awaited); the four facade tests wait for the start of the copy through it | 387d6103 | developer: `cargo test --workspace` green | Done |
| 1 | 2 | rust-developer | The fakes that a facade test releases wait with the same limit (`recorded_backups.rs`, `archive_commands.rs`, `move_commands.rs`); convention written in testing.md, pitfall of cargo-mutants `--in-diff` in CLAUDE.md | bb1d20c0 / merge of main 244a8dd7 | PASS on bb1d20c0: `cargo xtask verify --without-mutants` GATES OK, 3374 passed, 0 failed, 2 ignored; the two openapi.yaml identical | Done |
| 2 | review | doc-reviewer | Wording of testing.md and architecture.md | 5de4daa3 / merge 23fe6faf | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | One shared helper in the `testing` module instead of a `recv_timeout` written in each test | developer, accepted by the orchestrator |
| 2026-12-23 | The rule covers both directions: a test that waits for a signal of a fake, and a fake that waits to be released by the test | developer, accepted by the orchestrator |

| Check | Result |
|---|---|
| Criterion 1 | the four tests call `received`, which fails with the name of what was awaited |
| Criterion 2 | cargo-mutants with `--re` on `backup.rs`: the mutant `delete !` of `BackupService::run` (line 293) was Timeout before, caught after |
| Criterion 3 | search of `recv()` in the backend: none left in a test; the only one is production code (`show_with` of `tray_loop.rs`) |
| Criterion 4 | `backend/quality/mutants-survivors.txt` unchanged |
| Final runner | PASS on bb1d20c0 (the commit after it holds documents only): GATES OK, 3374 passed, 2 ignored |
| Front end | not touched by the task |
| doc_links | 0 problems |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale |

Remarks of the reviewer left for later (outside the lines of the task): testing.md says the `testing` module is excluded from mutations, which is false for `log_capture.rs`, `trash.rs` and `bounded_wait.rs`; architecture.md says `received` waits for a signal sent to a test, and it also serves a fake released by the test. Noted in TASK-152.

Documents modified: testing.md, architecture.md, CLAUDE.md. Definition of Done item 3: nothing visible to the user.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every wait of a facade test on a channel has a limit of 10 seconds, through the helper bounded_wait::received: a test fails with the name of what it awaited instead of hanging, and the mutant that timed out is now caught. Merge commit 23fe6faf on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
