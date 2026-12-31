---
id: TASK-224
title: >-
  Elemental damage of the sheet ignores the percent to the skill damage of its
  element
status: Done
assignee: []
created_date: '2026-12-27T23:02:00Z'
updated_date: '2026-12-28T07:55:54Z'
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
- [x] #1 The sheet of Anjali (two Mosaic, Raven Frost, two lightning charms) gives 198-454 and 201-463 with her skills
- [x] #2 The percents of both weapons count for each weapon, each element is rounded down once
- [x] #3 business-rules.md, rules-implementation.md and the detail of the damage on the sheet tell the rule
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
| 1 | 1 | rust-developer | percent to the skill damage of an element of the items, one or two weapons | 8621c702 | GATES OK, 3688 passed | done |
| 1 | 2 | rust-developer | elemental masteries in the values with skills, percent of the poison, documents | 9ded4d3a, 517f847a, e733d63a | GATES OK, 3688 passed | done |
| 2 | 3 | rust-developer | mercenary left out of the percent, tests of the poison and of the fire from the game, documents | b723063c, 0898f848 | GATES OK, 3691 passed, 2 ignored | done |
| 2 | 4 | frontend-developer | label of the percent line of an elemental or poison section of the detail | a2df6b52 | front runner green: 4298 tests in 166 files, coverage gate without gap, build without warning | done |
| 3 | 5 | doc-reviewer | wording of the seven documents changed | 9c9a93cb | - | done |
| 3 | 6 | rust-developer | twelve facts found by the reviewers, documents only | 875c6772 | doc_links: 0 problems | done |
| 3 | 7 | doc-reviewer | wording of the six documents corrected | 22732f47 | - | done |
| 3 | 8 | rust-developer | seven precisions of the reviewers, documents only | 962f699b | doc_links: 0 problems | done |
| 4 | 9 | orchestrator | merge into main, groma scan and lint | e462477a | the two greens cover the merge; groma: 30 findings, all accepted, 0 new | done |
| 5 | 10 | rust-developer, doc-reviewer, frontend-developer | user guide: lines of the percent and of the mastery in the detail of a damage, order of the physical lines in ui-design-character-sheet.md, PDF regenerated | ffd57a98, 86136136, dbd06ebe, 04519397, merged with TASK-197 in ea1690d7 | GATES OK, 3698 passed; front end 4298 tests, build | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Checks in the game (2026-12-28):

| Case | Capture of the game | Computation | Result |
|---|---|---|---|
| Anjali, Assassin 97, two Mosaic | Attack Damage 198-454 and 201-463 | cold 15-45 x 1.20 = 18-54, lightning 2-18 x 1.29 = 2-23, the percents of the two weapons count for each | percent of the items proved for cold and lightning |
| Ilda, Sorceress 91, Attack | Attack Damage 74-449, Attack Rating 175 | physical 48-112, fire 1-6 x 2.00 (Fire Mastery 11), lightning 5-67 x 4.86 (Lightning Mastery 29), rounded down | the percent of a mastery counts like the percent of the items |
| Eikrud, Warlock 96, one weapon | Attack Damage 265-365 | fire 22-68 x 1.08 = 23-73 (Harlequin Crest, +8 %) | percent of the items proved for fire |
| Urdyl bare-handed, Trang-Oul's Claws (+25 % poison), charm 175 poison over 6 seconds | Attack Damage 220-223, Attack Rating 170, Defense 117 | 175 x 1.25 = 218.75, rounded down once to 218 | percent of the poison proved, one rounding at the end |
| Durga, desert mercenary 90, Demon's Arch and Ormus' Robes (+10 % fire, +15 % lightning) | Damage 808-1526 | 553-870 + 232-323 + 23-333, no percent | the mercenary screen does not apply the percent |

Not proved in the game, marked "to check" in business-rules.md: the sum of the items and of a mastery on the same element; an elemental aura together with a percent of an item.

Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-28 | The percent of a mastery skill counts in the values with skills | user (capture of Ilda) |
| 2026-12-28 | The removal of damage::change_the_damage, left without caller by the fix, is accepted | user |
| 2026-12-28 | The mercenary is left out of the percent, for the four elements | user (capture of Durga) for fire and lightning; developer for cold and poison, deduced from the same capture, accepted by the orchestrator |
| 2026-12-28 | The poison is rounded down once, after the percent | developer, then proved by the capture of Urdyl |
| 2026-12-28 | withSkills.damage exists only when the damage differs from the damage without skills | developer, accepted by the orchestrator |

| 2026-12-28 | "Elemental mastery" names the skills Fire Mastery and Lightning Mastery only; the percent of the character is "the percent of the element" | developer, accepted by the orchestrator |
| 2026-12-28 | The damage of an aura raised by no percent stays marked to check, with a percent of the items and with a mastery | reviewers, accepted by the orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The elemental damage of an attack on the sheet of a character is now raised by the percents "+N% to Fire / Cold / Lightning / Poison Skill Damage" of the items and by the skills Fire Mastery and Lightning Mastery, as the game does (Anjali 198-454 and 201-463, Ilda 74-449, Eikrud 265-365, Urdyl 220-223). The percents of both weapons count for each weapon and each element is rounded down once. A mercenary gets no percent (Durga, 808-1526). The detail of a damage shows the percent line under its element, with the text of the game.

Merge commits: e462477a on main; the sentence of the user guide and its PDF came with ea1690d7. Ships in release 1.9.

Checks: cargo xtask verify --without-mutants GATES OK; front end 4298 tests, coverage gate without gap, build; doc_links 0 problems; groma scan and lint: nothing new.

Still marked to check in business-rules.md: the percents of the items and of a mastery on the same element; an elemental aura with a percent of the items or with a mastery.

Documents modified: business-rules.md, rules-implementation.md, functional-specification.md, api.md, data-model.md, frontend-character-sheet.md, ui-design-character-sheet.md, testing.md, user-guide.md and its PDF.
<!-- SECTION:FINAL_SUMMARY:END -->
