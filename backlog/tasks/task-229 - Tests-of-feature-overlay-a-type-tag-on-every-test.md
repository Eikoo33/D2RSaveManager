---
id: TASK-229
title: 'Tests of feature/overlay: a type tag on every test'
status: Done
assignee: []
created_date: '2026-12-28T10:17:40Z'
updated_date: '2026-12-28T10:44:05Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-13
dependencies:
  - TASK-228
type: chore
ordinal: 237000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-228 gave every test of main one type tag, and the checks refuse a test without a tag. The tests that exist only on feature/overlay have none, so the branch would fail its checks as soon as it takes main in. User request of 2026-12-28.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 feature/overlay contains main and its checks of the tags
- [x] #2 Every test of feature/overlay carries exactly one type tag, on each side
- [x] #3 The checks of the two sides are green on the merged result
- [x] #4 The figures by type of doc/development/testing.md are those of feature/overlay on that branch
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
| 1 | 1 | orchestrator | main merged into the code of feature/overlay, 13 conflicts, overlay code kept | 32e2498e, 8fe96aa3 | - | done |
| 2 | 2 | rust-developer | Tags of the Rust tests, 39 tags lost by the merge put back | 6b14d822 | GATES OK, 4337 tests | done |
| 2 | 3 | frontend-developer | Tags of the front end tests, on the Linux disk | af320839 / 34b43cd5 | 5213 tests, coverage without gap, build OK | done |
| 3 | 4 | orchestrator | Figures by type, comparison with main | c95c7911 | - | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Side | Type | Tests | Duration alone |
|---|---|---|---|
| Front end | component | 3114 | 13 s |
| Front end | integration | 1278 | 9 s |
| Front end | unit | 821 | 7 s |
| Backend | unit | 3536 | 17 s |
| Backend | integration | 747, one run by hand | 24 s |
| Backend | golden | 52 | 31 s |
| Backend | measure | 2 | by hand |

Comparison of main and feature/overlay (user request): the 3716 Rust tests and the 167 front end test files that both branches hold carry the same tags. Same macro, gate, Vitest settings, rules and agents.

Groma: the scan of feature/overlay creates 48 elements and reports 2 new findings. They come from the overlay work, not from the tags. Nothing committed: the curation is the choice of the user.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every test of feature/overlay carries exactly one type tag, with the same types as main for the tests they share. The branch now contains main, with its checks of the tags. The user guide is unchanged: nothing is visible to the user. Merge commit cf216601 on feature/overlay, shipped with the overlay in 2.0.
<!-- SECTION:FINAL_SUMMARY:END -->
