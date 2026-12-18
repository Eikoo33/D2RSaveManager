---
id: TASK-75
title: 'Log tab: level filter named as a minimum, hierarchy of the levels shown'
status: To Do
assignee: []
created_date: '2026-12-18T15:13:53Z'
updated_date: '2026-12-18T15:17:10Z'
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
- [ ] #1 Each entry of the level filter of the Log tab says it is a minimum: 'Debug and more serious' (everything), 'Information and more serious', 'Warning and more serious', 'Error only'; same in French
- [ ] #2 The Log tab shows the hierarchy of the levels, from the most to the least serious: Error, Warning, Information, Debug
- [ ] #3 The hint of the log level setting of the Settings tab gives the same hierarchy
- [ ] #4 The filter still answers the chosen level and the more serious ones; the Level column of the table still names the single level of each line
- [ ] #5 frontend.md, ui-design.md, the user guide (screenshot log.png, PDF) describe it
- [ ] #6 The Log tab shows the level written at present (the log level setting), and marks the entries of the filter below it as not written at present; they stay selectable, for the older lines of the file
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
