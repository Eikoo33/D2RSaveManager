---
id: TASK-84
title: 'Collection: finds of every game mode recorded at each scan'
status: In Progress
assignee: []
created_date: '2026-12-19T13:48:37Z'
updated_date: '2026-12-20T06:47:29Z'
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
- [ ] #1 After a scan, an item of the catalogue held by a character or a stash of a mode that is not shown is recorded in the started collection of that mode, dated the scan
- [ ] #2 In Reign of the Warlock, the Chronicle of the shared stash of a mode that is not shown is read at each scan and stays the reference for what it holds
- [ ] #3 A collection that is not started records nothing, whatever the mode shown
- [ ] #4 A live scan is not noticeably slower: no save is read again nor described for the modes not shown (measured with xtask measure)
- [ ] #5 The mapping of a raw item and of a described item to a catalogue key give the same key for every item of the reference saves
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
Branch `feature/collection-all-modes`, created from `main` (worktree `coll-feature`; TASK-91 and TASK-92 developed in parallel on their own branches).

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | Mapping of a raw item of a save to its catalogue key, same key as for a described item on every item of the reference saves; the scan extracts, for each mode not shown, the keys seen and the Chronicle of the shared stash, without describing; the snapshot carries them; every started collection is updated after a scan; logs; measure of the live scan; documents | | | In progress |
| 2 | 2 | orchestrator | testing.md, final checks, measure reported, groma | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | Started on the user's request, in parallel with TASK-91 and TASK-92; milestone 1.7 as set in the board; no open point recorded at creation | user |
<!-- SECTION:NOTES:END -->
