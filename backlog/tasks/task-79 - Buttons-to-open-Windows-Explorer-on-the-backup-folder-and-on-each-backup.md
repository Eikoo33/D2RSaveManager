---
id: TASK-79
title: Buttons to open Windows Explorer on the backup folder and on each backup
status: Done
assignee: []
created_date: '2026-12-18T20:55:18Z'
updated_date: '2026-12-19T07:51:19Z'
labels:
  - backend
  - frontend
milestone: m-9
dependencies: []
modified_files:
  - backend/crates/d2r-app/src/backup/explorer.rs
  - backend/crates/d2r-app/src/folder_opener.rs
  - backend/crates/d2r-app/src/testing/folder_opener.rs
  - doc/technical/frontend.md
  - doc/technical/ui-design.md
  - backend/crates/d2r-http/src/router/restore.rs
  - backend/crates/d2r-app/src/facade.rs
  - frontend/src/components/BackupRestore.vue
  - frontend/src/api.ts
  - doc/technical/openapi.yaml
  - doc/functional/user-guide.md
type: enhancement
ordinal: 87000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request (2026-12-18). In the Backups tab, a button at the top opens Windows Explorer in the backup folder, and each dated backup of the Restore sub-tab has a button that opens Explorer in its own folder (the dated folder of the game mode shown, Backlog task TASK-76). The browser cannot open a folder: the backend, which runs on the user's machine, starts Explorer through a new port and a new route. To decide with the user before the first increment (question dialog): where exactly the button of the top goes (Settings sub-tab next to the backup folder field, or the header of the tab) and its icon or text; what happens when the folder does not exist yet. Only the backup folder of the settings and the dated folders the application lists may be opened, never a path sent by the client. Events to log: Explorer opened on a folder, a failure to start it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A button of the Backups tab opens Windows Explorer in the backup folder of the settings; it is disabled or explains itself when no backup folder is set or the folder does not exist
- [x] #2 Each backup listed in the Restore sub-tab has a button that opens Explorer in its dated folder
- [x] #3 The route only opens the backup folder of the settings or a dated backup that the application lists for the mode shown; any other name is refused
- [x] #4 Explorer is started through a port of d2r-app with a fake in the tests: no test opens a real window
- [x] #5 The opening and its failure are logged, checked with log_capture and listed in the table 'What the logs record'
- [x] #6 api.md, openapi.yaml, golden files, architecture.md, frontend.md, functional-specification.md and the user guide describe the buttons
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
| 1 | 1 | rust-developer | POST /api/backup/open-folder and POST /api/backup/copies/{day}/open-folder through the FolderOpener port (moved to the root of d2r-app), field dirExists of BackupOverview, log lines, contract, golden files, technical documents | 3352281d | GATES OK | Done |
| 1 | 2 | frontend-developer | Button in the header of the Restore sub-tab (disabled with a tooltip when the folder is not set or missing) and a folder button per dated backup, i18n, frontend.md, ui-design.md | 84720390 / c2b44bdd | 87 files, 1564 tests, gate without any gap, build green | Done |
| 2 | 3 | orchestrator | main merged (9f3e2e55): GATES OK 2673 passed 2 ignored, front 1564 tests; then carried by the branch of TASK-77: specification, user guide, screenshots, PDF (583ab861); merge into main 97389783 | 97389783 | green on the branch of TASK-77 | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The button that opens the backup folder is in the header of the Restore sub-tab (not in the Settings sub-tab) | user |
| 2026-12-19 | No backup folder set, or folder missing on the disk: the button is disabled and its tooltip says why | user |

| 2026-12-19 | Contract: both routes answer 204 without a body; the day is checked like the other routes of a dated backup; the front end knows whether the folder can be opened from dirExists of GET /api/backup; the existing FolderOpener port is reused, the use case checking that the folder exists so that it is never created | orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-19 | A refusal to open is logged at INFO (refused by a rule); only a failure to start Explorer is a WARN | orchestrator |
| 2026-12-19 | xtask compare no longer replays any opening of a folder, refusals included | developer, accepted by the orchestrator |
| 2026-12-19 | Merged into main together with TASK-77, which changes the same screen: one retake of the screenshots | orchestrator, merge approved by the user |

Check on a copy of the reference saves (2026-12-19): dirExists false and the opening refused (404, Backup folder not found) while the backup folder does not exist; the log lines are written. Not tried: the real opening of an Explorer window, so as not to open one on the desktop of the user; it is covered by the tests with the fake opener and by the adapter already used for the log folder.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A button in the header of the Restore sub-tab opens Windows Explorer in the backup folder (disabled with a tooltip when no folder is set or when it is missing), and each dated backup has a button that opens its folder. Two routes answer 204 and only open the backup folder of the settings or a dated backup listed for the mode shown; BackupOverview gains dirExists; the FolderOpener port moved to the root of d2r-app. Requirement EF-RST-03. Runners green on the merged branch (GATES OK, 2702 passed, 2 ignored; front 1575 tests, gate without any gap, build green); groma: 30 findings, all accepted, 5 new components described. Merge commit 97389783, ships in release 1.6.
<!-- SECTION:FINAL_SUMMARY:END -->
