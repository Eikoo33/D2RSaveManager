---
id: TASK-192
title: 'Log tab: the log of the overlay shown in its own list'
status: To Do
assignee: []
created_date: '2026-12-26T07:12:07Z'
labels:
  - backend
  - frontend
milestone: m-13
dependencies:
  - TASK-179
type: feature
ordinal: 200000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The overlay writes its own log file, logs/d2r-overlay.log, in the data folder. The Log tab of the application reads the file of the backend only, though it offers the category overlay. The user wants the Log tab to also read the log of the overlay, in another list than the log of the application (user decision of 2026-12-26, answer to the open point of TASK-179 "log of the overlay in the Log tab"). Open points to ask when the task is launched: how the user goes from one list to the other (sub-tab, selector), whether the filters of level and text apply to the list of the overlay, whether the export of the logs holds the file of the overlay. Work goes to the branch feature/overlay; main gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Log tab shows the lines of the log of the overlay in a list separate from the log of the application
- [ ] #2 The list of the overlay is empty, with a message, when the overlay never wrote a log
- [ ] #3 The route that serves the log of the overlay is documented in api.md and openapi.yaml, with its golden files
- [ ] #4 The requirement EF-JRN-01 and the user guide describe the list of the overlay
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
