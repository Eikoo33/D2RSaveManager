---
id: TASK-46
title: >-
  Refactor: unsigned page and size of the paginated routes, out-of-range values
  refused
status: Done
assignee: []
created_date: '2026-12-16T19:02:33Z'
updated_date: '2026-12-18T10:30:29Z'
labels:
  - backend
  - frontend
milestone: m-9
dependencies: []
references:
  - backend/crates/d2r-app/src/history.rs
type: refactor
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The page and size of the paginated routes (GET /api/scans, /api/backup/runs, /api/items) are signed integers bounded silently: a negative page counts as 0, a size out of its range is brought back into it (history_store::page_of, the item search). Goal: unsigned types from the route to the domain, and an API that refuses an out-of-range value with 400 BAD_REQUEST instead of bounding it. This changes the API contract (user decision, 2026-12-18). The front end never sends such a value, except a history page size kept in the browser storage that it does not check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 GET /api/scans and /api/backup/runs answer 400 BAD_REQUEST, naming the parameter and the expected range, for a negative page and for a size outside 1 to 100; valid values answer as before
- [x] #2 GET /api/items answers 400 BAD_REQUEST the same way for a negative page and for a size outside 1 to 1000; valid values and the defaults (page 0, size 100; histories: page 0, size 20) are unchanged
- [x] #3 Page and size are unsigned types from the route to the domain; no silent bounding nor dead branch is left in page_of or in the search
- [x] #4 The refusal message exists in English and in French (translations en.json and fr.json)
- [x] #5 The front end only sends a history page size it offers: a stored size that is not one of the offered sizes falls back to 20
- [x] #6 api.md, openapi.yaml (both copies identical) and the golden files describe the new behaviour; the golden diff is reviewed line by line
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
| 1 | 1 | rust-developer | Histories: page u32 and PageSize (1 to 100) from the route to page_of, no silent bounding left; 400 BAD_REQUEST out of range through params IntegerRange / in_range; two en / fr texts; golden files (2 replaced, 3 errors added, 175 exchanges per language); openapi.yaml minimum / maximum | 52e03df2 / not merged | rust-test-runner on bd09d4c1: GATES OK, 2456 passed, 0 failed, 1 ignored, openapi copies identical | done |
| 1 | 2 | frontend-developer (own worktree) | usePagedHistory: PAGE_SIZES (20, 50, 100) in one place, shared with HistoryPager; a stored size that is not offered falls back to 20 | dc7e0897, merged bd09d4c1 / not merged | frontend-test-runner: 82 files, 1458 tests, coverage gate without gap, build without error | done |
| 2 | 3 | rust-developer | Item search: page u32 and ItemPageSize (1 to 1000) from the route to the domain; PageSize generalised in the new module page_size (HistoryPageSize, ItemPageSize), one page_and_size in the router; golden files (1 replaced, 3 errors added, 178 exchanges per language, 97 GET); openapi.yaml | fd9a3f41 / not merged | rust-test-runner on fd9a3f41: GATES OK, 2460 passed, 0 failed, 1 ignored, openapi copies identical | done |
| 3 | 4 | orchestrator | Documents: api.md (ranges, section Page and size out of range), architecture.md, frontend.md, development.md and new-language.md (178 golden requests), testing.md | ab2aef11 / not merged | links: 30 files, 0 broken | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The task is done by changing the API: an out-of-range value is refused instead of bounded | user |
| 2026-12-18 | Scope: the histories and the item search follow the same rule | user |
| 2026-12-18 | A size out of its range is refused in 400 too (0, or above the maximum), not only a negative one | user |
| 2026-12-18 | Release 1.6 | user |
| 2026-12-18 | The refusal keeps the code BAD_REQUEST and the message pattern of a wrongly typed parameter, with the expected range | orchestrator |
| 2026-12-18 | The front end checks the history page size read from the browser storage, which the backend no longer bounds | orchestrator |

| 2026-12-18 | The refusal message quotes the number read, not the raw text (size=0500 is quoted 500); a page above i32::MAX is still refused as not an integer | developer, to confirm by the user |

| 2026-12-18 | PageSize is one generic type (module page_size) with two uses, instead of one type per route | developer |
| 2026-12-18 | A first commit of increment 3 (e0873324) carried a wrong message and one file only; it was amended locally into fd9a3f41 before any push | developer |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The paginated routes no longer bound a page or a size silently: an out-of-range value is refused (API contract changed, user decision).

- GET /api/scans and /api/backup/runs: page from 0, size from 1 to 100; GET /api/items: page from 0, size from 1 to 1000. Outside: 400 BAD_REQUEST naming the parameter, the number received and the range, in English and French.
- Types: page u32 and PageSize (new module d2r-app page_size, HistoryPageSize and ItemPageSize) from the route to the domain; params in_range / IntegerRange in d2r-http.
- Front end: a history page size kept in the browser is used only if it is one of the offered sizes (20, 50, 100), otherwise 20.
- Golden files: 178 exchanges per language (97 GET), 3 requests replaced by valid ones, 6 error cases added; openapi.yaml with minimum / maximum.
- Documents: api.md (section Page and size out of range), architecture.md, frontend.md, development.md, new-language.md, testing.md.

Merge commit: cb2c3859 on main. Ships in release 1.6. User guide not concerned.

Checks on the merged result (main b5f2a26f): cargo xtask verify --without-mutants GATES OK (2460 passed, 0 failed, 1 ignored); npm run test:coverage (82 files, 1458 tests, no gap) and npm run build green; groma scan (1 component created, page-size, for the new module of TASK-46) and lint (0 new finding).

Known limits: the message quotes the number read, not the raw text; a page above i32::MAX is refused as not an integer.
<!-- SECTION:FINAL_SUMMARY:END -->
