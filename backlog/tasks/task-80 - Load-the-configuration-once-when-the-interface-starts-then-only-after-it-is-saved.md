---
id: TASK-80
title: >-
  Load the configuration once when the interface starts, then only after it is
  saved
status: In Progress
assignee: []
created_date: '2026-12-18T20:55:39Z'
updated_date: '2026-12-18T21:13:00Z'
labels:
  - backend
  - frontend
milestone: m-9
dependencies: []
type: bug
ordinal: 88000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User decision (2026-12-18). Today the front end asks the backend for the configuration each time a screen is shown: GET /settings when the Settings window opens and when the Scans tab is shown, GET /backup when the Settings sub-tab of the Backups tab is shown and then at each periodic refresh (usePolling). Wanted: every configuration (application settings, scan settings, backup settings) is loaded once when the interface loads, kept in the front end, and read again only right after a save that follows a change of configuration (the answer of the save, or one read after it). Showing a screen, switching the game mode or the periodic refresh no longer read the configuration. What is not configuration keeps its refresh: status, histories of scans and backups, state of the backup (last run, git state).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The configuration (GET /settings and the backup settings of GET /backup) is requested once when the interface loads: checked by tests counting the API calls
- [ ] #2 Opening the Settings window, showing the Scans tab or the Settings sub-tab of the Backups tab sends no request for the configuration; their forms are filled from the configuration kept
- [ ] #3 After a save of the application settings, of the scan settings, of the backup settings or of the game mode, the configuration kept is the one the backend answered, and every form shows it
- [ ] #4 Switching the game mode and the periodic refresh do not request the configuration; a form being edited keeps its unsaved values
- [ ] #5 The histories and the state of the backup (last run, git state, commit message following the interface language) still refresh as before
- [ ] #6 frontend.md describes when the configuration is loaded; the user guide says that a change made outside the interface shows after the page is reloaded, if that is the case
- [ ] #7 The status carries a version number of the settings; when it changes, the interface reads the configuration again by itself, unless a form holds unsaved values
- [ ] #8 A save sent with an outdated version number is refused (409 SETTINGS_CHANGED), nothing is changed, the interface reads the configuration again and shows a message of synchronisation; the refusal is logged
- [ ] #9 api.md, data-model.md, openapi.yaml, the golden files, configuration.md (log table) and functional-specification.md describe the version number and the refusal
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
| 1 | 1 | frontend-developer | Configuration kept in the front end, loaded once when the interface loads, replaced by the answer of a save; no request when a screen is shown, on a switch of mode nor by the periodic refresh | | | In progress |
| 1 | 2 | rust-developer | Version number of the settings in memory, carried by the status and by the answers of the settings and backup routes; a save with an outdated number refused 409 SETTINGS_CHANGED and logged; contract and golden files | | | In progress |
| 2 | 3 | frontend-developer | The interface follows the version number of the status (configuration read again by itself), sends it with each save, and handles the refusal with a message | | | To do |
| 3 | 4 | orchestrator | Documents, user guide if needed, groma, final runners, merge into main | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | Every configuration is loaded once when the interface loads, then only right after a save that follows a change | user |
| 2026-12-18 | The state of the backups and the histories keep their periodic refresh; GET /backup, which answers settings and state together, is still called for the state but no longer fills the form | orchestrator |
| 2026-12-18 | Protection against a change made elsewhere: a version number of the settings in the status, automatic reload of the configuration, refusal of a save made on an outdated version (rather than a date of last change, and rather than an error only at the save) | user, on the orchestrator's proposal |
| 2026-12-18 | The version number is a counter in memory starting at 1, not written to settings.json; the saves send it in an optional field, absent = no check | orchestrator |
| 2026-12-18 | Found in the code: GameModePicker read GET /settings at each change of the saves, hence at each switch of mode | orchestrator |
<!-- SECTION:NOTES:END -->
