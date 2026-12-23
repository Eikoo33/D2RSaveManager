---
id: TASK-180
title: 'Overlay wave 2: search, item card and overlay settings'
status: To Do
assignee: []
created_date: '2026-12-23T22:10:36Z'
labels:
  - frontend
  - backend
milestone: m-13
dependencies:
  - TASK-179
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 188000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Second wave: the overlay becomes useful in game with the search and the card of an item. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The panel searches the items with the quick filters and shows the results and their copies
- [ ] #2 A result opens the card of the item in its own window, which can be moved, closed and pinned
- [ ] #3 The freshness line shows when the saves were read, and what is shown is read again when the revision changes
- [ ] #4 Recent searches are kept and offered again
- [ ] #5 Typing / lists the commands, each one arriving with the screen it opens
- [ ] #6 The settings view of the overlay edits opacity, place, shortcut and start-up, and opens on the order of the tray menu
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
