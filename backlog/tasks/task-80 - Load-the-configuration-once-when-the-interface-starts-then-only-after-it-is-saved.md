---
id: TASK-80
title: >-
  Load the configuration once when the interface starts, then only after it is
  saved
status: In Progress
assignee: []
created_date: '2026-12-18T20:55:39Z'
updated_date: '2026-12-18T21:07:39Z'
labels:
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
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
