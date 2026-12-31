---
id: TASK-89
title: 'Copies boxes: one loading shared by the boxes of a unique and of a runeword'
status: Done
assignee: []
created_date: '2026-12-19T20:39:18Z'
updated_date: '2026-12-19T21:17:14Z'
labels:
  - frontend
  - docs
milestone: m-10
dependencies: []
modified_files:
  - frontend/src/copiesLoading.ts
  - frontend/src/copiesLoading.test.ts
  - frontend/src/components/UniquePanel.vue
  - frontend/src/components/RunewordPanel.vue
  - doc/technical/frontend.md
  - doc/technical/architecture.md
  - doc/development/testing.md
type: refactor
ordinal: 97000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
groma lint reports the functions load of RunewordPanel.vue and UniquePanel.vue as alike (TASK-87): same sequence, an API call, an answer ignored when the item changed meanwhile, a toast on failure, a loading flag. The user chose to factor them (2026-12-19): one loading shared by the two boxes, without any change of what the user sees.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 RunewordPanel and UniquePanel load their copies through one shared piece of code; each keeps only its own API call and its own reload key
- [x] #2 The behaviour of the two boxes is unchanged: their existing tests pass without change of their assertions
- [x] #3 groma lint no longer reports the two load functions as alike
- [x] #4 frontend.md and architecture.md describe the shared loading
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
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | `useCopiesLoading` (`copiesLoading.ts`) used by `UniquePanel` and `RunewordPanel`; its tests; frontend.md, architecture.md | `7d644f1e` / `f625cbcf` | 100 files, 1720 tests, 100% lines and branches, build OK; groma lint 29 findings, 29 accepted, 0 new | Merged |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-19 | The two load functions are factored rather than accepted as a groma finding | user |
| 2026-12-19 | A composable generic over the key, each panel giving its key and its API call | developer, accepted by the orchestrator |
| 2026-12-19 | No user guide change: nothing visible changes (Definition of Done item checked as not applicable) | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The boxes of a unique and of a runeword load their copies through one composable, useCopiesLoading; each panel keeps its request key and its API call. No visible change. Runner green (1720 tests in 100 files, 100% lines and branches, build OK); groma lint no longer reports the two load functions. Merge commit into main: f625cbcf. Ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
