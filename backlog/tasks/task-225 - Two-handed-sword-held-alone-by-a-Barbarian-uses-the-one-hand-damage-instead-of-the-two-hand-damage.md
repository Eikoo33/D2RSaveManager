---
id: TASK-225
title: >-
  Two-handed sword held alone by a Barbarian uses the one-hand damage instead of
  the two-hand damage
status: To Do
assignee: []
created_date: '2026-12-27T23:16:59Z'
updated_date: '2026-12-27T23:23:33Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 233000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the game check TASK-197 (2026-12-28, Picsou, Barbarian 75, Shadowfang alone in the right hand, the other hand empty).

A Barbarian holds a two-handed sword (1or2handed) in one hand. When his other hand is empty, the game computes the damage of the sheet from the two-hand damage of the sword. The application takes the one-hand damage (mindam / maxdam), 'even with the other hand empty' (business-rules.md, rule marked 'deduced from the game, to check').

Capture of the game: Shadowfang, One-Hand Damage 4 to 18, Two-Hand Damage 16 to 34; Attack Damage 116-230, Attack Rating 1742, Defense 354.
Application on the same save: attack rating 1742 and defense 354 (right); physical 8-36 from 4-18 (strength +48 %, Blade Mastery 6 +53 %), fire 12-33, cold 25-75, lightning 1-8, poison 46: total 92-198.
With the two-hand damage: 16 x 2.01 = 32 and 34 x 2.01 = 68 (rounded down); 32 + 84 = 116 and 68 + 162 = 230: the two bounds of the game.

Open points: with a shield or a second weapon in the other hand the one-hand damage stays (not checked in game); the mercenary of act 5 keeps the one-hand damage (rule of its own, not checked).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sheet of a Barbarian who holds a two-handed sword with the other hand empty computes its physical damage from the two-hand damage of the sword
- [ ] #2 With an item in the other hand, the one-hand damage is kept
- [ ] #3 Picsou's case gives 116-230 with skills in a test
- [ ] #4 business-rules.md and rules-implementation.md give the rule and its source, without the mark 'to check'
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28, game check: Picsou with Shadowfang and the shield Stormguild in the other hand shows Attack Damage 93-204, Attack Rating 1742, Defense 450, the values of the application. The one-hand damage stays when the other hand holds an item: only the empty hand changes.
<!-- SECTION:NOTES:END -->
