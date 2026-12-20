---
id: TASK-96
title: 'Settings window: same top position on every tab'
status: In Progress
assignee: []
created_date: '2026-12-20T14:16:34Z'
updated_date: '2026-12-20T14:23:30Z'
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
- [ ] #1 At opening, the Settings window is centred with its first tab, as today
- [ ] #2 Changing tab keeps the top edge of the window where the first tab put it: the window is not centred again
- [ ] #3 ui-design.md and frontend.md describe the rule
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Settings window aligned at the top of the backdrop, 56 px from the top, CSS only; ui-design.md 7.6 | a3638af0 | 105 files, 1788 tests, 100 % lines and branches, build OK | done |
| 2 | 2 | orchestrator | Guide screenshots that show the window (settings, log, data-tab, data-import) and PDF, once the value is validated by the user | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-20 | The window is not centred vertically: a fixed distance separates its top from the top of the application, the same on the three tabs (replaces the first idea: the measured position of the first tab) | user |
| 2026-12-20 | 56 px, close to the position of the first tab centred on a 900 px screen; to be validated on a screenshot | orchestrator, awaiting the user |
| 2026-12-20 | No new test: CSS only, happy-dom does no layout | developer |
<!-- SECTION:NOTES:END -->
