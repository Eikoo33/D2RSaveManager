---
id: TASK-266
title: 'Libraries: the fixes published since the last update, front end and Rust'
status: In Progress
assignee: []
created_date: '2026-12-30T12:52:15Z'
updated_date: '2026-12-30T13:09:59Z'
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
- [ ] #1 The front end uses the versions of the table, and package.json and package-lock.json agree
- [ ] #2 Cargo.lock holds the fixes inside the current ranges; flate2 stays at 1.1.11, and neither sirocco nor adler32furious enters it
- [ ] #3 No library of the second table changes, and no licence is added to deny.toml
- [ ] #4 The start-up, a scan, an Excel export and an export of the data work on a copy of the reference saves
- [ ] #5 The browser still reads the interface again after an update: the answers of the static files keep their cache rule, 304 included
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Fixes of the front-end libraries, vue-tsc 3.4.4 | 513cfbb06, 196514fc1 | | done, runner to come |
| 1 | 2 | frontend-developer | TypeScript 6.0.3 | f98045e41 | | done, runner to come |
| 1 | 3 | rust-developer | Cargo.lock, check on a copy of the saves | 7f1c67179 | | done, runner to come |
| 1 | 4 | rust-developer | Rust 1.101.0 | | | in progress |
| 1 | 5 | rust-developer | tower-http, tray-icon, rust_xlsxwriter | | | to do |
| 2 | 6 | orchestrator | Both runners on the merged branch, merge into main, Groma | | | to do |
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
<!-- SECTION:NOTES:END -->
