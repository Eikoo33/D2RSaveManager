---
id: TASK-172
title: 'Histories: a late answer no longer replaces a newer one'
status: Done
assignee: []
created_date: '2026-12-23T18:27:30Z'
updated_date: '2026-12-23T18:45:40Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 180000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of the front end (2026-12-23), already noted in TASK-165. usePagedHistory.load (pagedHistory.ts) writes its answer without checking that it is the last request started. An older answer still on its way (the 5-second poll, Scan now, a previous click) can replace a newer one: the Scans tab can list unchanged scans under a ticked box, or the page of before, until the next poll. The module is shared with the Backups tab.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Only the answer of the last request started is shown, in the Scans and Backups histories: a test makes an older answer arrive after a newer one
- [x] #2 A failure of an outdated request shows no error
- [x] #3 frontend.md describes the rule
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
| 1 | 1 | frontend-developer | `usePagedHistory.load` numbers its requests and drops the answer of an older one; comments and test names of the module translated | 71cf17d8 | red seen: `['older']` instead of `['newer']` | Done |
| 1 | 2 | frontend-developer | The failure of an older request is dropped: `load()` does not reject, no toast | dffbaced | red seen: promise rejected "too late" | Done |
| 1 | 3 | frontend-developer | Same rule for `readLast()` of `scans.ts` (the last scan shown) | 15b832d8 | red seen: id 45 instead of 46 | Done |
| 1 | 4 | frontend-developer | Documents | 803b5089 | PASS on 803b5089: 3987 tests in 162 files, 100% lines (4859) and branches (3716), ledger empty, build OK | Done |
| 2 | review | doc-reviewer | Wording of frontend.md and of the line of architecture.md | 1a16fc2b / merge 777b3802 | PASS on 5b532032 (main merged into the branch): 3987 tests in 162 files, 100% lines and branches, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Fix the defect (answer "Oui, les trois" to the proposed fixes) | user |
| 2026-12-23 | `readLast()` of the scans had the same race and starts together with `load()` in `readScans()`: fixed in the same task, in its own commit | developer, accepted by the orchestrator |
| 2026-12-23 | The module has no loading nor error state: none added | developer |
| 2026-12-23 | The two neighbouring readings without this guard (`api.backup()` in `readBackups()` with `keepOverview()`, and `readOwners()`) get their own task in 1.8 | user |

| Check | Result |
|---|---|
| Final runner | PASS on 5b532032: 3987 tests in 162 files, 100% lines and branches, ledger empty, build OK |
| Facts checked by the reviewer | four, all right (counter `lastRequest` before the writes of page and history, the catch that leaves without throw, counter `lastRead`) |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 25 findings, 25 accepted, 0 new, 0 stale |

Not proved: no try in a real browser with a slow backend.

Documents modified: frontend.md (usePagedHistory, readScans), architecture.md (line of pagedHistory.ts), testing.md. Definition of Done item 3: nothing to change in the user guide.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In the Scans and Backups histories, only the answer of the last request started is shown: the late answer or failure of an older request is dropped. The last scan shown follows the same rule. Merge commit 777b3802 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
