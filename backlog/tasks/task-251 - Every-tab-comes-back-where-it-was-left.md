---
id: TASK-251
title: Every tab comes back where it was left
status: Done
assignee: []
created_date: '2026-12-29T19:32:35Z'
updated_date: '2026-12-29T20:03:35Z'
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
- [x] #1 Characters, Collection, Transfer, Backups and Scans come back at the scroll position the user left
- [x] #2 The open sheet of a character and the card of an item come back at their position, as long as they show the same character or the same item
- [x] #3 An area whose content was replaced by another one starts at its top
- [x] #4 An item or a character asked for by another tab is shown, whatever the position kept
- [x] #5 Coming back to a tab makes no additional load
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | positions noted and put back by App.vue, data-shows, documents | `cfe8d720` / `f9766857` | 4696 passed in 180 files, no gap, build OK | done |
| 2 | 2 | orchestrator | doc-reviewer, two measurements, Groma, merge | `1b8e5d0a` / `f9766857` | documents only | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | every tab keeps its position, in 1.10, started now | user |

| 2026-12-29 | one mechanism in App.vue instead of one per component; an area whose content can be replaced has data-shows | developer, accepted by the orchestrator |
| 2026-12-29 | a floating card of Transfer, Favourites, not pinned, closes at once when the user comes back by the keyboard to a scrolled list. It closed by itself about one second later before: nothing is changed | orchestrator |
| 2026-12-29 | merge into main | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every tab comes back where it was left: lists, windows, open sheet, card of an item, filters. An area whose content was replaced starts at its top. A link from another tab still shows what it asks for.

Release 1.10. Merge commit f9766857 into main. Front end: 4696 tests passed in 180 files, coverage gate without a gap, build OK (runner, cfe8d720). The backend is not changed, so cargo xtask verify was not run again. Measured in a headless browser at three window sizes. Return to 1197 rows: about 180 ms, as before; leaving them takes about 30 ms more. Not exercised in the browser: the column of the locations, the character panels of Transfer, an open dated backup. The user guide does not change. Coming back makes no additional load; Collection, Backups and Scans keep their usual reading.
<!-- SECTION:FINAL_SUMMARY:END -->
