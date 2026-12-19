---
id: TASK-93
title: 'Game mode: the switch to hardcore does not apply'
status: In Progress
assignee: []
created_date: '2026-12-19T23:02:29Z'
updated_date: '2026-12-19T23:06:51Z'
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
- [ ] #2 The fault is reproduced by an automated test that fails before the fix
- [ ] #3 Choosing Hardcore then the switch button shows the hardcore saves of the kind of game chosen, for the Expansion and for Reign of the Warlock, and the header says Hardcore
- [ ] #4 Switching back to Softcore works the same way
- [ ] #5 A switch the backend refuses or cannot apply is told to the user by a message, never silently ignored
- [ ] #6 A mode the user switched to is shown even without any save: the header says that mode, the lists are empty and say there is no save in this mode
- [ ] #7 The first mode that has saves is shown instead of the chosen one only while the user never chose a mode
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
Branch `feature/empty-game-mode`, created from `main`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | Check how a mode never chosen can be told from a chosen one in the settings; the scan shows the chosen mode even without saves, the first mode found only while no mode was ever chosen; tests, golden files if the output changes, rules documents | | | In progress |
| 1 | 2 | frontend-developer | What every view shows for a mode without saves (characters, stashes, items, collection, transfer, backups), an explicit empty text where it is missing; the picker keeps the mode asked; tests; front-end documents | | | In progress |
| 2 | 3 | orchestrator | User guide, final checks, groma | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | The bug shows in the development build started with start.sh; after the click the selector goes back to Softcore without message; the switch between Expansion and Reign of the Warlock does not apply either; the user has no hardcore character | user |
| 2026-12-20 | A switch to a mode without saves applies: the chosen mode is shown, empty, with a text saying it holds no save. The replacement by the first mode found only serves the very first start | user |
| 2026-12-20 | Milestone 1.7, developed now | user |

| Check | Result |
| --- | --- |
| Cause | not a failure: the rule of the mode shown (RG-MOD-03, GameMode::shown_among, ModeShown::ChosenOrFirstFound of the scan) replaces a chosen mode without saves by the first mode that has some; the switch is saved, the status then answers the replaced mode and the picker follows it silently |
| Switch through the API on a copy of the reference saves (which hold a hardcore character) | applied, as the rule says |
<!-- SECTION:NOTES:END -->
