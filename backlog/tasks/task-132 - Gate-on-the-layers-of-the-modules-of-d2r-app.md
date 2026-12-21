---
id: TASK-132
title: Gate on the layers of the modules of d2r-app
status: Done
assignee:
  - '@claude'
created_date: '2026-12-21T17:57:59Z'
updated_date: '2026-12-21T22:01:46Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies: []
modified_files:
  - .claude/agents/rust-test-runner.md
  - CLAUDE.md
  - backend/quality/app-layers-ledger.txt
  - backend/quality/app-layers.txt
  - backend/xtask/src/fakes.rs
  - backend/xtask/src/layers.rs
  - backend/xtask/src/lib.rs
  - backend/xtask/src/verify.rs
  - doc/development/development.md
  - doc/development/testing.md
  - doc/index.md
  - doc/procedures/game-data-update.md
  - doc/procedures/new-item-location.md
  - doc/procedures/new-language.md
  - doc/technical/architecture.md
  - llm.md
type: refactor
ordinal: 140000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Study TASK-103: the twelve domain modules of d2r-app form one cycle (48 links). This gate is added first, so that each refactoring task removes its lines and the cycle cannot come back. A module of xtask reads the sources of d2r-app, finds the crate:: paths and fails when a top-level module cites a module of a higher layer. A file of backend/quality/ gives the layer of each top-level module (target layers: section 4 of the study, kept in the notes of TASK-103); an unknown module fails the gate. A ledger, read like the other ledgers (an unlisted exception fails, a stale line fails), lists the links that go upwards today, about twenty lines, each justified by the task that removes it. The reading is textual: a hand-written scanner, or the regex crate (already a dependency of d2r-app, licence allowed). Open points to ask at the start: the user approved the ledger as a whole on 2026-12-21, on the condition of seeing its starting lines: show them through the question dialog before the merge; scanner by hand or regex. Events to log: none (a gate prints its result).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 cargo xtask verify runs the gate and fails when a module of d2r-app cites a module of a higher layer that the ledger does not list
- [x] #2 A top-level module of d2r-app missing from the layers file fails the gate
- [x] #3 A ledger line whose link no longer exists fails the gate
- [x] #4 The starting lines of the ledger were shown to the user and approved, each with the task that removes it
- [x] #5 xtask keeps 100% coverage and its mutation gate with the new module
- [x] #6 testing.md and development.md describe the gate, its two files and how a task removes its lines; CLAUDE.md lists the ledger with the others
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
| 1 | 1 | rust-developer | xtask module layers: layers file, hand-written scanner of the crate:: paths (comments, strings and test code left out), judgement of the links | 36d6b54d | GATES OK; mutants of layers.rs: 113 caught, 2 unviable, 0 missed | done |
| 1 | 2 | rust-developer | Gate wired first into cargo xtask verify, in both scopes; backend/quality/app-layers.txt and app-layers-ledger.txt | 2466e64f | GATES OK on the branch with ten moves merged, 3336 tests, no layers message; mutants of layers.rs and verify.rs: 135 caught, 4 unviable, 0 missed | done |
| 1 | 3 | orchestrator | The 24 starting lines of the ledger shown to the user through the question dialog | - | approved | done |
| 1 | 4 | docs agent | testing.md, development.md, architecture.md, llm.md, doc/index.md, CLAUDE.md, definition of the rust-test-runner agent | 2466e64f | doc_links: 0 problems | wording review in progress |
| 4 | 5 | orchestrator | models removed from the layers file and from the table of architecture.md after TASK-143 | 26c35c57 | final run in progress | in progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The series TASK-132 to TASK-143 is developed on one branch, feature/app-module-layers, merged into main once at the end | user |
| 2026-12-21 | The scanner of the gate is written by hand, without the regex crate | user |
| 2026-12-21 | A module may only cite strictly lower layers: a link inside one layer fails the gate | user |
| 2026-12-21 | The layers file is an exact set: a module of d2r-app missing from it fails, and so does a listed module that does not exist. Each task that adds or removes a root module updates it | orchestrator |
| 2026-12-21 | One ledger line per link between two top-level modules (citing -> cited). A line is removed by the task that removes the last citation of the link | orchestrator |
| 2026-12-21 | Test code is left out of the reading, as in the study; the module testing gets the highest layer | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The 24 starting lines of the ledger, measured on the tree before the moves, are approved: archive -> backup (134); collection -> backup, data -> backup (137); error_messages -> archive, backup, collection, data, export, favourites, item_move, models, scan, settings (140, with 133, 135 and 137 for parts); history -> backup, save_store, scan (139, 135); item_move -> backup, scan -> backup (134); models -> favourites, item_move (141); models -> scan (135); scan -> collection (136); scan -> item_move (138); settings -> scan (133). No line without a task | user |
| 2026-12-21 | String literals are not read by the gate: a path in an attribute string such as serde(with) is not a link. The two cases of today also cite time by a use | orchestrator |
| 2026-12-21 | A super:: path that reaches the crate root is refused by the gate with an error (none exists outside test code) | developer, accepted by the orchestrator |

| Check | Result |
| --- | --- |
| Final run on feature/app-module-layers (26c35c57) | cargo xtask verify --without-mutants: GATES OK, 3336 passed, 2 ignored, no layers message, ledger empty; d2r-app: 1457 tests, the 1454 baseline names plus the three tests of TASK-139; golden files and openapi.yaml unchanged; npm run test:coverage: 2006 tests, no gap; npm run build: ok; doc_links: 0 problems; groma_lint.py: 31 findings, 31 accepted, 0 new, 0 stale |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Layers gate of cargo xtask verify: a top-level module of d2r-app only cites modules of a strictly lower layer (backend/xtask/src/layers.rs, quality/app-layers.txt, empty ledger app-layers-ledger.txt). Mutants of layers.rs and verify.rs: 135 caught, 0 missed. Checked on the merged result: cargo xtask verify --without-mutants GATES OK (3338 tests passed, 0 failed, 2 ignored), golden files and openapi.yaml unchanged, npm run test:coverage (2006 tests) and npm run build green; no change visible to the user, so the user guide is unchanged. groma scan after the merge: created 0, refreshed 122; lint: 31 findings, all accepted, 0 new. Merged into main by commit 807d11b8 (feature/app-module-layers); ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
