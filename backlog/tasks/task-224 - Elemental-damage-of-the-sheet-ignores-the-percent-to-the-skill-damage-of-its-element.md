---
id: TASK-224
title: >-
  Elemental damage of the sheet ignores the percent to the skill damage of its
  element
status: To Do
assignee: []
created_date: '2026-12-27T23:02:00Z'
updated_date: '2026-12-27T23:26:43Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 232000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the game check TASK-197 (2026-12-28, Anjali, Assassin 97, two Mosaic claws).

The game raises the elemental damage of an attack by the statistics '+N% to Cold / Lightning / Fire Skill Damage' of the active items. The application does not.

Capture of the game (Attack on the right button): Attack Damage 198-454 and 201-463, Attack Rating 1608 and 1608, Defense 308.
Application on the save: physical 178-377 and 181-386 (right), attack rating 1608 (right), cold 15-45 (Raven Frost), lightning 2-18 (two charms): totals 195-440 and 198-449.
Her two Mosaic give +12 % and +8 % to Cold Skill Damage, +15 % and +14 % to Lightning Skill Damage.
Cold: 15-45 x 1.20 = 18-54. Lightning: 2-18 x 1.29 = 2-23 (2.58 and 23.22 rounded down). 178 + 18 + 2 = 198, 377 + 54 + 23 = 454, 181 + 20 = 201, 386 + 77 = 463: the four bounds of the game.

Open points, to ask the user when the task starts: does the percent of a mastery skill (Lightning Mastery of a Sorceress) count the same way; the mercenary; the damage of the auras Holy Fire, Holy Shock and Holy Freeze, which business-rules.md leaves out, to check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sheet of Anjali (two Mosaic, Raven Frost, two lightning charms) gives 198-454 and 201-463 with her skills
- [ ] #2 The percents of both weapons count for each weapon, each element is rounded down once
- [ ] #3 business-rules.md, rules-implementation.md and the detail of the damage on the sheet tell the rule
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
2026-12-28, capture of Ilda (Sorceress 91, Attack on the right button): Attack Damage 74-449, Attack Rating 175. Physical 48-112, fire 1-6 x 2.00 (Fire Mastery 11, +100 %), lightning 5-67 x 4.86 (Lightning Mastery 29, +386 %) rounded down: 74-449. So the percent of a mastery skill counts like the percent of the items. Open points left: the mercenary, the poison, the auras.

2026-12-28, capture of Eikrud (Warlock 96, one weapon): Attack Damage 265-365. Application: physical 238-274, fire 22-68, cold 3-6, lightning 1-12 = 264-360. His helm gives +8 % to Fire Skill Damage: fire 22-68 x 1.08 = 23-73 rounded down, total 265-365. Third case, with one weapon.

2026-12-28, game check of the poison: Urdyl bare-handed (2-5) with Trang-Oul's Claws (+25% to Poison Skill Damage) and a small charm '+175 poison damage over 6 seconds' shows Attack Damage 220-223, Attack Rating 170, Defense 117. 175 x 1.25 = 218.75, rounded down to 218: 2 + 218 and 5 + 218. The percent to the poison skill damage counts, with one rounding down at the end. The application before the fix gives 177-180 (170 and 117 right).

2026-12-28, game check of the mercenary: Durga (desert mercenary 90) with Demon's Arch (fire 232-323, lightning 23-333) and Ormus' Robes (+10% fire, +15% lightning skill damage) shows Damage 808-1526 = 553-870 + 232-323 + 23-333. The mercenary screen does not apply the percent. The fix must not change the damage of a mercenary.

2026-12-28, user decision: the removal of damage::change_the_damage (no caller left after the fix) is accepted.
<!-- SECTION:NOTES:END -->
