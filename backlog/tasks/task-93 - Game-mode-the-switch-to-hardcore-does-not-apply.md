---
id: TASK-93
title: 'Game mode: the switch to hardcore does not apply'
status: Done
assignee: []
created_date: '2026-12-19T23:02:29Z'
updated_date: '2026-12-20T06:08:12Z'
labels:
  - frontend
  - backend
  - docs
milestone: m-10
dependencies: []
type: bug
ordinal: 101000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reported by the user on 2026-12-20: in the header, choosing Hardcore and clicking the switch button does nothing; the application stays in softcore, for the Expansion as for Reign of the Warlock.

What the orchestrator checked on 2026-12-20, on main (a7d0315f and later), with a test server on a copy of the reference saves:

| Check | Result |
|---|---|
| PUT /api/settings with gameKind rotw, hardcore true and the current settingsVersion | accepted: the answer and GET /api/status give hardcore true, settings.json holds hardcore true, the log says "Game mode: Reign of the Warlock, hardcore" |
| Reading of GameModePicker.vue (switchMode, saveSettings of config.ts) and of the settings update of the backend | nothing obviously wrong found |
| start.sh and the launch options | no option forces the game mode |

So the backend applies the switch when asked through the API; the fault is not located. Not checked: the same switch through the interface in a browser, the Expansion, a data folder that already holds settings of an older version, the installed application (which version the user runs was not asked).

First step of the task: reproduce through the interface (GameModePicker: the hardcore select, v-model on a boolean; the body really sent; the status read back; a settingsVersion that no longer matches and a silent reread), on a copy of the saves, never on the real ones.

Questions kept for the start of the task:

| Question | Why |
|---|---|
| Which application shows the bug: the installed one (which version) or a development build started with start.sh? | the fault may already be fixed or come from older settings |
| What happens on the click: an error message, the selector going back to Softcore, nothing at all? | tells a refused save from a status that does not follow |
| The lines of the log around the click (category settings, "Game mode: …", warnings) | tells whether the backend received the switch |
| Does the switch between Expansion and Reign of the Warlock work? | tells whether only hardcore is concerned |
| Milestone | to choose |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The questions of the description are asked to the user through the question dialog and their answers recorded in the notes before any development
- [x] #2 The fault is reproduced by an automated test that fails before the fix
- [x] #3 Choosing Hardcore then the switch button shows the hardcore saves of the kind of game chosen, for the Expansion and for Reign of the Warlock, and the header says Hardcore
- [x] #4 Switching back to Softcore works the same way
- [x] #5 A switch the backend refuses or cannot apply is told to the user by a message, never silently ignored
- [x] #6 A mode the user switched to is shown even without any save: the header says that mode, the lists are empty and say there is no save in this mode
- [x] #7 No fallback: the mode shown is always the one of the settings, Reign of the Warlock softcore when none is set
- [ ] #8 The setup asks the mode on a page Game mode and writes gameKind and hardcore only when settings.json does not hold them; /GAMEKIND and /HARDCORE do the same in a silent installation (manual test part 6)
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
Branch `feature/empty-game-mode`, created from `main` (a65af0c7).

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | The mode of the settings is always the mode shown, even without saves: `GameMode::shown_among`, `ModeShown`, `scan_saves_of_mode` and `Snapshot.chosen_mode` removed; end-to-end test `empty_game_mode.rs`; rules, API and architecture documents | f12db130 / a83daa9a | GATES OK, 2862 passed, 2 ignored, no golden nor ledger changed, openapi identical | Done |
| 1 | 2 | frontend-developer | `gameMode.ts` (`modeName`, `sameMode`, `noSaveInMode`): the tabs Characters, shared stash, Items, Transfer and Restore say "No save in <mode>."; the picker tells in a toast when the status shows another mode than the one asked; front-end documents | 161be413 / 0d82b75d | 101 files, 1732 tests, 100% lines and branches, build OK | Done |
| 1 | 3 | general-purpose | Setup: page "Game mode" after Languages, `gameKind` and `hardcore` written only when missing from settings.json, page skipped when both are held, `/GAMEKIND` and `/HARDCORE`; installer documents and manual test part 6 | 8e08b99f / 00b7a82c | script compiled by ISCC from the main clone (`SKIP_BUILD=1 build.sh`), setup never run | Done |
| 2 | 4 | orchestrator | User guide (first start, mode without saves, installer page) and its PDF, CLAUDE.md (`IsSetupKey` exception), testing.md figures | 6b52970d, 663cbd24 | merged result 663cbd24: Rust GATES OK, 2862 passed, 2 ignored; front 1732 tests, 100%, build OK | Done |
| 3 | 5 | user | Test in the application; manual test of the setup on a test Windows account (installer-manual-test.md, part 6) | | | To do |
| 3 | 6 | orchestrator | Merge into main on the user's word, groma scan and lint | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | The bug shows in the development build started with start.sh; after the click the selector goes back to Softcore without message; the switch between Expansion and Reign of the Warlock does not apply either; the user has no hardcore character | user |
| 2026-12-20 | A switch to a mode without saves applies: the chosen mode is shown, empty, with a text saying it holds no save | user |
| 2026-12-20 | Milestone 1.7, developed now | user |
| 2026-12-20 | No fallback at all, replacing the earlier "first mode found at the very first start": the mode is always the one of the settings, Reign of the Warlock softcore by default | user |
| 2026-12-20 | The setup asks the mode shown at the first start (kind of game, softcore or hardcore) and writes it into settings.json | user |
| 2026-12-20 | Setup: the mode keys are written only when settings.json does not hold them; a new page "Game mode" after Languages; silent parameters /GAMEKIND and /HARDCORE; the other setup keys still overwritten at an update, no task for it | user |
| 2026-12-20 | Setup details: each key judged on its own; a parameter ignored when the file holds its key; an old value "warlock" counts as held; gameModeLocked never touched; labels of the application | orchestrator |
| 2026-12-20 | Setup: parameter values compared exactly in lower case like /LANGUAGE; with one key held the page still shows both lists; the mode keys stay out of IsSetupKey; requirement EF-INS-05 | developer, to be confirmed by the user |
| 2026-12-20 | Front: the mode sentence replaces the existing empty text; the picker message is a 7 s info toast; the mode is written "Reign of the Warlock, Hardcore"; collection, buffer, favourite lists and scans unchanged in an empty mode | developer, to be confirmed by the user |

