---
id: TASK-93
title: 'Game mode: the switch to hardcore does not apply'
status: To Do
assignee: []
created_date: '2026-12-19T23:02:29Z'
labels:
  - frontend
  - backend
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
- [ ] #1 The questions of the description are asked to the user through the question dialog and their answers recorded in the notes before any development
- [ ] #2 The fault is reproduced by an automated test that fails before the fix
- [ ] #3 Choosing Hardcore then the switch button shows the hardcore saves of the kind of game chosen, for the Expansion and for Reign of the Warlock, and the header says Hardcore
- [ ] #4 Switching back to Softcore works the same way
- [ ] #5 A switch the backend refuses or cannot apply is told to the user by a message, never silently ignored
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
