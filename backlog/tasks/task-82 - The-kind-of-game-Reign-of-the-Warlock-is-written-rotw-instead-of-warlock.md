---
id: TASK-82
title: The kind of game Reign of the Warlock is written rotw instead of warlock
status: In Progress
assignee: []
created_date: '2026-12-18T22:46:09Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-9
dependencies: []
type: enhancement
ordinal: 90000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request (2026-12-18). The key of the kind of game Reign of the Warlock is 'warlock' (GameKind::key of d2r-core). It is written in settings.json (gameKind), served and accepted by the API (gameKind of the status, of the settings, of the saves), and it names the files per game mode of the data folder (move-buffer-warlock.json, move-buffer-warlock-hardcore.json, favourites/warlock-hardcore/). The user wants 'rotw' instead, everywhere, consistent with the dated backup folders YYYYMMDD-ROTW. The game modes are not in a published version yet, but data folders written by the development builds hold the old value: it is taken over automatically.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 settings.json, the API (status, settings, saves) and the front end use the value rotw for Reign of the Warlock; warlock is no longer written anywhere
- [ ] #2 The files per mode are named with rotw: move-buffer-rotw.json, move-buffer-rotw-hardcore.json, favourites/rotw-hardcore/
- [ ] #3 A settings.json holding gameKind warlock is read as rotw, without a warning, and rewritten with rotw at the next save of the settings
- [ ] #4 A move buffer or a folder of favourite lists named with warlock is read while its rotw counterpart does not exist, and written under the rotw name from then on, without losing its content
- [ ] #5 PUT /settings refuses warlock like any unknown value (accepted values: expansion, rotw)
- [ ] #6 The take-over of an old file is logged, checked with log_capture and listed in the table What the logs record
- [ ] #7 api.md, openapi.yaml, golden files, data-model.md, storage.md, configuration.md, business-rules.md, rules-implementation.md, the procedure new-game-mode.md and the user guide name the new value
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | Key rotw in d2r-core, take-over of warlock in settings.json and of the files per mode, logs, contract and golden files | | | In progress |
| 1 | 2 | frontend-developer | Value rotw in the types, the selector and the translation keys | | | In progress |
| 2 | 3 | orchestrator | Documents, groma, final runners, check on a copy, merge on the user's approval | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | rotw instead of warlock everywhere: settings.json, API, names of the files per mode | user |
| 2026-12-18 | The old values are taken over automatically: warlock of settings.json read as rotw and rewritten at the next save; old files per mode read while the new one does not exist, then written under the new name | user |
| 2026-12-18 | The API only accepts rotw; the Rust identifier GameKind::Warlock keeps its name (only the key changes) | orchestrator |
<!-- SECTION:NOTES:END -->
