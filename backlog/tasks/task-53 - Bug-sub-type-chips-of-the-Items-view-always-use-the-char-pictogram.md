---
id: TASK-53
title: 'Bug: sub-type chips of the Items view always use the char pictogram'
status: Done
assignee: []
created_date: '2026-12-17T17:53:52Z'
updated_date: '2026-12-17T19:09:59Z'
labels:
  - frontend
milestone: m-4
dependencies: []
type: bug
ordinal: 61000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Latent bug found by the documentation audit (TASK-52). In frontend/src/components/ItemsView.vue (around line 243) the sub-type chips draw their fallback pictogram with ItemTypeIcon category="char" whatever category is selected. Correct today because SUB_TYPE_CATEGORIES (line 110) only holds 'char'; adding a category to that set would give wrong pictograms. Fix: pass the selected category (query.category).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 ItemsView.vue passes the selected category instead of the literal 'char'
- [x] #2 npm run test:coverage and npm run build are green
- [x] #3 An assertion of the sub-type chips test checks the category given to their pictogram (green before and after: no red is possible while char is the only category with sub-types)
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
| 1 | F3 | frontend-developer | ItemsView.vue: pictogram of the selected category | a0758f87 / 3c03ae75 | No red possible; green: 1459 tests, 100% | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | One branch for the latent bugs and chores of the audit, feature/latent-fixes | orchestrator |
| 2026-12-17 | Criterion 1 asked for a test failing before the fix; impossible while char is the only category with sub-types, replaced by an assertion instead of adding production code for the test alone | orchestrator |

| Check | Result |
|---|---|
| Front end | 1459 tests, 82 files, 100% lines and branches, build OK |
| Backend | cargo xtask verify --without-mutants: GATES OK, 2428 passed, 1 ignored |
| Merged code | identical to the code tested (empty diff of backend/ and frontend/) |
| groma scan, groma lint | 32 findings, unchanged |
| User guide | nothing to change |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The sub-type chips of the Items view give their pictogram the selected category instead of the literal char. Merge commit 3c03ae75, ships in 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
