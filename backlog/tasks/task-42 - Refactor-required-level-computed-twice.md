---
id: TASK-42
title: 'Refactor: required level computed twice'
status: In Progress
assignee: []
created_date: '2026-12-16T19:02:23Z'
updated_date: '2026-12-18T08:39:58Z'
labels:
  - backend
milestone: m-9
dependencies: []
references:
  - backend/crates/d2r-app/src/item_move/move_service.rs
modified_files:
  - backend/crates/d2r-core/src/describe/required_level.rs
  - backend/crates/d2r-app/src/item_move/move_service.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests.rs
  - doc/technical/architecture.md
  - doc/development/testing.md
type: refactor
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
d2r-app item_move::move_service::required_level describes the whole item (ItemDescriber::describe_item: name, properties, set…) to read only its required level, when an item is equipped by a move. ItemDescriber::item_required_level (d2r-core describe::required_level) computes that level alone; the description itself and the statistics (d2r-core) already call it. Goal: the item move calls it too, so that the required level has a single way. Code quality, no user-visible change.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The item move reads the required level through ItemDescriber::item_required_level and no longer describes the whole item for it
- [ ] #2 The warnings and refusals of equipping an item by a move are unchanged: the existing tests of the item move pass without change of their expectations, and the golden files are unchanged
- [ ] #3 No dead code is left: the receiver parameter that only fed the description is removed if nothing else needs it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | ItemDescriber::item_required_level made public; move_service::required_level(item) calls it instead of describe_item, its receiver parameter and the Language import removed; test the_required_level_of_the_move_is_the_one_of_the_description (a pin, green from the start: every item of Eikar, Lydia, TotoI and MuleItemIII against the description, two fixed values, one item without requirement) | bb600a22 / not merged | rust-test-runner: GATES OK, 2452 passed, 0 failed, 1 ignored, golden files unchanged | done |
| 1 | 2 | orchestrator | Documents: architecture.md (caller of check_equip), testing.md (2452 Rust tests); rules-implementation.md and the procedures checked, nothing to change | d0931af4 / not merged | links: 30 files, 0 broken; groma scan and lint: no new finding | done |
| 2 | 3 | runners, orchestrator | On the user's word: front-end and Rust runners on the merged result, merge into main, push, branch deleted, groma | to come | to come | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The task is done for the release 1.6 | user |
| 2026-12-18 | item_required_level becomes pub in d2r-core (it was pub(crate)), so that d2r-app can call it | orchestrator |
<!-- SECTION:NOTES:END -->
