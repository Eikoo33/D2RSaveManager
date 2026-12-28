---
id: TASK-225
title: >-
  Two-handed sword held alone by a Barbarian uses the one-hand damage instead of
  the two-hand damage
status: In Progress
assignee: []
created_date: '2026-12-27T23:16:59Z'
updated_date: '2026-12-28T07:21:47Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | two-hand damage of a two-handed sword held alone by a Barbarian, tests of Picsou (116-230 alone, 93-204 with a shield), documents | - | - | in progress |
| 2 | 2 | doc-reviewer | wording of the documents changed | - | - | to do |
| 3 | 3 | orchestrator | merge into main after TASK-224, groma scan and lint | - | - | to do |

Branch wt/t225, created from wt/t224 (9c9a93cb): both tasks change damage.rs, TASK-224 is merged first.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28, game check: Picsou with Shadowfang and the shield Stormguild in the other hand shows Attack Damage 93-204, Attack Rating 1742, Defense 450, the values of the application. The one-hand damage stays when the other hand holds an item: only the empty hand changes.

Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-28 | The task starts in parallel with the end of TASK-224, on a branch created from wt/t224 | user (start), orchestrator (branch) |
| 2026-12-28 | The mercenary of act 5 keeps the one-hand damage; the rule stays marked to check, no capture of the game | orchestrator |

| 2026-12-28 | An item the character cannot use in the other hand leaves it empty: two-hand damage. Kept, marked "deduced from the game, to check" | developer for the rule, user for the mark |

Check to make in the game: Picsou, Shadowfang, and in the other hand a shield he cannot use.
<!-- SECTION:NOTES:END -->
