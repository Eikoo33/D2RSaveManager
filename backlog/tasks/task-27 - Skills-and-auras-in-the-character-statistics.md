---
id: TASK-27
title: Skills and auras in the character statistics
status: In Progress
assignee: []
created_date: '2026-12-16T19:01:45Z'
updated_date: '2026-12-26T17:42:07Z'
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
<!-- SECTION:NOTES:END -->
