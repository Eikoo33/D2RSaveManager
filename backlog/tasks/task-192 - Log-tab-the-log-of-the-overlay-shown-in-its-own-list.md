---
id: TASK-192
title: 'Log tab: the log of the overlay shown in its own list'
status: In Progress
assignee: []
created_date: '2026-12-26T07:12:07Z'
updated_date: '2026-12-26T08:15:28Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Waits for | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|---|
| A | 1 | rust-developer | The route of the log also serves the log of the overlay, with the same filters of level and text; the export of the data holds the file of the overlay; contract, golden files, documents | | | | in progress |
| A | 2 | frontend-developer | Log tab: two sub-tabs, Application and Overlay; same filters, the filter of category hidden for the overlay; message of an empty list | 1 | | | to do |
| B | 3 | orchestrator | Runners on the merged result, doc-reviewer, merge into `feature/overlay` | 1, 2 | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | The task is started in parallel with TASK-180, on the branch `feature/overlay` | user |
| 2026-12-26 | Two sub-tabs in the Log tab: Application and Overlay, one list at a time | user |
| 2026-12-26 | The filters of level and of text apply to the list of the overlay; the filter of category is hidden for the overlay, which has one category | user |
| 2026-12-26 | The export of the data holds the file `d2r-overlay.log` | user |
<!-- SECTION:NOTES:END -->
