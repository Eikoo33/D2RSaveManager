---
id: TASK-251
title: Every tab comes back where it was left
status: In Progress
assignee: []
created_date: '2026-12-29T19:32:35Z'
updated_date: '2026-12-29T19:35:07Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: enhancement
ordinal: 259000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The list of the Items tab keeps its scroll position when the user goes to another tab and comes back (TASK-248). The other tabs go back to their top, because the browser forgets the position of an element that leaves the page. The user asks for the same behaviour everywhere (2026-12-29).

Areas that lose their position, measured in the browser: the grid of the characters and the open sheet; the windows of the Collection, Backups and Scans tabs; the filters and the card of the chosen item in the Items tab. The Transfer tab did not scroll with the test data: to check.

`useKeptScroll` of `keptScroll.ts` serves an area that is always there. An area that comes and goes, such as the open sheet, needs an adaptation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Characters, Collection, Transfer, Backups and Scans come back at the scroll position the user left
- [ ] #2 The open sheet of a character and the card of an item come back at their position, as long as they show the same character or the same item
- [ ] #3 An area whose content was replaced by another one starts at its top
- [ ] #4 An item or a character asked for by another tab is shown, whatever the position kept
- [ ] #5 Coming back to a tab makes no additional load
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | positions kept in the other tabs, the open sheet and the item card, documents | | | in progress |
| 2 | 2 | orchestrator | runner, doc-reviewer, PDF if the guide changes, Groma, merge | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | every tab keeps its position, in 1.10, started now | user |
<!-- SECTION:NOTES:END -->
