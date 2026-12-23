---
id: TASK-179
title: 'Overlay wave 1: the overlay in game, item search and item card'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:31Z'
updated_date: '2026-12-23T22:38:24Z'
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
First wave of the overlay above the game: the overlay opens in game from end to end, searches an item and shows its card. Part of the overlay above the game (study and decisions: TASK-148; reference document: doc/design/overlay-study.md on feature/overlay). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2), a new crate of the backend workspace, showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new crate d2r-overlay builds d2r-overlay.exe: a folded band that never takes the keyboard and a panel, both transparent and always on top, at the top centre of the main screen
- [ ] #2 Ctrl+Space and a click on the band open the panel; Esc, Ctrl+Space or the arrow fold it, and the game gets the keyboard back without a click; a shortcut already taken by another program is reported
- [ ] #3 No window of the overlay takes the keyboard without a gesture of the user (checked by a test)
- [ ] #4 The panel searches the items as the Items tab does, with the quick filters All, Unique, Set, Runeword, Magic and rare, Bases; arrows and Enter choose a result with the keyboard
- [ ] #5 A result opens the card of the item in its own window beside the panel, with its copies and their owners; one card at a time, which can be closed
- [ ] #6 The freshness line shows when the saves were read, and what is shown is read again when the revision changes
- [ ] #7 The menu of the existing notification-area icon starts the overlay, stops it and opens its settings, and shows whether the overlay runs; no second icon
- [ ] #8 The overlay starts when the game runs and stops when it closes, according to a setting
- [ ] #9 A settings view inside the overlay edits the opacity and the start with the game; the opacity applies to every surface, 50 % by default
- [ ] #10 The backend serves the overlay page; a second Vite entry and a shell bridge with a fake let the page run and be tested in an ordinary browser
- [ ] #11 The WebView2 data folder is inside the data folder; --disable-gpu is tried in game and the result decides the default
- [ ] #12 Start, stop and crash of the overlay, a refused shortcut, a missing WebView2 and a written overlay setting are logged
- [ ] #13 The overlay is tried from a local build: the installer is not changed by this wave
- [ ] #14 The overlay never simulates a key press: giving the keyboard to the panel does not go through a path that sends input to Windows (checked by a test)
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
| Wave | # | Agent | Content | Waits for | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|---|
| A | 1 | rust-developer | New crate `d2r-overlay`: the pure logic of the overlay, without a window (states folded, open, card, settings; messages of the page; orders of the tray icon; place of the windows) | | | | in progress |
| A | 2 | rust-developer | Two settings in `settings.json`: opacity of the overlay and start with the game; settings route, `openapi.yaml`, golden files | | | | in progress |
| A | 3 | frontend-developer | Second Vite entry `overlay.html`; bridge between the page and the window, with its fake; empty band and panel with the textures of the application; opacity applied to every surface | | | | in progress |
| A | 4 | rust-developer, outside the repository | Keyboard trial on the throw-away prototype: give the keyboard to the panel without a simulated key, explain why the band took the keyboard; tried in game by the user | go-ahead of the user | | | to do |
| B | 5 | rust-developer | The real windows behind a trait: band, panel, card; transparency, always on top, Ctrl+Space, fold that gives the keyboard back; page limited to the address of the backend; WebView2 data folder in the data folder; `tao`, `wry`, `global-hotkey` added and their licences checked | 1, 4 | | | to do |
| B | 6 | frontend-developer | Search in the panel: field, quick filters, results, choice with the arrows and Enter, freshness line, reading again when the revision changes | 3 | | | to do |
| B | 7 | frontend-developer | Card of an item in its window, with its copies and their owners; one card at a time, which can be closed | 3 | | | to do |
| B | 8 | frontend-developer | Settings view of the overlay: opacity and start with the game | 2, 3 | | | to do |
| C | 9 | rust-developer | Channel between the tray icon and the overlay (open the settings, stop); one instance of the overlay per data folder | 5 | | | to do |
| C | 10 | rust-developer | Menu of the tray icon: start, stop, settings, state shown; start when the game starts and stop when it closes, according to the setting | 2, 9 | | | to do |
| C | 11 | rust-developer | The overlay stops by itself when the backend no longer answers; a crash of the overlay is detected and logged | 9 | | | to do |
| D | 12 | user | Trial in game from a local build: the three display modes, the keyboard, the band, the search and the card | 5 to 11 | | | to do |
| D | 13 | user and orchestrator | Trial of `--disable-gpu` in game; the result sets the default | 12 | | | to do |
| D | 14 | developers, then doc-reviewer | Documents: architecture, front end, configuration, functional specification, design, development, testing | 12 | | | to do |
| D | 15 | orchestrator | Full check by the two runners, merge into `feature/overlay`, groma scan and lint | 14 | | | to do |

Events to log: overlay started, stopped, crashed; shortcut refused; WebView2 missing; overlay setting written; order received from the tray icon.

Increments 1, 2 and 3 run in parallel, each in its own worktree created from `feature/overlay`. Increments 6, 7 and 8 start once 3 is merged. No window is opened on the user's desktop without their go-ahead (increments 4, 12, 13).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scope of the first wave, decided by the user on 2026-12-23

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The first wave gives the overlay in game, the search of an item and its card | user |
| 2026-12-23 | In the wave: menu of the icon (start, stop, settings), start with the game, opacity setting | user |
| 2026-12-23 | Out of the wave: the installer; the overlay is tried from a local build | user |
| 2026-12-23 | The card shows the item and its copies; the buffer and favourite buttons come later | user |
| 2026-12-23 | One card at a time, opened and closed; moving, pinning and several cards come later | user |
| 2026-12-23 | The settings are edited inside the overlay, in its own settings view | user |
| 2026-12-23 | Shortcut Ctrl+Space, fixed for this wave | user |
| 2026-12-23 | Search with the quick filters and keyboard choice; recent searches, the already-owned line and Find room come later | user |
| 2026-12-23 | Place: top centre of the main screen, fixed for this wave | user |
| 2026-12-23 | The study document (TASK-177) is finished and reviewed before any code of this wave | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Acceptable: the window library asks Windows which window is in the foreground only to compare it with its own; nothing of the game is read nor kept; the documentation says so | user |
| 2026-12-23 | The overlay must never simulate a key press: the wave finds a way to give the keyboard to the panel that does not go through the simulated left Alt of `tao` `set_focus` | user |
| 2026-12-23 | The band took the keyboard at three moments of the in-game test: the wave finds why and tests it | finding of the developer, kept by the orchestrator |
| 2026-12-23 | The tray menu needs its own channel to the overlay: the named pipe of `--quit` carries no message | finding of the developer |

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The executable is a new crate `backend/crates/d2r-overlay/` of the existing Cargo workspace; the page is a second entry of `frontend/`; no top-level `overlay/` folder | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Increments table approved; increments 1, 2 and 3 launched | user |
<!-- SECTION:NOTES:END -->
