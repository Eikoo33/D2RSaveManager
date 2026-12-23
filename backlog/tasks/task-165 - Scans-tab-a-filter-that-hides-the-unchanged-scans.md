---
id: TASK-165
title: 'Scans tab: a filter that hides the unchanged scans'
status: Done
assignee: []
created_date: '2026-12-23T16:17:38Z'
updated_date: '2026-12-23T17:26:51Z'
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
- [x] #1 GET /api/scans takes an optional boolean parameter that hides the unchanged scans; without it the answer is the one of today; total counts the scans after the filter
- [x] #2 A scan without a change but with unreadable files stays visible while the filter is on
- [x] #3 The contract (the two openapi.yaml), api.md and the golden files hold the parameter; a wrong value is refused like the other booleans
- [x] #4 A box above the history of the Scans tab turns the filter on and off; it is off at the first opening and its state is kept in the browser, like the page size
- [x] #5 Turning the filter on or off goes back to the first page, and the pager counts the filtered scans only, without a count of the hidden ones
- [x] #6 With the filter on and no scan left, the box stays visible and a text of its own says that no scan with a change is recorded
- [x] #7 The state block of the tab still shows the real last scan while the filter is on
- [x] #8 functional-specification.md (Scans tab), frontend.md, ui-design.md and the README of the scans mockup describe the filter
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | `ScanFilter` and `ScanFilter::shows` in `scan/scan_history.rs`, page cut on the filtered list; parameter `hideUnchanged` of `GET /api/scans` (`ScansParams` of `d2r-http`); the two `openapi.yaml`; golden files `scans-hide-unchanged` and `error-scans-hide-unchanged-invalid` (en, fr), index 226; documents | eb9bbbdf, 71bbcb2d / merge of main a6d26fa6 | PASS on a6d26fa6: `GATES OK`, 3390 passed, 0 failed, 2 ignored, the two openapi.yaml identical, ledgers empty | Done |
| 2 | 2 | frontend-developer | `api.scans(page, size, hideUnchanged)`, state `hideUnchanged` of `scans.ts` kept in the browser (`d2r.scanHideUnchanged`), box, hint and empty text in `ScanHistory.vue`; documents | c470702d, 359d6bbb, d8d17662, 2825938d, b6b59a7f | PASS on b6b59a7f: 3945 tests in 161 files, 100% lines (4807) and branches (3682), ledger empty, build OK | Done |
| 3 | review | doc-reviewer (two) | Wording of api.md, data-model.md, storage.md, architecture.md, golden README, functional-specification.md, frontend.md, ui-design.md; four facts sent back to the developer | fdd2640d / merge ef79c2c0 | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Texts kept as proposed: box "Hide the unchanged scans" / « Masquer les scans inchangés », hint "A scan with unreadable files stays in the list." / « Un scan avec des fichiers illisibles reste dans la liste. », empty filtered list "No recorded scan has a change." / « Aucun scan enregistré ne contient de changement. »; the box is under the title of the history | user |
| 2026-12-23 | Name of the parameter: `hideUnchanged`; absent, empty or `false` gives the answer of before; a wrong value is refused with `BAD_REQUEST` like the other booleans | developer, shown to the user |
| 2026-12-23 | Order of the refusals: a wrongly typed `page` or `size` is named before a wrong `hideUnchanged`, a `page` or `size` out of its range after it | developer |
| 2026-12-23 | The box stays visible when no scan was ever recorded; with the filter on, the text of the filtered list shows then too | developer, shown to the user |
| 2026-12-23 | The style `.check` is copied in `ScanHistory.vue` as in `BackupSettings` and `SettingsDialog`; sharing it would be a refactor of its own | developer |

| Check | Result |
|---|---|
| Rust runner | PASS on a6d26fa6: `GATES OK`, 3390 passed, 2 ignored; `backend/` only gained the wording of `testdata/golden/README.md` afterwards |
| Front runner | PASS on b6b59a7f: 3945 tests in 161 files, 100% lines and branches, ledger empty, build OK; the commit after it holds documents only |
| State block | still read by `api.scans(0, 1)` without the filter; a test checks it at the opening and after 5 s |
| Facts found by the reviewers | four, all right and fixed: the empty text depends on the box only, what stays after a failed reading, the hint on the counts stays visible, the exact rule in architecture.md |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge, result in the report of the orchestrator |

Not proved: the filter against a real server; the golden file of the filter hides no scan because the replayed history holds one scan, which changed (the hiding is checked by the tests of `d2r-app` and of the router). Older defect left: `usePagedHistory` does not drop a late answer, so a periodic reading already sent at the click can show the old list until the next reading (5 s); the module is shared with the Backups tab.

Documents modified: api.md, openapi.yaml (two copies), data-model.md, storage.md, architecture.md, development.md, new-language.md, golden README, functional-specification.md (EF-SCAN-08, EF-SCAN-09), frontend.md, ui-design.md, testing.md, scans-tab-mockup/README.md. Definition of Done item 3: the user guide is updated by TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A box above the history of the Scans tab hides the unchanged scans. The server does the filtering (parameter hideUnchanged of GET /api/scans): a scan with unreadable files stays, and the pages count the filtered scans. The box is off at first and remembered in the browser. Merge commit ef79c2c0 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
