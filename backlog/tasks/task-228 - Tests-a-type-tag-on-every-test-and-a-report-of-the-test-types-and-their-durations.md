---
id: TASK-228
title: >-
  Tests: a type tag on every test, and a report of the test types and their
  durations
status: In Progress
assignee: []
created_date: '2026-12-28T08:48:00Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-15
dependencies: []
type: chore
ordinal: 236000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user wants to know which types of tests the project runs, and how long each type takes. Nothing in a test says its type today: it is only deduced from its folder and from the table 'Test levels' of doc/development/testing.md. User request of 2026-12-28. The list of types and the form of the tag on the Rust side (cargo test has no native tag) are asked to the user before development.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A report gives, for the front end and the backend, each type of test with its number of tests and its duration
- [ ] #2 Every test of the front end carries the tag of its type
- [ ] #3 Every test of the backend carries the tag of its type
- [ ] #4 The tests of one type can be run alone, on each side
- [ ] #5 A check fails when a test carries no tag or an unknown tag, on each side
- [ ] #6 doc/development/testing.md lists the types, their meaning and the command that runs each one
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
