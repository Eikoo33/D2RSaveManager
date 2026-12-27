---
id: TASK-223
title: >-
  Poison of an item with two poison sources in its sockets: the lengths are
  summed instead of averaged
status: To Do
assignee: []
created_date: '2026-12-27T20:53:50Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 231000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the game check of TASK-31 (2026-12-27, Urdyl). A Trident with 2 sockets holds a Tal rune and a Perfect Emerald. The game shows on its card '+176 poison damage over 6 seconds'. The application shows '+353 poison damage over 12 seconds'. The mercenary Durga (level 90, act 2) deals 191-215 without weapon and 391-430 with this Trident in the game. The application gives physical 215-254, which is right (391 - 176 and 430 - 176), and poison 352 over 12 seconds, which is wrong. The rule already written for several items holds inside one item too: the damages per frame add up and the length is the mean of the lengths.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card of the Trident socketed with Tal and a Perfect Emerald shows +176 poison damage over 6 seconds
- [ ] #2 The mercenary's damage with this Trident counts a poison of 176, total 391-430 as in the game
- [ ] #3 business-rules.md and rules-implementation.md give the rule for the sockets of one item, with this check in the game
- [ ] #4 The golden files that change are reviewed: only poison lines of items with several poison sources
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
