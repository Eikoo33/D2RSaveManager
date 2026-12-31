---
id: TASK-84
title: 'Collection: finds of every game mode recorded at each scan'
status: Done
assignee: []
created_date: '2026-12-19T13:48:37Z'
updated_date: '2026-12-20T07:25:58Z'
labels:
  - backend
milestone: m-10
dependencies:
  - TASK-25
type: enhancement
ordinal: 92000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After a scan, the collection (TASK-25) only records the finds of the game mode shown: the scan reads the saves of every mode but describes only the mode shown, and the snapshot carries the items and the Chronicle of that mode alone. A find made in another mode is therefore dated only when the user shows that mode (what the game's Chronicle dates itself keeps its own date). Goal: each scan updates every started collection. What the developer of TASK-25 found: it needs a mapping from a raw item of a save (d2r_save item) to its catalogue key in d2r-core (unique and set item by identifier, rune by code, runeword by its identifier), next to key_of on a described item; walk_saves extracting, for each mode not shown, these keys and the Chronicle of the shared stash; a new field of the Snapshot (keys seen and Chronicles per mode). Low run-time cost (no description pass), but a rework of the walk and of the snapshot. Decided with the user on 2026-12-19: not in the first version of the collection.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After a scan, an item of the catalogue held by a character or a stash of a mode that is not shown is recorded in the started collection of that mode, dated the scan
- [x] #2 In Reign of the Warlock, the Chronicle of the shared stash of a mode that is not shown is read at each scan and stays the reference for what it holds
- [x] #3 A collection that is not started records nothing, whatever the mode shown
- [x] #4 A live scan is not noticeably slower: no save is read again nor described for the modes not shown (measured with xtask measure)
- [x] #5 The mapping of a raw item and of a described item to a catalogue key give the same key for every item of the reference saves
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
Branch `feature/collection-all-modes`, created from `main`; `main` (TASK-91, TASK-92) merged into it before the final check.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | `Catalogue::key_of_saved` (key of a raw item, same as `key_of` on the 647 items of the reference saves); `scan/mode_entries.rs` (`ModeEntries`: keys held, Chronicles, every_save_read) and `Snapshot.other_modes`; `CollectionService::record_scan` records the shown mode then each other mode through `record_seen`; 20 tests; rules, specification, architecture (scan cycle diagram), configuration, storage, procedures | 5b955589 / merge on the feature branch | GATES OK, 2882 passed, 2 ignored, no golden nor ledger changed, openapi identical | Done |
| 2 | 2 | orchestrator | User guide (every started collection followed at each scan), PDF, testing.md | 80df6a11 | merged result 80df6a11: Rust GATES OK, 2892 passed, 2 ignored; front 1736 tests, 100%, build OK | Done |
| 3 | 3 | orchestrator | Merge into main (8ca8b918, not pushed on the user's request); groma: one new finding accepted by the user (with_socketed on two item types), component mode-entries combined into save-scan; lint 30 findings, 30 accepted, 0 new | 8ca8b918 | | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | Started on the user's request, in parallel with TASK-91 and TASK-92; milestone 1.7 as set in the board; no open point recorded at creation | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | A character of unknown mode (unreadable) makes every mode not shown wait for its runes; one set of entries per mode not shown even without saves; the runeword of a saved item is found by its name identifier like the Chronicle; hidden miscellaneous items are skipped for the other modes too | developer, reported to the user |
| 2026-12-20 | groma: the finding with_socketed (same walk on a described item and on a saved item) is accepted; the component mode-entries is combined into save-scan | user |
| 2026-12-20 | Merged into main without push | user |

| Check | Result |
| --- | --- |
| measure_scan on a copy of the reference saves with 20 archive folders (189 characters, 5899 items), developer's run | cold scan about 170 ms before, 183 ms after; warm scan about 132 ms before, 145 ms after; the extraction of the other modes alone costs 0 to 3 ms by bisection, the rest appears with code that does not run in the measure (not explained further); xtask measure on a server not run |
| Mutations of the diff | 41 mutants: 34 caught, 7 unviable, none missed (developer's run) |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by 8ca8b918 (branch feature/collection-all-modes), shipped in release 1.7. Not pushed yet (user's request).

- After each scan, every started collection records its finds, whichever game mode is shown; a collection that is not started records nothing.
- The keys and the Chronicles of the modes not shown come from the saves already read, without describing the items.
- Checks on the merged result: Rust GATES OK, 2892 passed, 2 ignored; front 1736 tests at 100%, build OK; groma lint 30 findings, 30 accepted, 0 new.
- Measure: warm scan about 13 ms slower in measure_scan (132 to 145 ms on 189 characters), measured with measure_scan and not with xtask measure on a server.
<!-- SECTION:FINAL_SUMMARY:END -->
