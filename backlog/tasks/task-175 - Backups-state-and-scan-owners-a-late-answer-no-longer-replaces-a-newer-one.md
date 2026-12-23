---
id: TASK-175
title: 'Backups state and scan owners: a late answer no longer replaces a newer one'
status: Done
assignee: []
created_date: '2026-12-23T18:45:40Z'
updated_date: '2026-12-23T19:05:27Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 183000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by TASK-172 (2026-12-23). Two readings have no guard against a late answer. In backups.ts, a periodic reading of api.backup() started before the end of Back up now can land after its answer: the old state comes back until the next reading, and finishedRuns goes up twice too many, which reads the list of dated backups again for nothing; keepOverview() also receives the answers of the save and of the backup, so the rule of order has to be decided, not only a request number. In scans.ts, readOwners() has no guard either, at each new store.revision (low risk).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A reading of the backups state that started before a newer answer (reading, save or backup) never replaces it: a test makes the older answer arrive last
- [x] #2 finishedRuns counts each finished run once
- [x] #3 readOwners keeps the answer of its last request only
- [x] #4 frontend.md describes the rule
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
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | `backups.ts`: one counter `lastEvent`, moved by the start of a read and by each state kept by `keepOverview()`; `readBackups()` keeps its answer only if the counter did not move | 8725afc0 | 5 reds seen (older answer after a newer read, after Back up now, after a save; older failure; finishedRuns 3 instead of 1) | Done |
| 1 | 2 | frontend-developer | `scans.ts`: `readOwners()` with its own counter `lastOwnersRead`; documents | d3291ed9 | 1 red seen (/Gone instead of /Azula); developer pass: 4008 tests, 100% | Done |
| 2 | review | doc-reviewer | Wording of frontend.md and architecture.md | 2d199ac0 | documents only | Done |
| 2 | facts | frontend-developer | The history of an outdated read follows its own rule; known limit written; comment of readBackups made exact | 5637d6d6, 445d9c75 / merge 778320cd | PASS on ca5d217b (main merged into the branch): 4008 tests in 162 files, 100% lines (4877) and branches (3732), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Fix these two readings in release 1.8 | user |
| 2026-12-23 | Rule of order of the backups state: a read is outdated when a newer read starts or when keepOverview keeps a state (answer of a save or of Back up now) after its start; the answer of a save or of Back up now is always kept | developer, shown to the user |
| 2026-12-23 | An outdated read also keeps silent the failure of the history read in the same call; the next read comes within 5 seconds while the tab is shown | developer, shown to the user |
| 2026-12-23 | readOwners has no guard for a late failure: its catch already ignores every failure | developer |
| 2026-12-23 | A test that was never red is kept ("keeps a read that ends while Back up now is running, then the answer of the run"): it protects the rule against a numbering of every request at its start | developer, accepted by the orchestrator |

| Check | Result |
|---|---|
| Final runner | PASS on ca5d217b: 4008 tests in 162 files, 100% lines and branches, ledger empty, build OK |
| Fact found by the reviewer | the page of history of an outdated read is kept by its own rule: written in frontend.md and in the comment of readBackups |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 25 findings, 25 accepted, 0 new, 0 stale |

Known limit, written in frontend.md (criterion 2 holds for the reads, not for this case): the backend can prepare the answer of a save of the settings before the end of a backup; when this answer arrives after a read or after the answer of Back up now that already showed this backup, the older state comes back until the next read and finishedRuns counts this backup again. Deduced from the code, not reproduced. Not proved: no try in a real browser.

Documents modified: frontend.md, architecture.md, testing.md. Definition of Done item 3: nothing to change in the user guide.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The state of the Backups tab and the owners of the Scans tab keep only the answer of their last reading: an older answer that arrives late no longer brings an old state back, and a finished backup is counted once. Merge commit 778320cd on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
