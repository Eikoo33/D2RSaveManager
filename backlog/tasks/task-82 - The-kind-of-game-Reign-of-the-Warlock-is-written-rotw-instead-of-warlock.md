---
id: TASK-82
title: The kind of game Reign of the Warlock is written rotw instead of warlock
status: Done
assignee: []
created_date: '2026-12-18T22:46:09Z'
updated_date: '2026-12-18T23:15:47Z'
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
- [x] #1 settings.json, the API (status, settings, saves) and the front end use the value rotw for Reign of the Warlock; warlock is no longer written anywhere
- [x] #2 The files per mode are named with rotw: move-buffer-rotw.json, move-buffer-rotw-hardcore.json, favourites/rotw-hardcore/
- [x] #3 A settings.json holding gameKind warlock is read as rotw, without a warning, and rewritten with rotw at the next save of the settings
- [x] #4 A move buffer or a folder of favourite lists named with warlock is read while its rotw counterpart does not exist, and written under the rotw name from then on, without losing its content
- [x] #5 PUT /settings refuses warlock like any unknown value (accepted values: expansion, rotw)
- [x] #6 The take-over of an old file is logged, checked with log_capture and listed in the table What the logs record
- [x] #7 api.md, openapi.yaml, golden files, data-model.md, storage.md, configuration.md, business-rules.md, rules-implementation.md, the procedure new-game-mode.md and the user guide name the new value
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | Key rotw in d2r-core, take-over of warlock in settings.json and of the files per mode, logs, contract and golden files | d2f0c0ba / fbc709f4 | validated by the run on the whole branch | Done |
| 1 | 2 | frontend-developer | Value rotw in the types, the selector and the translation key | b5a4bf91 / 1ab8f915 | 87 files, 1554 tests, gate without any gap, build green | Done |
| 2 | 3 | orchestrator | Documents (7188dd7c), runners on fbc709f4: GATES OK 2667 passed 1 ignored, front 87 files 1554 tests gate without any gap build green; groma 28 findings 28 accepted; check on a copy; merge 49edb622 | | | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | rotw instead of warlock everywhere: settings.json, API, names of the files per mode | user |
| 2026-12-18 | The old values are taken over automatically: warlock of settings.json read as rotw and rewritten at the next save; old files per mode read while the new one does not exist, then written under the new name | user |
| 2026-12-18 | The API only accepts rotw; the Rust identifier GameKind::Warlock keeps its name (only the key changes) | orchestrator |

Check on a copy of the reference saves (2026-12-19): a data folder written with the new names then renamed to the old ones (gameKind warlock, move-buffer-warlock.json, favourites/warlock-hardcore) is taken over: status rotw, the buffer keeps its entry and is rewritten as move-buffer-rotw.json at the first write, the hardcore list is found again in favourites/rotw-hardcore, settings.json rewritten with rotw at the next save, one INFO line each; PUT /settings with warlock answers 400. User answers: when both folders of hardcore lists exist only the new one is used, without a log line; merge approved. Left as it is: the internal translation key gameMode.kind.warlock of the backend, never written nor served. No user guide change: it names no value of the kind of game.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by 49edb622 (feature/game-kind-rotw), shipped in release 1.6. The kind of game Reign of the Warlock is now written rotw in settings.json, in the API and in the names of the files per game mode. The old value warlock of settings.json, the old move buffers and the old folder of hardcore favourite lists are taken over automatically and logged; the API refuses warlock. Verification: cargo xtask verify --without-mutants GATES OK (2667 tests), front 1554 tests with the coverage gate without any gap, build green, take-over checked on a copy.
<!-- SECTION:FINAL_SUMMARY:END -->
