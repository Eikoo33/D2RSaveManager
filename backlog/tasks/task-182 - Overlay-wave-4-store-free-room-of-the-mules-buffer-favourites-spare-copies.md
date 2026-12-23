---
id: TASK-182
title: >-
  Overlay wave 4: store (free room of the mules, buffer, favourites, spare
  copies)
status: To Do
assignee: []
created_date: '2026-12-23T22:10:46Z'
labels:
  - backend
  - frontend
milestone: m-13
dependencies:
  - TASK-181
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 190000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Fourth wave: where to put an item and what can be given away. Shown in the overlay and in the ordinary application. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For a chosen size, the mules are listed by free room, with the number of items of that size that still fit and the free spots on their grids
- [ ] #2 An item can be put in the move buffer from the overlay; nothing moves while the game runs
- [ ] #3 The favourite star of the card and the view of the lists work in the overlay
- [ ] #4 The rule of a spare copy and of an item better than the worn one is defined with the user, documented and shown
- [ ] #5 Each rule is also shown in the matching screen of the ordinary application
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
