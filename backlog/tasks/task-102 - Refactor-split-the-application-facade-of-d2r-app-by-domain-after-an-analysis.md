---
id: TASK-102
title: 'Refactor: split the application facade of d2r-app by domain, after an analysis'
status: To Do
assignee: []
created_date: '2026-12-21T07:23:09Z'
updated_date: '2026-12-21T14:02:54Z'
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
- [ ] #1 An analysis of the facade is written in the task and approved by the user before any code: methods per domain, shared state and guards, calls between domains, proposed files, split of the tests, order of the increments
- [ ] #2 The open questions of the description are answered by the user and recorded in the notes
- [ ] #3 Each domain has its facade methods in a file of its own, and facade.rs keeps only the assembly and what is shared
- [ ] #4 The tests of the facade are split the same way, none lost: the number of tests is the same before and after
- [ ] #5 No behaviour changes: the golden files and openapi.yaml are unchanged, and xtask compare finds no difference with the build before the split
- [ ] #6 architecture.md (tree, tables, diagrams) and the procedures of doc/procedures that name the facade describe the new files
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
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The goal is a code that is easy to maintain: modules with clear borders, a change that stays in its domain, files a person can read. Separate crates are not a goal in themselves | user |
<!-- SECTION:NOTES:END -->
