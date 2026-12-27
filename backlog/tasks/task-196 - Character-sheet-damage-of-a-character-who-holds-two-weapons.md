---
id: TASK-196
title: 'Character sheet: damage of a character who holds two weapons'
status: Done
assignee: []
created_date: '2026-12-26T14:20:07Z'
updated_date: '2026-12-27T18:08:31Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-12
dependencies: []
type: feature
ordinal: 204000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-26, while planning TASK-194). TASK-194 shows the attack damage of a character from the weapon in hand, but not for a character who holds two weapons (Barbarian, Assassin with two claws): no reference save and no capture of the game exist for this case, so TASK-194 shows no damage for it. This task adds it. Open points, to ask when the task is launched: one line per weapon or one line; which weapon the attack rating uses; the user provides a save and a capture of the Character screen of such a character.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The attack damage of a character who holds two weapons is shown in the Character tab
- [x] #2 The values agree with a capture of the game for a reference save with two weapons in hand
- [x] #3 business-rules.md gives the rule and its source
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
Branch feature/skills-in-statistics, shared with TASK-27.

| # | Agent | Content | Commits | Runner | State |
|---|---|---|---|---|---|
| 1 | rust-developer | attack rating and damage of each of two weapons (two_weapons.rs, stats.twoWeapons) | c60641e9, 85eec0e6, 188fbec9, 3c09abd2 | GATES OK at 3c09abd2 (3562, 2 ignored) | done |
| 2 | rust-developer | mastery, normal damage and poison with one weapon, bare hands and for the mercenary | 652a9609, 4f1c46c0, 81e349eb | GATES OK at 81e349eb (3572, 2 ignored) | done |
| 3 | frontend-developer | rows per weapon on the sheet, with TASK-27 | f33c75ca … bf5434b2 | front green at bf5434b2 (4139 tests, 163 files) | done |
| 4 | rust-developer | mercenary with two swords: one attack rating and one damage per sword | e065f56b, 571ac952, 09da5ec0, 991dcac9 | GATES OK (3575, 2 ignored) | done |
| 5 | frontend-developer | front end of the mercenary lines, frontend-character-sheet.md, user guide | e0ba48b3, e506d2cc, 5ad87502 | front green at 5ad87502 (4227 tests, 164 files) | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-26 | The user's first captures of Picsou show Berserk on the left click (Berserk damage 807-933, Berserk attack rating 6195 / 6195): the user takes a new capture with Attack on the left click; the task starts when it is there | user |
| 2026-12-26 | Damage of a character with two weapons: shown like the game shows it on that capture (one value per weapon if the game shows two) | user |
| 2026-12-26 | Attack rating: one per weapon, like the game | user |
| 2026-12-26 | Reference save: Picsou (backend/testdata/saves, added by TASK-27) holds two weapons | orchestrator |

| 2026-12-26 | Capture received (Picsou, level 75 Barbarian, weapon set I, Attack on the left click, Battle Command on the right): ATTACK Damage 541-632 and 136-202 (two lines, one per weapon), ATTACK Rating 1742 and 1742, Defense 354 | user |

| 2026-12-26 | The normal damage of Grief added after the percents and the poison of two charms floored (46): rules from the capture alone, accepted, marked to check | user |
| 2026-12-26 | The same rules (weapon mastery, normal damage, poison) extend to a character with one weapon and to the mercenary; the user gives a capture to confirm (for example Picsou with Grief and a shield) | user |

| 2026-12-26 | Levitate counts as a mastery of a weapon, for every weapon, bows included; it stays to check in the game | user |
| 2026-12-26 | A mercenary who holds two swords gets one line per sword, like the character (replaces the right-hand sword chosen by the developer); increment to do after the front increment | user |
| 2026-12-26 | A throwing weapon held in the hand gets the mastery of its type (Blade, Axe, Spear); Throwing Mastery does not count | user (choice of the developer accepted) |

| 2026-12-26 | Mercenary with two swords, backend: mercenaryStats.twoWeapons is a flat array [right hand, left hand]; with two swords the single damage is null and the single attack rating counts both swords, like the character (e065f56b, runner GATES OK, 3575 tests) | developer, to confirm by the user |
| 2026-12-26 | Work stopped on the user's request after this increment. Still to do before any merge: the front end of the mercenary lines (api.ts types damage non-null, SheetMercenary passes it to StatsPanel), frontend-character-sheet.md, user guide | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Character tab shows the attack rating and the damage of each of two weapons in hand, for a character and for a mercenary with two swords. Checked by the user in the game on 2026-12-27 with Picsou and two wands in weapon set II: 85-158 twice and attack rating 968, as the sheet shows. Closed on the user's request. Runners green on the merged result with TASK-27 (GATES OK, 3667 passed, 2 ignored; front 4284 tests in 166 files, build ok); groma scan and lint run after the merge (0 new, 0 stale). Documents: business-rules.md, rules-implementation.md, frontend-character-sheet.md, user guide. Merge commit e2ddf847 on main, ships in 1.9.
<!-- SECTION:FINAL_SUMMARY:END -->
