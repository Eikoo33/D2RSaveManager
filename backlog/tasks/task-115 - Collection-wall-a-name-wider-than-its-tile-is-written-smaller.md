---
id: TASK-115
title: 'Collection wall: a name wider than its tile is written smaller'
status: Done
assignee: []
created_date: '2026-12-21T14:30:09Z'
updated_date: '2026-12-21T14:59:16Z'
labels:
  - frontend
milestone: m-10
dependencies: []
type: enhancement
ordinal: 123000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the wall of the Collection tab, some item names are wider than their tile: a long word ("Messerschmidt's" of Messerschmidt's Reaver) leaves the 86 px tile on both sides. Requested by the user on 2026-12-21, with a screenshot: list the names that overflow, and write them in a slightly smaller font when it is the case.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The list of the names that overflow their tile, in English and in French, is given to the user
- [x] #2 A name with a word wider than its tile is written in a slightly smaller font and stays inside the tile
- [x] #3 The names that fit keep their size
- [x] #4 ui-design.md and frontend.md describe the rule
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
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | Names measured in the browser (682 per language); nameFit: 10.5 px then 10 px for a name whose widest word leaves the tile | 2794cb01 | developer: 1952 tests | done |
| 1 | 2 | frontend-developer | Third step at 9.5 px; two screenshots of the guide retaken, PDF regenerated; step F4 of new-language.md | dc1aaafb, 32318b8f / 9d37dfb2 | on 841f47bf: 106 files, 1953 tests, 100 % lines and branches, gate without a gap, build OK | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | A name whose widest word leaves the tile is written smaller; the others keep 11.5 px | user |
| 2026-12-21 | A third step at 9.5 px for the names that do not fit at 10 px (three names) | user |
| 2026-12-21 | The names cut by the two-line limit (25 in English, 47 in French) stay as they are | user |
| 2026-12-21 | The width of a word is estimated from a table of letter widths, so the rule is tested without a browser; a missing tile takes the same size as a found one | developer |

| Check | Result |
| --- | --- |
| Names that overflowed, measured in the browser | 22 in English, 17 in French; the list was given to the user |
| After the fix, in the browser | no name leaves its tile; Messerschmidt's Reaver stays 3 px inside the padding on each side; the reduced names are exactly those that overflowed |
| Front runner on 841f47bf (main merged in) | 106 files, 1953 tests, 100 %, build OK |
| Rust backend | not touched; last runner green on the same backend (GATES OK, 3289 passed) |
| groma scan and lint on main | 31 findings, 31 accepted, 0 new |
| Wording | the passages added to ui-design.md, frontend.md and new-language.md were read by the orchestrator, not by doc-reviewer |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
On the wall of the Collection tab, a name whose widest word is wider than its tile is written in 10.5, 10 or 9.5 px instead of 11.5 px (nameFit of collectionWall.ts). No name leaves its tile any more, in English and in French. Two screenshots of the user guide retaken and its PDF regenerated. Merge commit 9d37dfb2 on main; ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
