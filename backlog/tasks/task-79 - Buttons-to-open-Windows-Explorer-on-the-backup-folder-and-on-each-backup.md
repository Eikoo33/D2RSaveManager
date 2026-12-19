---
id: TASK-79
title: Buttons to open Windows Explorer on the backup folder and on each backup
status: In Progress
assignee: []
created_date: '2026-12-18T20:55:18Z'
updated_date: '2026-12-19T06:51:44Z'
labels:
  - backend
  - frontend
milestone: m-9
dependencies: []
type: enhancement
ordinal: 87000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request (2026-12-18). In the Backups tab, a button at the top opens Windows Explorer in the backup folder, and each dated backup of the Restore sub-tab has a button that opens Explorer in its own folder (the dated folder of the game mode shown, Backlog task TASK-76). The browser cannot open a folder: the backend, which runs on the user's machine, starts Explorer through a new port and a new route. To decide with the user before the first increment (question dialog): where exactly the button of the top goes (Settings sub-tab next to the backup folder field, or the header of the tab) and its icon or text; what happens when the folder does not exist yet. Only the backup folder of the settings and the dated folders the application lists may be opened, never a path sent by the client. Events to log: Explorer opened on a folder, a failure to start it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A button of the Backups tab opens Windows Explorer in the backup folder of the settings; it is disabled or explains itself when no backup folder is set or the folder does not exist
- [ ] #2 Each backup listed in the Restore sub-tab has a button that opens Explorer in its dated folder
- [ ] #3 The route only opens the backup folder of the settings or a dated backup that the application lists for the mode shown; any other name is refused
- [ ] #4 Explorer is started through a port of d2r-app with a fake in the tests: no test opens a real window
- [ ] #5 The opening and its failure are logged, checked with log_capture and listed in the table 'What the logs record'
- [ ] #6 api.md, openapi.yaml, golden files, architecture.md, frontend.md, functional-specification.md and the user guide describe the buttons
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
| 1 | 1 | rust-developer | POST /api/backup/open-folder and POST /api/backup/copies/{day}/open-folder through the FolderOpener port, field dirExists of BackupOverview, log lines, contract, golden files, api.md, data-model.md, configuration.md | | | In progress |
| 1 | 2 | frontend-developer | Button in the header of the Restore sub-tab (disabled with a tooltip when the folder is not set or missing) and one button per dated backup, i18n, frontend.md, ui-design.md | | | In progress |
| 2 | 3 | orchestrator | functional-specification.md, user guide with its screenshot and PDF, runners on the feature branch, check on a copy, merge into main, groma | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The button that opens the backup folder is in the header of the Restore sub-tab (not in the Settings sub-tab) | user |
| 2026-12-19 | No backup folder set, or folder missing on the disk: the button is disabled and its tooltip says why | user |

| 2026-12-19 | Contract: both routes answer 204 without a body; the day is checked like the other routes of a dated backup; the front end knows whether the folder can be opened from dirExists of GET /api/backup; the existing FolderOpener port is reused, the use case checking that the folder exists so that it is never created | orchestrator |
<!-- SECTION:NOTES:END -->
