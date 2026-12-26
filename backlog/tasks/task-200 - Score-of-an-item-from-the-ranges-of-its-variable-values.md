---
id: TASK-200
title: Score of an item from the ranges of its variable values
status: To Do
assignee: []
created_date: '2026-12-26T17:13:45Z'
labels:
  - backend
  - frontend
  - game-data
dependencies: []
type: spike
ordinal: 208000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-26, questions of TASK-181): a task for the future, to see how to give an item a score from the place of each variable value in its range. TASK-181 shows the rolls line by line, without a global score. To study first: how to do it best (plain mean, weights per statistic, the sockets and the values the game does not write left out or not, items made with older ranges), then propose it to the user before any code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A study compares the ways to score an item and shows examples on the reference saves
- [ ] #2 The user chooses the rule, and the feature task is created from it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
