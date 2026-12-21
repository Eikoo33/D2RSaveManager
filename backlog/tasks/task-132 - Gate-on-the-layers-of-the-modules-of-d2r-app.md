---
id: TASK-132
title: Gate on the layers of the modules of d2r-app
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-21T17:57:59Z'
updated_date: '2026-12-21T18:22:31Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | xtask module layers: reads the layers file, finds the crate:: paths of a source text (test code left out), gives the links that do not go to a strictly lower layer | - | - | in progress |
| 1 | 2 | rust-developer | Gate wired into cargo xtask verify; backend/quality/app-layers.txt and app-layers-ledger.txt written from a new measure of d2r-app | - | - | to do |
| 1 | 3 | orchestrator | Starting lines of the ledger shown to the user (question dialog) | - | - | to do |
| 1 | 4 | docs | testing.md, development.md, CLAUDE.md; wording reviewed by doc-reviewer | - | - | to do |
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
<!-- SECTION:NOTES:END -->
