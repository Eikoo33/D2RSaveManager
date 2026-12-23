---
id: TASK-152
title: Front tests fail at random on WSL (clock going backwards suspected)
status: To Do
assignee: []
created_date: '2026-12-23T08:56:59Z'
updated_date: '2026-12-23T15:31:40Z'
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
- [ ] #1 The cause of the random failures is shown by a reproduction (clock set back on purpose, or another cause found)
- [ ] #2 Twenty full passes of npm run test:coverage in a row on WSL are green
- [ ] #3 The pitfall and its remedy are written in doc/development/development.md (front-end tests from WSL)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence of 2026-12-23, from two developers: Date.now() went back by about 712 to 735 ms, up to twice in 60 s, on this WSL machine. trigger() of Vue Test Utils dates its event with Date.now() + 1, and Vue ignores an event dated before its listener was attached. A simulated step back of 700 ms loses the click. Load does not explain the failures: 14 green passes out of 16 repeated ones, failures at a load of 4 as well as 20.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Open point answered: the fix is made in the tests (a clock that never goes back in the test setup); nothing to change on the machine; the WSL time setting is only described in development.md | user |

From TASK-149 (2026-12-23), two lines of documents to correct with this task: testing.md says the `testing` module is excluded from mutations (false for `log_capture.rs`, `trash.rs`, `bounded_wait.rs`, see `exclude_globs` of `backend/.cargo/mutants.toml`); architecture.md, bullet `bounded_wait`: `received` also serves a fake that waits to be released by the test.
<!-- SECTION:NOTES:END -->
