---
id: TASK-75
title: 'Log tab: level filter named as a minimum, hierarchy of the levels shown'
status: Done
assignee: []
created_date: '2026-12-18T15:13:53Z'
updated_date: '2026-12-18T15:37:50Z'
labels:
  - frontend
  - docs
milestone: m-9
dependencies: []
type: enhancement
ordinal: 83000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the Log tab of the Settings window, the level filter is a minimum (choosing debug also shows info, warn and error), but its entries are named like single levels, which reads as an exact filter. Keep the behaviour, name the entries as minimums and show the hierarchy of the levels (follow-up of TASK-39).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each entry of the level filter of the Log tab says it is a minimum: 'Debug and more serious' (everything), 'Information and more serious', 'Warning and more serious', 'Error only'; same in French
- [x] #2 The Log tab shows the hierarchy of the levels, from the most to the least serious: Error, Warning, Information, Debug
- [x] #3 The hint of the log level setting of the Settings tab gives the same hierarchy
- [x] #4 The filter still answers the chosen level and the more serious ones; the Level column of the table still names the single level of each line
- [x] #5 frontend.md, ui-design.md, the user guide (screenshot log.png, PDF) describe it
- [x] #6 The Log tab shows the level written at present (the log level setting), and marks the entries of the filter below it as not written at present; they stay selectable, for the older lines of the file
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Entries of the level filter named as minimums; line giving the hierarchy of the levels; same hierarchy in the hint of the log level setting | e104cccf / a009a62d | 84 files, 1488 tests, gate without a gap, build OK | Done |
| 2 | 2 | frontend-developer | Level written at present recalled in the Log tab; filter entries below it marked 'not written at present', still selectable | 6998bf8a / 78627cb5 | 84 files, 1494 tests, gate without a gap, build OK | Done |
| 3 | 3 | orchestrator | Documents, screenshots settings.png and log.png, PDF; merge into main; groma | docs commit on the branch / e36d96c9 (main) | front-end tree of main = 6998bf8a, PDF apart; groma scan created 0, lint 29 findings, 29 accepted, 0 new | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The filter by level stays a minimum; its entries are renamed to say so, and the hierarchy of the levels is shown | user |
| 2026-12-18 | The Log tab recalls the level written and marks the entries below it; they stay selectable, for the older lines of the file | user |
| 2026-12-18 | The hierarchy and the level written are two faint lines under the filters; the level written is read with the lines (opening, Refresh, change of a filter); settings that cannot be read show the lines without the reminder | developer, accepted by the orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into `main` by `e36d96c9` (branch `feature/log-level-filter-labels`); ships in release 1.6.

**What changed** (front end only, the filter behaves as before)
- The entries of the level filter of the Log tab are named as minimums: Debug and more serious, Information and more serious, Warning and more serious, Error only.
- The Log tab gives the hierarchy of the levels (Error > Warning > Information > Debug) and recalls the level written at present; a filter entry below it is marked 'not written at present' and stays selectable.
- The hint of the log level setting gives the same hierarchy.

**Checks**
- Front-end runner on `6998bf8a` (same front-end tree as `main`, PDF of the guide apart): 84 files, 1494 tests, coverage gate without a gap, build OK.
- Backend untouched since the run of TASK-39 (`GATES OK`, 2547 passed): `cargo xtask verify` not run again.
- groma after the merge: scan created 0, lint 29 findings, 29 accepted, 0 new.
- Both tabs looked at on a test server (copy of the reference saves): labels, hierarchy, level written and mark shown.

**Documents modified**: functional-specification.md (EF-JRN-03), frontend.md, ui-design.md, user-guide.md (settings.png, log.png, PDF), testing.md.
<!-- SECTION:FINAL_SUMMARY:END -->
