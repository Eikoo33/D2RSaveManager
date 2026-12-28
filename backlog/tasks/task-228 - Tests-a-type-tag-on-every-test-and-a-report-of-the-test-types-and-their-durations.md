---
id: TASK-228
title: >-
  Tests: a type tag on every test, and a report of the test types and their
  durations
status: Done
assignee: []
created_date: '2026-12-28T08:48:00Z'
updated_date: '2026-12-28T10:15:32Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-15
dependencies: []
type: chore
ordinal: 236000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user wants to know which types of tests the project runs, and how long each type takes. Nothing in a test says its type today: it is only deduced from its folder and from the table 'Test levels' of doc/development/testing.md. User request of 2026-12-28. The list of types and the form of the tag on the Rust side (cargo test has no native tag) are asked to the user before development.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A report gives, for the front end and the backend, each type of test with its number of tests and its duration
- [x] #2 Every test of the front end carries the tag of its type
- [x] #3 Every test of the backend carries the tag of its type
- [x] #4 The tests of one type can be run alone, on each side
- [x] #5 A check fails when a test carries no tag or an unknown tag, on each side
- [x] #6 doc/development/testing.md lists the types, their meaning and the command that runs each one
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
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 0 | 0 | runners | Baseline of the tests and their durations | - | green, one worker start timeout of the front end on /mnt/c | done |
| 1 | 1 | rust-developer | Crate d2r-test-tag, tag on every Rust test, step tags of cargo xtask verify, cargo xtask test-types | d1f64354, 3dcee9b1, 4c1d3afd, b773e13d / 9bf2e3a4 | GATES OK, 3722 tests, 38 mutants: 33 caught, 5 unviable | done |
| 1 | 2 | frontend-developer | Tags declared in Vitest, tag on every front end test, guard before each test | 05a41489 / cacef829 | 4304 tests, coverage without gap, build OK | done |
| 2 | 3 | orchestrator, doc-reviewer | testing.md, architecture.md, development.md, CLAUDE.md, developer agents | 4036a3d6, 620ed09d, 40984653 | - | done |
| 3 | 4 | runners | Merged result | 9bf2e3a4 / 3ef3d21b | GATES OK, front end green | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-28 | Five types: unit, component, integration, golden, measure | user |
| 2026-12-28 | Backend: one attribute above each test, from a small macro of the workspace | user |
| 2026-12-28 | Front end: the tag is at the top of the file; a file that mixes types tags its groups or its tests instead, so that each test has exactly one type | user (mixed files), orchestrator (form) |
| 2026-12-28 | No full mutation run in the report | user |
| 2026-12-28 | integration = reference saves, real executables, whole App.vue, or a real file of the project read as data (contract, style sheets, index.html); golden = output compared to a file of testdata/golden | orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-28 | A test that itself reads a real file of the project is integration; the embedded game tables and translations stay unit | orchestrator, developer accepted |
| 2026-12-28 | The macro crate stays on the Groma map, with a description | user |
| 2026-12-28 | The front end runner is not required to work on a Linux copy | user |

| Side | Type | Tests | Duration alone |
|---|---|---|---|
| Front end | component | 2687 | 12 s |
| Front end | integration | 998 | 6 s |
| Front end | unit | 619 | 6 s |
| Backend | unit | 2959 | 10 s |
| Backend | integration | 710 | 20 s |
| Backend | golden | 51 | 29 s |
| Backend | measure | 2 | by hand |

Front end durations on the Linux disk (whole suite 16 s, 5 min 13 s on /mnt/c). Backend durations measured just before nine tests moved from unit to integration.

2026-12-28, user: the front end tests now always run on the Linux disk. This replaces the earlier answer of the same day.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every test carries exactly one type tag: unit, component, integration, golden or measure. Backend: attribute #[tag(…)] of the new crate d2r-test-tag, checked by the step tags of cargo xtask verify, counted by cargo xtask test-types. Front end: native tags of Vitest, checked before each test. One type runs alone with cargo test __unit or vitest --tagsFilter unit. The report by type is in the notes. The user guide is unchanged: nothing is visible to the user. Merge commit 3ef3d21b, shipped in 1.10. To know: feature/overlay and 1.8.x have untagged tests; they will fail the checks when main is merged into them, or they into main, until they are tagged.
<!-- SECTION:FINAL_SUMMARY:END -->
