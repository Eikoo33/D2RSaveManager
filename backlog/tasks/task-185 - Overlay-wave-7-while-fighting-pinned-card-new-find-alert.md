---
id: TASK-185
title: 'Overlay wave 7: while fighting (pinned card, new-find alert)'
status: To Do
assignee: []
created_date: '2026-12-23T22:11:01Z'
updated_date: '2026-12-31T15:03:13Z'
labels:
  - backend
  - frontend
milestone: m-13
dependencies:
  - TASK-184
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 193000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seventh wave: what stays on screen while the overlay is folded. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A pinned card stays on screen when the overlay is folded, according to its setting
- [ ] #2 A save that brings a new item of the Collection raises an alert, according to its setting, and the alert is logged
- [ ] #3 The mouse goes through the pinned cards, according to its setting
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Idea of the user (2026-12-26), a "lock" of the sub-windows: the item cards stay displayed, let the clicks through and never take the keyboard. Staying when the panel is folded, without taking the keyboard, is built in TASK-180 (user decision of 2026-12-26). The clicks going through stay here (criterion #2).

Decision of the user (2026-12-31): the goals are abandoned, so no goal stays on screen while playing. The clicks going through the pinned cards are now the last criterion.
<!-- SECTION:NOTES:END -->
