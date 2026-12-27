---
id: TASK-27
title: Skills and auras in the character statistics
status: In Progress
assignee: []
created_date: '2026-12-16T19:01:45Z'
updated_date: '2026-12-27T08:31:01Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Branch feature/skills-in-statistics, shared with TASK-196 and TASK-209.

| Wave | # | Agent | Content | Commits | Runner | State |
|---|---|---|---|---|---|---|
| 0 | study | Plan | what the tables and the saves give, parts P0 to P6, 14 questions | | | done |
| 1 | P0 | rust-developer | formulas of the skills read from skills.txt and evaluated (skill_formulas.rs, skill_effects.rs) | 06e9cc70, d3a1ded7, e2c28c35 | GATES OK at e2c28c35 (3512, 2 ignored) | done |
| 1 | saves | rust-developer | reference saves Picsou, Qarom, Baltazar, Clood; 20 golden files added | a8dcc3fa, 34e57fcc, 694fa718 | GATES OK at 694fa718 (3520, 2 ignored) | done |
| 2 | P1 | rust-developer | passives without condition: values with the skills per weapon set, source kind skill; Advanced lines of Warmth and of the Sorceress masteries | 6a2a0679, 2c668792 | GATES OK at 2c668792 (3541, 2 ignored) | done |
| 2 | P1b | rust-developer | Iron Skin on the whole defense, Increased Stamina, after the captures of the game | 354bf69b, 0ef319da … 9c38450b | GATES OK at 9c38450b (3545, 2 ignored) | done |
| 3 | P5 | rust-developer | masteries and Levitate on attack rating and damage: done with TASK-196 | see TASK-196 | | done |
| 3 | F1 | frontend-developer | column "with skills", rows per weapon, second row of resistances, lines that name the skill | f33c75ca, e3ad5f75, 348b15ad, 944cf38e, bf5434b2 | front green at bf5434b2 (4139 tests, 163 files, 100 %, build ok) | done |
| 4 | M | rust-developer, frontend-developer | main (TASK-202 to 208) merged into the branch | | | in progress |
| 5 | F2 | frontend-developer | mercenary with two swords (TASK-196), facts of the reviewers, user guide and PDF | | | to do |
| 6 | P3 | rust-developer, frontend-developer | auras of the mercenary and of the items, with their boxes | | | to do |
| 7 | P4 | rust-developer, frontend-developer | auras of a Paladin, one chosen on the sheet, kept per character | | | to do |
| 8 | P6 | rust-developer | Levitate on the requirements | | | waits for two answers of the user |
<!-- SECTION:PLAN:END -->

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

| Date | Decision | By |
|---|---|---|
| 2026-12-27 | Levitate on the requirements changes only the column "with skills"; the column "with items" stays as it is | user |
<!-- SECTION:NOTES:END -->
