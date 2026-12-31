---
id: TASK-184
title: 'Overlay wave 6: follow (character, speed breakpoints, collection, session)'
status: To Do
assignee: []
created_date: '2026-12-23T22:10:56Z'
updated_date: '2026-12-31T15:10:36Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-13
dependencies:
  - TASK-183
  - TASK-178
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 192000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Sixth wave: the progress of a character and of the player. Shown in the overlay and in the ordinary application. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Character view shows resistances, speeds, magic find, gold, the quests with a pending reward and the missing waypoints
- [ ] #2 The speed breakpoints have a source validated by the user, a documented rule and their display
- [ ] #3 The Collection view shows progress, last finds and missing items
- [ ] #4 The Session view shows the runs counted as decided by the runs study, the gains since its start, the new items of the saves and a backup button
- [ ] #5 The start of a session and a backup asked from the overlay are logged
- [x] #6 The command /goals of the overlay, announced as not available yet, is removed with its texts, its tests and its line in functional-specification.md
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
| Date | Decision | By |
|---|---|---|
| 2026-12-31 | The goals (a runeword, a set, a level) are abandoned: the user sees no interest in them. Their storage, their view and their log lines leave this task | user |
| 2026-12-31 | The command /goals, already listed in the overlay as not available yet, is removed in this task | orchestrator (consequence of the line above) |

Done ahead of the wave (2026-12-31): the command /goals is removed, commit 9a7b4dbd, merge d3609872. Runner green on the merged content: 6298 tests in 223 files, coverage gate without gap, build without warning.
<!-- SECTION:NOTES:END -->
