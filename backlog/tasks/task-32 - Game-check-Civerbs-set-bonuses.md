---
id: TASK-32
title: 'Game check: Civerb''s set bonuses'
status: Done
assignee: []
created_date: '2026-12-16T19:01:57Z'
updated_date: '2026-12-27T21:23:19Z'
labels:
  - game-data
milestone: m-12
dependencies: []
type: game-check
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Only if the set is owned. Hypothesis: Civerb's Ward unlocks its first bonus with Civerb's Icon, then its second with Civerb's Cudgel.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The bonuses the game shows with one, then two other pieces are compared with the application
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Worn by Urdyl (druid, level 90, strength 170) | In the game | Bonus of the tables | Result |
|---|---|---|---|
| nothing | 2-5, attack rating 250, defense 14 | - | reference |
| Civerb's Cudgel alone | 21-348, attack rating 325 | maximum damage per level of the Cudgel, row without add func | always given: an ordinary property |
| Cudgel and Icon | fire +25 %, cold +25 %, defense unchanged | set with 2 pieces: fire; Icon, list 1: cold | confirmed |
| Cudgel, Icon and Ward | strength +15, lightning +25 %, attack rating 406, defense 116, mana +22, poison +25 % | full set; Icon, list 2: defense; Ward, both lists | confirmed |
| Ward and Cudgel | poison +25 %, no mana | Ward, list 2 with the Cudgel | hypothesis confirmed |
| Ward and Icon | mana +22, no poison | Ward, list 1 with the Icon | hypothesis confirmed |

| Date | Decision | By |
|---|---|---|
| 2026-12-27 | No bug in the application: a guard test gives 21-348 and 325 for the Cudgel worn alone, green at once | developer, runner |
| 2026-12-27 | The rule 'a bonus without add func never comes' is replaced in the documents: such a bonus is an ordinary property | orchestrator, from the user's captures |
| 2026-12-27 | The reference card of the overlay still leaves these bonuses out: TASK-222, milestone 2.0 | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Game check done on 2026-12-27 on Urdyl. Merged into main by b19bc870 (guard test and documents, no production code). Ships in release 1.9. Every bonus of Civerb's Vestments agrees with the tables, and the order of the bonuses of Civerb's Ward is confirmed. Documents: business-rules.md, architecture.md, game-data-update.md, testing.md.
<!-- SECTION:FINAL_SUMMARY:END -->
