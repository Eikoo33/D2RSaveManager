---
id: TASK-193
title: 'Search: find items by their number of sockets, in both languages'
status: Done
assignee: []
created_date: '2026-12-26T12:31:48Z'
updated_date: '2026-12-26T17:13:00Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
priority: low
type: enhancement
ordinal: 201000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The text indexed for the search holds the number of sockets of an item in English only. Since the correction of "1 socket" (TASK-180, increment 11), the word `sockets` no longer finds the items with one socket. In French, the number of sockets is not indexed at all, so it cannot be searched.

Goal: the user finds the items by their number of sockets, in English and in French, with the singular and the plural.

Open points, to ask the user when the task starts:
- which words must find the items (`socket`, `sockets`, « emplacement », « châsse », the text the game shows);
- whether a number alone with the word finds the exact count only (`2 sockets`);
- whether an item with filled sockets counts like one with empty sockets.

Found during TASK-180 (search index of d2r-app, indexed text of the sockets).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A search for the word of the sockets finds the items with one socket and the items with several, in English
- [x] #2 The same search works in French, with the words decided at the start of the task
- [x] #3 A search for a count and the word finds the items with that number of sockets
- [x] #4 business-rules.md and rules-implementation.md describe the indexed text of the sockets
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Waits for | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|---|
| A | 1 | rust-developer | Indexed text of the sockets: eight words of both languages with the count before each; a number just before one of these words in the query becomes a phrase; `business-rules.md`, `rules-implementation.md`, `EF-RECH-02`, user guide | | `eff43137`, `83833c5e` | developer: GATES OK, 3409 passed, 2 ignored; runner running | checking |
| A | 2 | orchestrator | rust-test-runner, frontend-test-runner (the contract description of `q` changed), doc-reviewer, merge into `feature/search-sockets` | 1 | | | in progress |
| B | 3 | developers | PDF of the user guide regenerated, then merge into `main` when the user says the feature is finished | 2 | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Words that find the items with sockets. English: socket, sockets, socketed. French: serti, châsse, châsses, emplacement, emplacements. Singular and plural find every item with sockets, whatever their number | user |
| 2026-12-26 | A search with a count and the word finds the items with exactly that number of sockets | user |
| 2026-12-26 | Filled sockets count like empty ones: the total number of sockets | user |
| 2026-12-26 | The task is developed on the branch `feature/overlay` and ships with the overlay | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Changed: the task is developed on its own branch `feature/search-sockets`, created from `main`, for release 1.9 (replaces the branch `feature/overlay`) | user |

| 2026-12-26 | Increment 1 merged into feature/search-sockets (merge 5d1c66e9; work 83833c5e, documents 2caf937b, wording 5e867ed6 and 1d5e8bef). Rust runner: GATES OK, 3409 passed, 2 ignored. Front runner: 4103 tests, 162 files, 100 % lines and branches, gate without gap, build green (run at 83833c5e; only documents changed after). Left before the merge into main: PDF of the user guide, the user's word that the feature is finished. | orchestrator |

| 2026-12-26 | PDF of the user guide regenerated on feature/search-sockets (6959fe07; 64 pages; title page 1.9.0-beta from package.json). No screenshot to retake. Left: the user's word to merge into main. | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Search by number of sockets. Merge commit into main: e2dd3d90. A count typed right before a socket word finds the items with exactly that number of sockets, in English and in French. Runners on main at b0b50c95: Rust GATES OK (3490 tests, 2 ignored), front 4115 tests in 163 files, 100 % lines and branches, gate no gap, build green. User guide PDF regenerated on main (de05c6c5). Ships in release 1.9. Groma scan and lint are deferred to the end of the overlay feature (user decision of 2026-12-26), so that DoD item stays open.
<!-- SECTION:FINAL_SUMMARY:END -->
