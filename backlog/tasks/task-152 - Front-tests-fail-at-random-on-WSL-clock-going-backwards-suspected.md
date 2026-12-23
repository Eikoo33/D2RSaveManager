---
id: TASK-152
title: Front tests fail at random on WSL (clock going backwards suspected)
status: Done
assignee: []
created_date: '2026-12-23T08:56:59Z'
updated_date: '2026-12-23T16:26:55Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 160000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Full passes of the front tests sometimes fail on a few assertions in files the change did not touch (2026-12-23: ItemMoveDialog 'oublie les réorganisations…', CharacterDetail '↓ stops at the last item', CharactersView '"Select all" follows the name filter', ItemsView 'a click selects the item and shows its card…', StashDetail 'cannot be selected: a tab of stacks alone…', also App, dropdown, MoveView, FavouritesView, SetPanel, ItemFilters). The same pass run again is green, and each file alone is green. Lead found by a developer: on WSL, Date.now() was seen going back by 712 ms within 40 s; Vue ignores an event whose timestamp is earlier than the moment its listener was attached (_vts <= invoker.attached), so a click of a test is lost when the clock goes back between the mount and the click. Not reproduced on purpose yet. Open point to ask at start: fix on the machine (WSL time sync), in the test setup (a clock that never goes back), or both.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The cause of the random failures is shown by a reproduction (clock set back on purpose, or another cause found)
- [x] #2 Twenty full passes of npm run test:coverage in a row on WSL are green
- [x] #3 The pitfall and its remedy are written in doc/development/development.md (front-end tests from WSL)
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
| 1 | 1 | frontend-developer | Reproduction of the lost click with a clock set back; `monotonicClock.fixture.ts` (`monotonic(now)`), installed on `Date.now` before each test file by `vitest.setup.ts` (`setupFiles` of `vitest.config.ts`); `monotonicClock.test.ts` (9 tests, the reproduction kept as a guard); documents | f690adc9, f8080b21, 4bb531a8 / merge of main b9bb0834 | PASS on b9bb0834: 3893 tests in 160 files, 100% lines (4744) and branches (3630), ledger empty, build OK, no failure on the first pass | Done |
| 2 | review | doc-reviewer | Wording of development.md, testing.md, architecture.md | merge 0c031e7d | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence of 2026-12-23, from two developers: Date.now() went back by about 712 to 735 ms, up to twice in 60 s, on this WSL machine. trigger() of Vue Test Utils dates its event with Date.now() + 1, and Vue ignores an event dated before its listener was attached. A simulated step back of 700 ms loses the click. Load does not explain the failures: 14 green passes out of 16 repeated ones, failures at a load of 4 as well as 20.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Open point answered: the fix is made in the tests (a clock that never goes back in the test setup); nothing to change on the machine; the WSL time setting is only described in development.md | user |

From TASK-149 (2026-12-23), two lines of documents to correct with this task: testing.md says the `testing` module is excluded from mutations (false for `log_capture.rs`, `trash.rs`, `bounded_wait.rs`, see `exclude_globs` of `backend/.cargo/mutants.toml`); architecture.md, bullet `bounded_wait`: `received` also serves a fake that waits to be released by the test.

Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The fix is in the set-up of the tests; the time setting of WSL is only documented | user |
| 2026-12-23 | The guarded clock moves 1 ms forward when the machine goes back, then follows the machine again. A clock frozen at the greatest value seen loses a native click on a parent listener (seen red) | developer, accepted by the orchestrator |
| 2026-12-23 | Fake timers keep the hand: `vi.useFakeTimers()` and `vi.setSystemTime()` replace the whole `Date`, `useRealTimers()` gives the guarded clock back | developer |

| Check | Result |
|---|---|
| Criterion 1, the cause | Vue ignores an event when `e._vts <= invoker.attached`; both come from `Date.now()`; `trigger()` of Vue Test Utils dates its event `Date.now() + 1`. With a clock set back by 700 ms every 100 ms, the whole suite gives 122 then 126 failures without the guard and 0 with it. The WSL log of the machine holds 7 lines "Time jumped backwards" |
| Criterion 2 | 20 passes of `npm run test:coverage` in a row green. No natural jump of the clock happened during them: the proof of the fix is the simulated one |
| Criterion 3 | development.md, section about the clock that goes back |
| Final runner | PASS on b9bb0834 (the commit after it holds documents only): 3893 tests in 160 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 28 findings, 28 accepted, 0 new, 0 stale |

Not proved: why WSL sets its clock back; development.md only names the two sources that can set it. Remark left open: `trash.rs` (`FakeTrash`) is mutated by cargo-mutants while the comment of `backend/.cargo/mutants.toml` says the fakes are not; either the list or the comment is to complete.

Documents modified: development.md, testing.md, architecture.md, CLAUDE.md. Definition of Done item 3: nothing visible to the user.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The random failures of the front tests on WSL came from the clock going back: Vue ignores a click dated before its listener. The tests now run on a clock that never goes back, installed by their set-up; the application code is unchanged. Twenty passes in a row are green. Merge commit 0c031e7d on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
