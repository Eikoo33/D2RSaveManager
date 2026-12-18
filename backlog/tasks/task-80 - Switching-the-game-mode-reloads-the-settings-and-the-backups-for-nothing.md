---
id: TASK-80
title: Switching the game mode reloads the settings and the backups for nothing
status: To Do
assignee: []
created_date: '2026-12-18T20:55:39Z'
labels:
  - frontend
milestone: m-9
dependencies: []
type: bug
ordinal: 88000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User report (2026-12-18). When the game mode is switched in the header, the application reloads the settings and, in the Backups tab, everything, although neither depends on the mode shown (only the list of the Restore sub-tab does). Cause found in the code: GameModePicker.switchMode calls changed() of store.ts after saving the mode, which raises the revision that every view watches, so every view reads its data again (settings, backup settings and history, scans). To confirm with the user before the first increment (question dialog): which screens they saw reload (the Settings sub-tab of the Backups tab, the Settings window, the Scans tab) and what should stay untouched. Expected: a switch of mode only reloads what depends on the mode (characters, shared stashes, items, transfer, buffer, favourite lists, list of the backups to restore).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The user's answer on the screens concerned is recorded in the decisions table before the first increment
- [ ] #2 Switching the mode does not read the settings again nor the backup settings and history: checked by tests that count the API calls
- [ ] #3 A form being edited in the Backups tab or the Scans tab keeps its unsaved values through a switch of mode
- [ ] #4 The views that depend on the mode still reload on a switch: characters, shared stashes, items, transfer, buffer, favourite lists, list of the backups to restore
- [ ] #5 frontend.md describes what a switch of mode reloads
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
