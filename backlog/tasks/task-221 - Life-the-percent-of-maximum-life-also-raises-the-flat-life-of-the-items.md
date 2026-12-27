---
id: TASK-221
title: 'Life: the percent of maximum life also raises the flat life of the items'
status: Done
assignee: []
created_date: '2026-12-27T20:02:05Z'
updated_date: '2026-12-27T20:35:02Z'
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
- [x] #1 Eikrud shows a life of 2188 with weapon set I and 2110 with weapon set II, as in the game
- [x] #2 The percent of maximum life is counted on the base life plus the flat life of the items, rounded down once; the life from vitality and the life per level are not raised
- [x] #3 business-rules.md gives the rule with its check in the game, and rules-implementation.md the code
- [x] #4 The golden files that change are reviewed: only life values of characters with such a percent
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | Percent of the life on the base life plus the flat life of the items; variant `MaximumPercent::Base` removed; rules checked in the game written in the documents | 0dd0bd32, b9ca8434 / fa223874 | Rust GATES OK, 3676 tests, 2 ignored | Done |
| 1 | 2 | doc-reviewer, orchestrator | Wording of business-rules.md, functional-specification.md, rules-implementation.md | b954bf7f / fa223874 | - | Done |
| 1 | 3 | rust-developer | Facts of the reviewers, auras of Clood, one damage line per mouse-button skill (documents only) | 4333060c / fa223874 | - | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | The life follows the rule of the mana: the percent counts the base and the flat points of the items, the percents are summed and floored once | user's captures of Eikrud (2188 / 2110) |
| 2026-12-27 | The removal of the variant `MaximumPercent::Base`, unused after the fix, is kept | user |
| 2026-12-27 | The mercenary goes through the same code; its rule stays "deduced from the game, to check" | developer |
| 2026-12-27 | The game shows one damage line per skill of the two mouse buttons: written as observed on Clood, to check with two weapons | orchestrator |

| Check | Result |
|---|---|
| Rust runner on b9ca8434 | GATES OK, 3676 passed, 2 ignored, openapi copies identical, no golden file changed |
| Golden files | none changes: the only character with a life percent has no flat life |
| Test server of main after the merge | Eikrud: life 2188 / 2110, mana 524 / 653, as in the game |
| groma scan and lint after the merge | 30 findings, 30 accepted, 0 new, 0 stale |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by fa223874. Ships in release 1.9. The percent of the maximum life now counts the base life and the flat life of the items, as the mana does. Eikrud shows 2188 and 2110, as in the game. No golden file changed. No change visible in the user guide. Documents: business-rules.md, functional-specification.md, rules-implementation.md, architecture.md, testing.md.
<!-- SECTION:FINAL_SUMMARY:END -->
