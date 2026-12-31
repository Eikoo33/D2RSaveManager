---
id: TASK-96
title: 'Settings window: same top position on every tab'
status: Done
assignee: []
created_date: '2026-12-20T14:16:34Z'
updated_date: '2026-12-20T14:38:54Z'
labels:
  - frontend
milestone: m-10
dependencies: []
type: enhancement
ordinal: 104000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Settings window is centred on the screen, so it moves up or down when the tab changes, its tabs having different heights. User request (2026-12-20): the window stays at the same height when the tab changes; the reference is the position it has with its first tab (Settings).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Changing tab keeps the top edge of the window where the first tab put it: the window is not centred again
- [x] #2 ui-design.md and frontend.md describe the rule
- [x] #3 The window keeps at most the same 112 px under it; the panel of the tab scrolls inside and the bottom buttons stay visible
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
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Settings window aligned at the top of the backdrop, at a fixed distance from the top, CSS only; ui-design.md 7.6 | a3638af0, 9a86314d | | done |
| 1 | 2 | frontend-developer | Same distance kept under the window (max-height), the panel of the tab scrolls inside | 7b0c0ef0 | | done |
| 1 | 3 | frontend-developer | Bottom buttons kept visible under the scrolling panel (sticky) | 0efa0c0c | 105 files, 1788 tests, 100 % lines and branches, build OK, on 0efa0c0c | done |
| 2 | 4 | orchestrator | Guide screenshots settings, log, data-tab, data-import retaken on a copy of the reference saves; PDF | 561fca67 | no code change | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-20 | The window is not centred vertically: a fixed distance separates its top from the top of the application, the same on the three tabs (replaces the first idea: the measured position of the first tab) | user |
| 2026-12-20 | 56 px, close to the position of the first tab centred on a 900 px screen; to be validated on a screenshot | orchestrator, awaiting the user |
| 2026-12-20 | No new test: CSS only, happy-dom does no layout | developer |

| 2026-12-20 | 112 px instead of 56 px, after the first screenshot | user |
| 2026-12-20 | The same distance is kept under the window at most, and the content scrolls when it would go past it | user |
| 2026-12-20 | The scroll is on the panel of the tab: the title and the tab bar stay in place | orchestrator |
| 2026-12-20 | The bottom buttons stay fixed under the scrolling panel | user |

Checks: front runner on 0efa0c0c: 1788 tests in 105 files, 100 % lines and branches, build OK; the code merged is identical. Backend unchanged since the Rust run of TASK-88 (GATES OK, 3008 passed). groma after the merge: scan ok, nothing created; lint unchanged (34 findings, 28 accepted, 6 new and 2 stale lines, all from TASK-88, awaiting the user).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by 9a8d1fd8; ships in release 1.7.

The Settings window no longer moves when the tab changes: it opens 112 px from the top of the application on its three tabs. It keeps at most the same 112 px under it: the panel of the tab then scrolls inside, and the bottom buttons stay visible. CSS only (SettingsDialog.vue), rule in ui-design.md 7.6, four guide screenshots retaken and the PDF regenerated.

Checks: front runner green (1788 tests, 100 % lines and branches, build OK); backend unchanged.
<!-- SECTION:FINAL_SUMMARY:END -->
