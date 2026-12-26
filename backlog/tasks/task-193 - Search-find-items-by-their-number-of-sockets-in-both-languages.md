---
id: TASK-193
title: 'Search: find items by their number of sockets, in both languages'
status: To Do
assignee: []
created_date: '2026-12-26T12:31:48Z'
labels:
  - backend
  - game-data
dependencies: []
priority: low
type: enhancement
ordinal: 201000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The text indexed for the search holds the number of sockets of an item in English only. Since the correction of "1 socket" (TASK-180, increment 11), the word `sockets` no longer finds the items with one socket. In French, the number of sockets is not indexed at all, so it cannot be searched.

Goal: the user finds the items by their number of sockets, in English and in French, with the singular and the plural.

Open points, to ask the user when the task starts:
- which words must find the items (`socket`, `sockets`, « emplacement », « châsse », the text the game shows);
- whether a number alone with the word finds the exact count only (`2 sockets`);
- whether an item with filled sockets counts like one with empty sockets.

Found during TASK-180 (search index of d2r-app, indexed text of the sockets).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A search for the word of the sockets finds the items with one socket and the items with several, in English
- [ ] #2 The same search works in French, with the words decided at the start of the task
- [ ] #3 A search for a count and the word finds the items with that number of sockets
- [ ] #4 business-rules.md and rules-implementation.md describe the indexed text of the sockets
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
