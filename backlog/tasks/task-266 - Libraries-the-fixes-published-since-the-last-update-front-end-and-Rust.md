---
id: TASK-266
title: 'Libraries: the fixes published since the last update, front end and Rust'
status: Done
assignee: []
created_date: '2026-12-30T12:52:15Z'
updated_date: '2026-12-30T13:37:47Z'
labels:
  - frontend
  - backend
milestone: m-15
dependencies: []
priority: medium
type: chore
ordinal: 274000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user asked on 2026-12-30 whether the libraries of the project had new versions. They do, mostly fixes. The user wants the fixes in 1.10.

| Side | Updated |
|---|---|
| Front end | vue 3.5.48, vite 8.4.6, @vitejs/plugin-vue 6.1.2, vue-tsc 3.4.4, marked 18.4.5, typescript 6.0.3 |
| Rust | what `cargo update` gives inside the ranges of the `Cargo.toml` files (tokio, zip, tracing, thiserror, hyper-util…), except flate2 |
| Rust compiler | 1.101.0 instead of 1.100.1 |
| Rust, larger versions | tower-http 0.7.1 (was 0.6.11), tray-icon 0.29.0 (was 0.28.0), rust_xlsxwriter 0.107.0 (was 0.105.0) |

Left out, for a later task:

| Library | Now | Published | Why it waits |
|---|---|---|---|
| flate2 | 1.1.11 | 1.2.0 | it brings two libraries that are ten weeks old, sirocco and adler32furious; sirocco 0.4.3 was three days old |
| typescript | 6.0 | 7.1 | the tools of Vue do not support it yet: a task of its own |
| vue-tsc | 3.4.4 | 3.4.5 | it needs an alpha version of Volar (2.5.0-alpha.3) |

`npm audit` reports 5 moderate alerts, all through @vue/test-utils. This library only runs the tests: nothing of it is in the application delivered. `cargo deny` reports no alert.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The front end uses the versions of the table, and package.json and package-lock.json agree
- [x] #2 Cargo.lock holds the fixes inside the current ranges; flate2 stays at 1.1.11, and neither sirocco nor adler32furious enters it
- [x] #3 No library of the second table changes, and no licence is added to deny.toml
- [x] #4 The start-up, a scan, an Excel export and an export of the data work on a copy of the reference saves
- [x] #5 The browser still reads the interface again after an update: the answers of the static files keep their cache rule, 304 included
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
| 1 | 1 | frontend-developer | Fixes of the front-end libraries, vue-tsc 3.4.4 | 513cfbb06, 196514fc1 / 284978d66 | front green | done |
| 1 | 2 | frontend-developer | TypeScript 6.0.3 | f98045e41 / 284978d66 | front green | done |
| 1 | 3 | rust-developer | Cargo.lock, check on a copy of the saves | 7f1c67179 | Rust green | done |
| 1 | 4 | rust-developer | Rust 1.101.0 | 2a0dc4789 | Rust green | done |
| 1 | 5 | rust-developer | tower-http, tray-icon, rust_xlsxwriter | 9e9657b8d | Rust green | done |
| 2 | 6 | orchestrator | Both runners on the merged branch, merge into main, Groma | 8a290448a, 90bc5cd9f, fec564f2e / fc7e44e50 | front 4833 tests (675 unit, 3011 component, 1147 integration), 100 % of lines and branches, build OK, on fec564f2e; Rust 4151 passed, 2 ignored (3302 unit, 796 integration, 53 golden), GATES OK without the mutations, on 8a290448a (same backend) | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The fixes only, in release 1.10 | user |
| 2026-12-30 | flate2 stays at 1.1.11 for 1.10, because of the two young libraries it brings | orchestrator, told to the user |

| 2026-12-30 | vue-tsc 3.4.4, pinned without `^`: 3.4.5 needs an alpha version of Volar. The pin is lifted by hand when a later version uses a stable one | orchestrator, told to the user |

| 2026-12-30 | TypeScript 6.0.3 joins the task, after a trial without any error. TypeScript 7 gets a task of its own, without a version | user |
| 2026-12-30 | Rust 1.101.0 joins the task | user |

| 2026-12-30 | tower-http 0.7, tray-icon 0.29 and rust_xlsxwriter 0.107 join the task. A trial in a copy built without any change of code, and 367 tests passed | user |

| 2026-12-30 | The merge is agreed, once the Rust runner is green | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The libraries have their latest fixes, with TypeScript 6.0.3, Rust 1.101.0, tower-http 0.7.1, tray-icon 0.29.0 and rust_xlsxwriter 0.107.0. flate2 stays at 1.1.11 and vue-tsc at 3.4.4, for the reasons given in the description. No licence was added.

With tower-http 0.7 the static files carry an `ETag`. After a new build, the browser gets the new page even when its file has an older date.

Checks on the merged result, the same tree as `main` at fc7e44e50: front 4833 tests (675 unit, 3011 component, 1147 integration), 100 % of lines and branches, build OK, on fec564f2e; Rust 4151 passed, 2 ignored (3302 unit, 796 integration, 53 golden), GATES OK without the mutations, on 8a290448a (same backend). Groma scan and lint: 0 new finding.

Not tried by hand: the opening of an exported file in Excel (its content is the same as before, dates aside), and the menu of the notification icon. `npm audit` still reports 5 moderate alerts, only in the tools of the tests.

Merged by fc7e44e50. Ships in release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
