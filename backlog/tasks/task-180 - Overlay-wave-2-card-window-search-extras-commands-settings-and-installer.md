---
id: TASK-180
title: 'Overlay wave 2: card window, search extras, commands, settings and installer'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:36Z'
updated_date: '2026-12-26T07:05:12Z'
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
Second wave: what moved out of the first wave (TASK-179) to keep it small: moving and pinning the card, several cards, recent searches, commands, the buffer and favourite buttons of the card, the settings of place, screen and shortcut, and the installer. Part of the overlay above the game (study and decisions: TASK-148; reference document: doc/design/overlay-study.md on feature/overlay). Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card window can be moved and pinned, and several cards can be open, up to the limit decided at the start of the wave
- [ ] #2 Recent searches are kept and offered again
- [ ] #3 Typing / lists the commands, each one arriving with the screen it opens
- [ ] #4 The settings view also edits the place (left, centre, right), the screen and the keyboard shortcut
- [ ] #5 The card has its Put in the buffer and Favourite buttons; nothing moves while the game runs
- [ ] #6 The setup installs d2r-overlay.exe, offers to install WebView2 when it is missing, and the licence notice and the manual test procedure are updated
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
| A | 1 | rust-developer | Two settings in `settings.json`: place of the overlay (left, centre, right) and its keyboard shortcut (modifiers and one key, Ctrl+Space by default); settings route, `openapi.yaml`, golden files | TASK-179 increment 14b | | | in progress |
| A | 7 | rust-developer | Several card windows, up to the limit of the application; a card can be pinned and then stays when the panel is folded, without taking the keyboard; a card can be moved; messages of the card page; places of the cards | TASK-179 increment 14b | | | in progress |
| A | 9 | rust-developer | The setup installs the program of the overlay, offers to install WebView2 when it is missing; licence notice generated again; manual test of the installer | TASK-179 increment 14b | | | in progress |
| B | 2 | frontend-developer | Recent searches kept by the page and offered again in the empty field | TASK-179 increment 14c | | | to do |
| B | 3 | frontend-developer | Typing "/" lists the commands; `/fold` and `/backup` in this wave | TASK-179 increment 14c | | | to do |
| B | 4 | frontend-developer | Settings view: place and capture of the shortcut | 1 | | | to do |
| B | 8 | frontend-developer | Card page: pin, move, close of one card among several; buttons "Put in the buffer" and "Favourite" | 7 | | | to do |
| B | 5 | rust-developer | The overlay follows the settings: place, shortcut taken again when it changes, shortcut refused reported; it goes to the screen of the game window | 1, 7 | | | to do |
| C | 10 | developers, doc-reviewer, orchestrator | Documents, full check by the two runners on the merged result, groma scan and lint | 1 to 9 | | | to do |
| C | 11 | user | Trial in game from a local build, with what TASK-179 added after its own trial (automatic fold, place under the band, forced end) | 10 | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Wave 2 starts while the last increments of TASK-179 (14b, 14c) are checked; its Rust increments start from the branch of 14b | user ("enchaine sur la vague 2") |
| 2026-12-26 | Open cards: 10, the limit of the application (setting `maxFloatingCards`) | user |
| 2026-12-26 | A pinned card also stays on screen when the panel is folded (first criterion of TASK-185 brought into this wave); it never takes the keyboard | user |
| 2026-12-26 | Shortcut: free capture, at least Ctrl, Alt or Shift plus one key; Ctrl+Space stays the default; a shortcut already taken is refused with a message | user |
| 2026-12-26 | Screen: the overlay goes by itself to the screen of the game window | user |
| 2026-12-26 | The choices made during the wave are noted and asked to the user at the end of the wave, in one go, without stopping the development | user |
| 2026-12-26 | To confirm at the end: no screen setting left, main screen when the game window is not found; recent searches: the 8 last, kept by the page in the WebView2 folder of the data folder; commands of this wave: `/fold` and `/backup`; clicks through a pinned card stay in TASK-185 | orchestrator |
<!-- SECTION:NOTES:END -->
