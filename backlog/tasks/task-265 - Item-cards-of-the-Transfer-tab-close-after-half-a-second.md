---
id: TASK-265
title: Item cards of the Transfer tab close after half a second
status: Done
assignee: []
created_date: '2026-12-30T12:18:21Z'
updated_date: '2026-12-30T13:37:45Z'
labels:
  - frontend
milestone: m-15
dependencies: []
priority: medium
type: enhancement
ordinal: 273000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A card of the Transfer tab closes by itself 1 second after the mouse leaves its item and the card. The user finds this too long: a card left behind hides the grids for a while. A trial at 0.5 second was tried on 2026-12-30 on the reference saves, and the user chose it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In Move and in Favourites, a card closes 0.5 second after the mouse has left its item and the card
- [x] #2 A card is still open just before 0.5 second, and stays open when the mouse comes back in time
- [x] #3 A pinned card, and a card that holds the keyboard focus, stay open as before
- [x] #4 The documents and the user guide no longer give 1 second for this closing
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
| 1 | 1 | frontend-developer | The delay, its tests, the documents. On the branch of TASK-264, in a commit of its own | 0ea80586d / cc0d3fd34 | 4827 tests, 100 %, build OK | done |
| 2 | 2 | orchestrator | Last mentions of the old delay, runners on the merged result, Groma | b29f64cb6 | front 4833 tests (675 unit, 3011 component, 1147 integration), 100 % of lines and branches, build OK, on fec564f2e; Rust 4151 passed, 2 ignored (3302 unit, 796 integration, 53 golden), GATES OK without the mutations, on 8a290448a (same backend) | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | 0.5 second instead of 1, after a trial | user |
| 2026-12-30 | Same branch as TASK-264, `feature/other-button-icons`: one update of the guide and one merge for both | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A card of the Transfer tab closes 0.5 second after the mouse leaves its item and the card, instead of 1 second. A pinned card, and a card that holds the keyboard focus, stay open as before.

Checks on the merged result, the same tree as `main` at fc7e44e50: front 4833 tests (675 unit, 3011 component, 1147 integration), 100 % of lines and branches, build OK, on fec564f2e; Rust 4151 passed, 2 ignored (3302 unit, 796 integration, 53 golden), GATES OK without the mutations, on 8a290448a (same backend). Groma scan and lint: 0 new finding.

Merged by cc0d3fd34, with TASK-264. Ships in release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
