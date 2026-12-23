---
id: TASK-179
title: 'Overlay wave 1: walking skeleton (window, shortcut, tray menu, opacity)'
status: To Do
assignee: []
created_date: '2026-12-23T22:10:31Z'
labels:
  - backend
  - frontend
  - installer
milestone: m-13
dependencies:
  - TASK-177
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 187000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
First wave: an overlay that opens above the game from end to end, showing nothing useful yet. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new crate d2r-overlay builds d2r-overlay.exe: a folded band that never takes the keyboard and a panel, both transparent and always on top
- [ ] #2 A global shortcut and a click on the band open the panel; Esc, the shortcut or the arrow fold it, and the game gets the keyboard back without a click
- [ ] #3 No window of the overlay takes the keyboard without a gesture of the user (checked by a test)
- [ ] #4 The menu of the existing notification-area icon starts the overlay, stops it and opens its settings; it shows whether the overlay runs
- [ ] #5 The overlay starts when the game runs and stops when it closes, according to a setting
- [ ] #6 The backend serves the overlay page; a second Vite entry and a shell bridge with a fake let the page run and be tested in an ordinary browser
- [ ] #7 The opacity setting applies to every surface, 50 % by default; place and shortcut are settings too
- [ ] #8 The WebView2 data folder is inside the data folder; --disable-gpu is tried in game and the result decides the default
- [ ] #9 The setup installs d2r-overlay.exe, offers to install WebView2 when it is missing, and the licence notice and the manual test procedure are updated
- [ ] #10 Start, stop, crash of the overlay, refused shortcut and missing WebView2 are logged
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
