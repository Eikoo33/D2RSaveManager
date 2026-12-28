---
id: TASK-229
title: 'Tests of feature/overlay: a type tag on every test'
status: In Progress
assignee: []
created_date: '2026-12-28T10:17:40Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-13
dependencies:
  - TASK-228
type: chore
ordinal: 237000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-228 gave every test of main one type tag, and the checks refuse a test without a tag. The tests that exist only on feature/overlay have none, so the branch would fail its checks as soon as it takes main in. User request of 2026-12-28.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 feature/overlay contains main and its checks of the tags
- [ ] #2 Every test of feature/overlay carries exactly one type tag, on each side
- [ ] #3 The checks of the two sides are green on the merged result
- [ ] #4 The figures by type of doc/development/testing.md are those of feature/overlay on that branch
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
