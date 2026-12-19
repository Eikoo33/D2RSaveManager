---
id: TASK-89
title: 'Copies boxes: one loading shared by the boxes of a unique and of a runeword'
status: In Progress
assignee: []
created_date: '2026-12-19T20:39:18Z'
labels:
  - frontend
  - docs
milestone: m-10
dependencies: []
type: refactor
ordinal: 97000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
groma lint reports the functions load of RunewordPanel.vue and UniquePanel.vue as alike (TASK-87): same sequence, an API call, an answer ignored when the item changed meanwhile, a toast on failure, a loading flag. The user chose to factor them (2026-12-19): one loading shared by the two boxes, without any change of what the user sees.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 RunewordPanel and UniquePanel load their copies through one shared piece of code; each keeps only its own API call and its own reload key
- [ ] #2 The behaviour of the two boxes is unchanged: their existing tests pass without change of their assertions
- [ ] #3 groma lint no longer reports the two load functions as alike
- [ ] #4 frontend.md and architecture.md describe the shared loading
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
