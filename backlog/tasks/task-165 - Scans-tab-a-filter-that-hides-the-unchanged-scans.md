---
id: TASK-165
title: 'Scans tab: a filter that hides the unchanged scans'
status: In Progress
assignee: []
created_date: '2026-12-23T16:17:38Z'
updated_date: '2026-12-23T16:20:19Z'
labels:
  - backend
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 173000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Result of the study TASK-123. The history of the scans records every scan; at the default settings that is 144 rows a day, and the user pages through unchanged rows to find a change. Chosen form (user, dialog of 2026-12-23): a filter done by the server. Each recorded scan already says whether it changed something (ScanRecord.changed), and the history is kept in memory, so a filtered page is a walk of the list in memory, without a change of the file format. A box above the list of the Scans tab hides the unchanged scans. The block of the last scan at the top of the tab keeps reading the real last scan, without the filter. Texts of the box and of the empty filtered list: proposed by the developer in English and French, shown to the user before the merge.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 GET /api/scans takes an optional boolean parameter that hides the unchanged scans; without it the answer is the one of today; total counts the scans after the filter
- [ ] #2 A scan without a change but with unreadable files stays visible while the filter is on
- [ ] #3 The contract (the two openapi.yaml), api.md and the golden files hold the parameter; a wrong value is refused like the other booleans
- [ ] #4 A box above the history of the Scans tab turns the filter on and off; it is off at the first opening and its state is kept in the browser, like the page size
- [ ] #5 Turning the filter on or off goes back to the first page, and the pager counts the filtered scans only, without a count of the hidden ones
- [ ] #6 With the filter on and no scan left, the box stays visible and a text of its own says that no scan with a change is recorded
- [ ] #7 The state block of the tab still shows the real last scan while the filter is on
- [ ] #8 functional-specification.md (Scans tab), frontend.md, ui-design.md and the README of the scans mockup describe the filter
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
