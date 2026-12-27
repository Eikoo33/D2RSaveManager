---
id: TASK-221
title: 'Life: the percent of maximum life also raises the flat life of the items'
status: To Do
assignee: []
created_date: '2026-12-27T20:02:05Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 229000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Checked in the game on 2026-12-27 (test B): Eikrud, Warlock level 96, wears Enigma (Increase Maximum Life 5%). The game shows a life of 2188 with weapon set I and 2110 with weapon set II. The application shows 2186 and 2108. The percent is counted on the base life alone (5 % of 1649 = 82). The game counts it on the base life plus the flat life of the items (Wraith Whorl +5, Grand Charm of Vita +42): 5 % of 1696 = 84. The life that comes from the vitality of the items and the life per level are not raised. Same rule as the mana (TASK-215), whose values on Eikrud agree with the game (524 and 653). User decision for the mana on 2026-12-27: bug of 1.9, fixed at once; the life follows the same rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Eikrud shows a life of 2188 with weapon set I and 2110 with weapon set II, as in the game
- [ ] #2 The percent of maximum life is counted on the base life plus the flat life of the items, rounded down once; the life from vitality and the life per level are not raised
- [ ] #3 business-rules.md gives the rule with its check in the game, and rules-implementation.md the code
- [ ] #4 The golden files that change are reviewed: only life values of characters with such a percent
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
