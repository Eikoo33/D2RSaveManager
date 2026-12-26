---
id: TASK-27
title: Skills and auras in the character statistics
status: In Progress
assignee: []
created_date: '2026-12-16T19:01:45Z'
updated_date: '2026-12-26T20:33:29Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
type: feature
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-12): count the passive skills (Barbarian's Natural Resistance, masteries…) and the auras (Paladin, act 2 mercenary) in the statistics "with items" of the sheet; left out of the first version (RG-PERS-03, TASK-4). Needs the skills section of the .d2s and skills.txt.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| 2026-12-26 | Levitate of the Warlock lowers the requirements of the weapons for him (2 % per level, at most 50 %; seen in the game by TASK-30: Dreadfang 104 / 55 on a Warlock, 108 / 57 for the item alone). The card of an item keeps its own requirements. This task counts Levitate to know whether a Warlock can wear a weapon. | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Scope: the four parts proposed when the task was first opened (passive skills, auras of the character, aura of the mercenary, bonuses to the skills) | user |
| 2026-12-26 | The aura counted is chosen by the user on the sheet | user |
| 2026-12-26 | The sheet gets a column of its own for the values with the skills; its starting value is the value with items | user |
| 2026-12-26 | Launched after TASK-194; the task is worked with the user step by step: a study first, then the choices | user |

Decisions of 2026-12-26 (dialog with the user, after the study)

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Classes without a reference save: the saves of the user are read. Picsou (Barbarian), Qarom, Baltazar and Clood (Paladins) become reference saves | user |
| 2026-12-26 | Order: first what the current characters prove (Penetrate, masteries of Ilda, Might of the mercenary) | user |
| 2026-12-26 | Cast skills that last (Battle Orders, Shout, armours, shapes) are out: TASK-205 | user |
| 2026-12-26 | Bonuses to the skills = attack rating and damage of the weapon masteries and of Levitate, on the existing lines | user |
| 2026-12-26 | A passive without an invested point counts as soon as items raise it to level 1 | user |
| 2026-12-26 | Effects that are not a number of the sheet (Critical Strike, Dodge...) are left out: TASK-206 shows them in another box later | user |
| 2026-12-26 | Resistances with skills: a second row, shown only when a skill gives something | user |
| 2026-12-26 | Auras offered: only the available ones (the character's, the mercenary's, those of worn items) | user |
| 2026-12-26 | One aura chosen for the character, plus a box per mercenary or item aura, ticked by default | user |
| 2026-12-26 | The choice is kept per character in the browser | user |
| 2026-12-26 | The panel of the mercenary gets the chosen aura of the character | user |
| 2026-12-26 | Auras that only touch enemies are not offered | user |
| 2026-12-26 | Plan in parts: P0 formula reader, P1 passives without condition, P2 Advanced lines, P3 mercenary and item auras, P4 Paladin auras, P5 masteries and Levitate on attack rating and damage, P6 Levitate on requirements | orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Captures of the game (Valhara, Picsou, Ilda) confirm Penetrate, Natural Resistance and the three Sorceress masteries; Iron Skin applies to the whole defense (Picsou 354); Increased Stamina counts (Picsou 1059) | user (captures) |
| 2026-12-26 | Warmth: the game shows 75 % for Ilda, the application 183 %. The application keeps 183 % for now, the gap stays written as a known difference; no check in the game now | user |
<!-- SECTION:NOTES:END -->
