---
id: TASK-132
title: Gate on the layers of the modules of d2r-app
status: To Do
assignee: []
created_date: '2026-12-21T17:57:59Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies: []
type: refactor
ordinal: 140000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Study TASK-103: the twelve domain modules of d2r-app form one cycle (48 links). This gate is added first, so that each refactoring task removes its lines and the cycle cannot come back. A module of xtask reads the sources of d2r-app, finds the crate:: paths and fails when a top-level module cites a module of a higher layer. A file of backend/quality/ gives the layer of each top-level module (target layers: section 4 of the study, kept in the notes of TASK-103); an unknown module fails the gate. A ledger, read like the other ledgers (an unlisted exception fails, a stale line fails), lists the links that go upwards today, about twenty lines, each justified by the task that removes it. The reading is textual: a hand-written scanner, or the regex crate (already a dependency of d2r-app, licence allowed). Open points to ask at the start: the user approved the ledger as a whole on 2026-12-21, on the condition of seeing its starting lines: show them through the question dialog before the merge; scanner by hand or regex. Events to log: none (a gate prints its result).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 cargo xtask verify runs the gate and fails when a module of d2r-app cites a module of a higher layer that the ledger does not list
- [ ] #2 A top-level module of d2r-app missing from the layers file fails the gate
- [ ] #3 A ledger line whose link no longer exists fails the gate
- [ ] #4 The starting lines of the ledger were shown to the user and approved, each with the task that removes it
- [ ] #5 xtask keeps 100% coverage and its mutation gate with the new module
- [ ] #6 testing.md and development.md describe the gate, its two files and how a task removes its lines; CLAUDE.md lists the ledger with the others
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
