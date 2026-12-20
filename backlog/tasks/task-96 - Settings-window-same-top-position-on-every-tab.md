---
id: TASK-96
title: 'Settings window: same top position on every tab'
status: In Progress
assignee: []
created_date: '2026-12-20T14:16:34Z'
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