| Changed behaviour | Before | Now |
| --- | --- | --- |
| Chosen mode without saves | replaced by the first mode that has saves | shown, empty |
| Locked mode without saves | another mode shown | the locked mode shown, empty |
| 1.6 user with Expansion saves only | Expansion shown | Reign of the Warlock shown, empty, until one switch |
| Backups of a chosen mode | those of the mode shown by the saves | those of the mode chosen |

| Check | Result |
| --- | --- |
| Cause | not a failure: the rule of the mode shown (RG-MOD-03, GameMode::shown_among, ModeShown::ChosenOrFirstFound of the scan) replaced a chosen mode without saves by the first mode that has some; the picker followed it silently |
| Mutations of the backend diff | 14 mutants: 9 caught, 5 unviable, none missed (developer's run) |
| Open: `collection.start.mode` has the same format as `gameMode.name` | possible duplicate, left for the user's decision |
| Open: setup built for the compile check | holds the old executable: rebuild before the manual test |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by d084c4e5 (branch feature/empty-game-mode), shipped in release 1.7.

- Backend: the mode of the settings is always the mode shown, even without saves; the fallback to the first mode found is removed.
- Interface: the tabs say "No save in <mode>." for an empty mode; the picker tells when another mode is shown.
- Installer: page Game mode, gameKind and hardcore written only when settings.json does not hold them, /GAMEKIND and /HARDCORE.
- Checks on the merged result: Rust GATES OK (2862 passed, 2 ignored), front 1732 tests at 100%, build OK, setup script compiled; groma scan and lint: 29 findings, 29 accepted, 0 new (one component created by the scan for gameMode.ts).
- Left open: acceptance criterion 8 is not checked, the manual test of the setup on a test Windows account (installer-manual-test.md, part 6) is still to be done by the user.
<!-- SECTION:FINAL_SUMMARY:END -->
