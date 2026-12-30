---
id: TASK-247
title: >-
  Mercenary tab: resistances and advanced statistics at the right of the
  statistics
status: Done
assignee: []
created_date: '2026-12-29T18:19:59Z'
updated_date: '2026-12-29T18:54:30Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: enhancement
ordinal: 255000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the Character tab, a wide window shows the resistances and the advanced statistics at the right of the main statistics. On the Mercenary tab they are always on a second row, under the doll and the statistics, with empty room at the right. The user asks for the same layout as the Character tab (2026-12-29).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In a wide window, the resistances then the advanced statistics stand at the right of the statistics of the mercenary, as on the Character tab
- [x] #2 When the room is too small, they go under the doll and the statistics, as today
- [x] #3 Both tabs take their layout from the same rules
- [x] #4 The Character tab does not change, and the auras of the side window keep their place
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | shared layout, documents | `3b437f6b` / `e289f656` | green | done |
| 2 | 2 | orchestrator | check in the browser, doc-reviewer, guide and PDF, Groma, merge | `365c02d2`, `5b3dd2af`, `d08a8e85` / `e289f656` | 4668 passed in 180 files, no gap, build OK | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | same layout as the Character tab | user |

| 2026-12-29 | merge into `main` accepted once everything is green | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The resistances and the advanced statistics stand at the right of the statistics on the Mercenary tab, as on the Character tab. The guide is 1440 px wide, too narrow for this layout: its pictures keep the blocks under the statistics, which is right at that width.

Release 1.10. Merge commit e289f656 into main (feature/sheet-polish). Front end: 4668 tests passed in 180 files, coverage gate without a gap, vue-tsc and build OK (runner, d08a8e85). The backend is not changed, so cargo xtask verify was not run again: its last green is the one of TASK-233. Groma: 4 components added, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
