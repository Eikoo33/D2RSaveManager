---
id: TASK-225
title: >-
  Two-handed sword held alone by a Barbarian uses the one-hand damage instead of
  the two-hand damage
status: Done
assignee: []
created_date: '2026-12-27T23:16:59Z'
updated_date: '2026-12-28T08:03:00Z'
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
- [x] #1 The sheet of a Barbarian who holds a two-handed sword with the other hand empty computes its physical damage from the two-hand damage of the sword
- [x] #2 With an item in the other hand, the one-hand damage is kept
- [x] #3 Picsou's case gives 116-230 with skills in a test
- [x] #4 business-rules.md and rules-implementation.md give the rule and its source, without the mark 'to check'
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | two-hand damage of a two-handed sword held alone by a Barbarian, tests of Picsou (116-230 alone, 93-204 with a shield), two comments left by TASK-224, documents | 28888878, 4b0be42e | GATES OK on 63da7844 (main with TASK-224 merged in), 3695 passed, 2 ignored | done |
| 2 | 2 | doc-reviewer | wording of the four documents changed | 2bd8f43a | - | done |
| 2 | 3 | rust-developer | unusable item in the other hand marked to check, the rule in the functional specification, precisions of the reviewers, documents only | 43a463a2 | doc_links: 0 problems | done |
| 3 | 4 | orchestrator | merge into main after TASK-224, groma scan and lint | 9805bb8d | no code change after the Rust green; front end unchanged since its green of TASK-224 (4298 tests, build); groma: 30 findings, all accepted, 0 new | done |

Reopened after the check in the game:

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 4 | 5 | rust-developer | an item the Barbarian cannot use in the other hand keeps the one-hand damage (game: 92-198), test of Picsou with a Monarch, documents | - | - | in progress |
| 5 | 6 | orchestrator | merge into main, groma scan and lint | - | - | to do |

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 4 | 5 | rust-developer | an item the Barbarian cannot use in the other hand keeps the one-hand damage (game: 92-198), test of Picsou with a Monarch, documents | 7995e9da, 194185f1 | GATES OK on the branch that holds this fix and TASK-197, 3698 passed, 2 ignored; front end: 4298 tests, coverage gate without gap, build | done |
| 5 | 6 | orchestrator | merge into main, groma scan and lint | 7f982e7d | the tree of main after the merges is the tree the runners checked; groma: 30 findings, all accepted, 0 new | done |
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

| Date | Check in the game | Game | Result |
|---|---|---|---|
| 2026-12-28 | Picsou, Shadowfang, and in the other hand a plain Monarch he cannot use (156 strength required, he has 48) | Attack Damage 92-198, Attack Rating 1742, Defense 354 | WRONG in the application (116-230): the game keeps the one-hand damage 4-18 as soon as the other hand holds an item, usable or not: 8-36 + 84-162 = 92-198. The defense of the unusable shield does not count (354) |

| Date | Decision | By |
|---|---|---|
| 2026-12-28 | The task is reopened to fix this case: only a hand that holds nothing gives the two-hand damage | orchestrator, from the capture of the user |

Correction of the decision about the mercenary of act 5: its row of business-rules.md ("mindam / maxdam") carries no mark "to check" and was left as it is; no capture of the game shows a mercenary of act 5 with a two-handed sword.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A Barbarian who holds a two-handed sword (1or2handed) gets its two-hand damage on his sheet only when the other hand of the weapon set holds nothing, as the game shows (Picsou, Shadowfang alone: 116-230). Any item worn in the other hand keeps the one-hand damage: a usable shield (93-204, seen in the game), a shield he cannot use (92-198, seen in the game), a second weapon or a grimoire (deduced). An item he cannot use still counts for nothing else. The mercenary of act 5 is unchanged.

Merge commits: 9805bb8d (first part) and 7f982e7d (unusable item, after the check in the game) on main. Ships in release 1.9.

Checks: cargo xtask verify --without-mutants GATES OK, 3698 tests passed, 2 ignored; front end 4298 tests, coverage gate without gap, build; doc_links 0 problems; groma scan and lint: nothing new.

Documents modified: business-rules.md, rules-implementation.md, functional-specification.md, procedures new-class-or-skills.md and game-data-update.md, testing.md. User guide checked: no passage nor screenshot shows this rule.
<!-- SECTION:FINAL_SUMMARY:END -->
