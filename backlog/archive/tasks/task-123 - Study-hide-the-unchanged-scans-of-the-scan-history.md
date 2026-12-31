---
id: TASK-123
title: 'Study: hide the unchanged scans of the scan history'
status: Done
assignee: []
created_date: '2026-12-21T17:13:08Z'
updated_date: '2026-12-23T16:18:16Z'
labels:
  - frontend
  - backend
milestone: m-11
dependencies: []
type: spike
ordinal: 131000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the review of the Scans tab (TASK-110, finding 5): every scan is recorded, unchanged ones included. At the default settings an automatic scan runs every 10 minutes: 144 rows a day, 20 per page, and the user pages through unchanged rows to find one change. The mockup folds consecutive unchanged rows inside the loaded page; the user asked on 2026-12-21 for a study of a filter instead. The paging is done by the server, so a filter needs a parameter of the API. It is a study: its result is a proposal and a follow-up task, not code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The study says what the API would need (parameter, counts of the pager) and what it costs in the history store
- [x] #2 The alternative without a change of the API (folding inside the loaded page) is compared, with its limits
- [x] #3 The user chose a form, and the choice is a Backlog task or a recorded refusal
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Result of the study (2026-12-23, read-only, nothing run):

| Point | Finding |
|---|---|
| What is known per entry | `ScanRecord.changed` is written in `history/scans.json` and served as `ScanRun.changed`: nothing to compute. It is `written + removed > 0`, so a scan can be unchanged and still have unreadable files |
| Store | one JSON file, read once at start-up and kept in memory (`JsonHistoryStore`, `Guarded`); a page never reads the disk (`ScanHistory::page`, `page_of`); the file is rewritten whole at each scan |
| Retention | the scans with a change are all kept; the unchanged ones only among the last 2000 numbers (`HISTORY`) |
| Measured on one real history file | 801 scans, 242 with a change, 559 without, 473 KB |
| API filter | an optional boolean on `GET /api/scans`, `total` filtered; a parameter structure of its own, since `Paging` is shared with the backups; no change of the file format |
| Folding inside the page (mockup) | small, no API change; but as many pages to turn, a pager that counts scans and not rows, groups cut at the page limit |
| Other forms | not recording unchanged scans contradicts EF-SCAN-08 and freezes the state block (`readLast`); a retention rule belongs to TASK-23 |
| Risks named | hiding errors if the filter follows `changed` alone; `readLast` must stay unfiltered; the box must stay visible on an empty filtered list |

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Form chosen: a filter done by the server (the user first proposed a filter in the front end, then chose the server once told that the route serves 100 scans a page at most) | user |
| 2026-12-23 | A scan without a change but with unreadable files stays visible | user |
| 2026-12-23 | The filter is off at the first opening, then remembered in the browser | user |
| 2026-12-23 | The pager counts the filtered scans only, no count of the hidden ones | user |

Follow-up task: TASK-165.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Study done: each recorded scan already says whether it changed something, so a filter costs little. The user chose a filter done by the server, which keeps the scans with unreadable files visible, is off at first and remembered. It is the Backlog task TASK-165. No code in this task.
<!-- SECTION:FINAL_SUMMARY:END -->
