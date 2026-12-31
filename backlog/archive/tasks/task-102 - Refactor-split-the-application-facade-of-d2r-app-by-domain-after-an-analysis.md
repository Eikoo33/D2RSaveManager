---
id: TASK-102
title: 'Refactor: split the application facade of d2r-app by domain, after an analysis'
status: Done
assignee: []
created_date: '2026-12-21T07:23:09Z'
updated_date: '2026-12-21T16:06:00Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies: []
type: refactor
ordinal: 110000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: `backend/crates/d2r-app/src/facade.rs` is the single entry of every use case (1,076 lines on main on 2026-12-21, its tests `facade/tests.rs` 2,858 lines and `facade/tests/data_import.rs` 456). Every feature edits it, so two increments developed in parallel collide there (seen in TASK-86: increments 6b and 7 had to be ordered because both touch the facade, and `facade/tests/data_import.rs` conflicted at a merge). The facade is cited by no other module of the crate, so splitting it is low risk.

Request of the user (2026-12-21): split the facade by domain, with an analysis first.

Scope: the facade and its tests, inside the crate `d2r-app`. No behaviour change, no change of the API, no new crate. The cycle between the domain modules of `d2r-app` is another task (study, after this one).

The analysis comes first and is shown to the user before any code: what the facade holds (methods per domain, shared state, locks, guards such as `copies.unless_running`, what a method of one domain calls in another), the split proposed (files, what stays in `facade.rs`), how the inbound trait (`inbound`) and its fake follow, how the tests are split, and the order of the increments. TASK-47.8 created the facade: read its notes.

Open questions, to ask the user when the task is launched:

1. Which milestone (1.7 with TASK-86, or the next one)?
2. Start only after TASK-86 is merged into main (recommended: TASK-86 edits the facade in every increment)?
3. Is the inbound trait `inbound` split by domain too, or only the facade behind it?
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An analysis of the facade is written in the task and approved by the user before any code: methods per domain, shared state and guards, calls between domains, proposed files, split of the tests, order of the increments
- [x] #2 The open questions of the description are answered by the user and recorded in the notes
- [x] #3 Each domain has its facade methods in a file of its own, and facade.rs keeps only the assembly and what is shared
- [x] #4 The tests of the facade are split the same way, none lost: the number of tests is the same before and after
- [x] #5 No behaviour changes: the golden files and openapi.yaml are unchanged, and xtask compare finds no difference with the build before the split
- [x] #6 architecture.md (tree, tables, diagrams) and the procedures of doc/procedures that name the facade describe the new files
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
| 1 | 0 | rust-developer | Baseline: sorted list of the test names of d2r-app |  |  | to do |
| 1 | 1 | rust-developer | Tests: fixtures and shared helpers kept in tests.rs, tests moved to tests/<domain>.rs, data_import.rs renamed data_commands.rs |  |  | to do |
| 1 | 2 | rust-developer | Code: log, archive, backup, settings commands, jobs, tray, application |  |  | to do |
| 2 | 3 | rust-developer | Code: move, buffer, favourites commands |  |  | to do |
| 2 | 4 | rust-developer | Code: restore, collection commands, dated collections |  |  | to do |
| 2 | 5 | rust-developer | Code: data commands, moved whole |  |  | to do |
| 3 | 6 | rust-developer, runners | Documents, groma line, final proof: test names, golden files, xtask compare with the build before the split |  |  | to do |

Result of the increments:

| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0-1 | rust-developer | 109 tests of the facade split into facade/tests/<trait>.rs, data_import.rs renamed data_commands.rs | d1fc1ea5, d62e049e / e9d38eae | GATES OK, 3289 passed, 0 failed, 2 ignored; 1451 leaf names of d2r-app identical, 109 under facade | Done |
| 1 | 2-5 | rust-developer | each impl of an inbound trait moved to facade/<trait>.rs, facade.rs 1,210 to 441 lines | 00bf9f9c, 3a208899, 5059331a, 78bec3a2 / e9d38eae | same run | Done |
| 2 | 6 | general-purpose, doc-reviewer x2 | architecture.md, rules-implementation.md, api.md | 4b2dd880, 01dc327a / d767d709 | doc_links 0 problems | Done |
| 3 | final | rust-test-runner | merged result with main (2496dacf) | merge into main 46361d50 | GATES OK, 3289 / 0 / 2, golden files and openapi.yaml unchanged | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The goal is a code that is easy to maintain: modules with clear borders, a change that stays in its domain, files a person can read. Separate crates are not a goal in themselves | user |

