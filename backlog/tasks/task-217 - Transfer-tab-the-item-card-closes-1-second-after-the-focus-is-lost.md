---
id: TASK-217
title: 'Transfer tab: the item card closes 1 second after the focus is lost'
status: To Do
assignee: []
created_date: '2026-12-27T19:05:16Z'
labels:
  - frontend
milestone: m-12
dependencies: []
type: enhancement
ordinal: 225000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-27): the card of an item of the Transfer tab stays 2 seconds after the item or the card itself loses the focus (TASK-207). The delay becomes 1 second.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card closes 1 second after the item or its card loses the focus
- [ ] #2 The documents and the user guide that give the delay say 1 second
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
