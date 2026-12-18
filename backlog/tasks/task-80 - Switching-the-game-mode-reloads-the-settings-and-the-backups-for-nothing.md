---
id: TASK-80
title: Switching the game mode reloads the settings and the backups for nothing
status: To Do
assignee: []
created_date: '2026-12-18T20:55:39Z'
updated_date: '2026-12-18T21:02:55Z'
labels:
  - frontend
milestone: m-9
dependencies: []
type: bug
ordinal: 88000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User report (2026-12-18). When the game mode is switched in the header, the application seems to reload the settings and, for the backups, everything. Read in the code, to be confirmed against what the user saw: (1) GameModePicker.switchMode sends the two fields of the mode with PUT /settings, the backend then reads the saves again, the front end reads the status again and calls changed() of store.ts, which raises store.revision; (2) the views that watch the revision read their data again: characters, items, transfer panels, move buffer, favourite lists, set and unique panels; BackupRestore closes the open copy and reads its list again; (3) no view reads the settings again on a switch: GET /settings is sent only when the Settings window opens and when the Scans tab is shown, GET /backup when the Settings sub-tab of the Backups tab is shown, then by their periodic refresh (usePolling), which does not depend on the mode. Open question for the user before any increment: which screen they saw reload and what they expected to stay untouched (the open copy of the Restore sub-tab closed? a form reset? a loading message?).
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