Analysis of the facade (read-only agent, on main at 515493c4), approved by the user on 2026-12-21:

| Topic | Finding |
| --- | --- |
| Sizes | facade.rs 1,210 lines; facade/tests.rs 3,070; facade/tests/data_import.rs 464; facade/tests/dated_collections.rs 526; 109 tests |
| Inbound traits | already split by domain since TASK-47.8: Application is a super-trait over 10 command traits (inbound/*.rs), plus Jobs and TrayFacade; the fake of the inbound port is FakeApp of d2r-http, not in d2r-app |
| Shape of the facade | one impl block per trait already; 70 trait methods, 8 public and 10 private inherent methods, 4 free functions; the split is a move of blocks into files |
| Shared state | settings, scans, copies (guards unless_running and idle), clock, saves, collections (KnownCollections), favourites lock; the other fields serve one domain each |
| Calls between domains | favourites into the buffer; collection restore uses the backup folders and the backup guard; the tray calls three command traits; the closure after each scan refreshes the favourites then records the collection; import_data is the one use case that crosses every domain, and its lock order is the behaviour |
| Mechanism | several impl blocks in child modules of facade: a child sees the private items of its parent, so the fields need no visibility change; sub-structs per domain rejected (70 forwarding methods, overlaps TASK-103) |
| Files | facade.rs keeps the struct, the assembly and the shared helpers (about 430 lines); 14 files facade/<trait>.rs of 20 to 150 lines, named as inbound/ and the fakes of d2r-http; dated_collections.rs apart |
| Tests | tests.rs keeps the fixtures and shared helpers; one test file per code file; data_import.rs renamed data_commands.rs; proof: the sorted leaf names of cargo test --list, identical before and after |
| Risks | coverage is per file with the FakePorts instantiation; a clean-up in the same commit could change the order of locks or reads; groma-accepted line of next_at / run_if_due goes stale when Jobs moves |
| Documents | architecture.md, rules-implementation.md, api.md, groma line; no procedure names the facade |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Milestone 1.8; started after TASK-86 was merged and 1.7 released | user |
| 2026-12-21 | The inbound traits stay as they are; only the facade behind them is split | user |
| 2026-12-21 | One file per inbound trait, 14 files, the dated collections in their own file | user |
| 2026-12-21 | AppFacade::new stays whole in this task; cutting it is a new task | user |
| 2026-12-21 | Six increments on one branch feature/split-facade, test files named as the code files | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | collection_service becomes pub(super): dated_collections.rs, a sibling module, calls it. Only visibility change | developer, accepted by the orchestrator |
| 2026-12-21 | Accepted groma line of next_at / run_if_due: path changed to facade/jobs.rs, same reason (7baf37f5) | user |
| 2026-12-21 | groma: the 14 new components stay separate, in one group Application facade (d081b5e8); a merge into the component application-facade was done then cancelled | user |

| Check | Result |
| --- | --- |
| xtask compare --exhaustive, build before the split against build after, on copies of the reference saves (ports 18321 / 18322) | 2,236 requests of the walk identical. The tool ended with gaps, never SAME RESPONSES: 2 gaps in the read run, 23 with --writes. Every gap is a time (log lines, lastModified 3 ms apart, startedAt) or the backup folder path of each server; the bodies were diffed by hand and differ only there |
| Front end | not rerun: frontend/ identical to main, last green on 05acc846 (1953 tests) |
| groma lint after the merge | 31 findings, 31 accepted, 0 new |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The facade of d2r-app is split into one file per inbound trait: facade.rs (441 lines) keeps the assembly and the shared helpers, facade/<trait>.rs hold the 14 groups of methods, and the 109 tests follow the same files. Pure moves: test names, golden files and openapi.yaml unchanged; GATES OK with 3289 tests on the merged result. Merge commit 46361d50 on main, pushed; ships in release 1.8. Follow-ups: TASK-116 (AppFacade::new cut into private functions), TASK-103 (study of the dependency cycle).
<!-- SECTION:FINAL_SUMMARY:END -->
