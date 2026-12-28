---
id: TASK-233
title: 'Game check: attack rating and damage of the selected skills'
status: To Do
assignee: []
created_date: '2026-12-28T17:53:13Z'
labels:
  - game-data
  - backend
milestone: m-15
dependencies:
  - TASK-220
type: game-check
ordinal: 241000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-220 gives the attack rating and the damage of the skill of each button, and of the skills of the mercenary. Only the auras of Clood were compared with captures of the game. The other values come from the tables of the game and are marked "to check" in business-rules.md. This task compares them with captures (user decision, 2026-12-28: a task of its own).

The values below come from the reference saves. The user's real characters may have changed since: read the value of the sheet at the time of the capture. Out of town, no party, no other active skill. A capture shows the Character screen with the skill on its button.

First, the captures that check a whole family of formulas:

| # | Character | Skill | Attack rating | Damage | What it checks |
| --- | --- | --- | --- | --- | --- |
| 1 | Picsou, set I | Berserk 25 | 6195 / 6195 | 807-933 and 402-503 | a hit with two weapons, damage converted to magic |
| 2 | Ilda, set I | Chain Lightning 28 | none | 15-6314 | a spell with synergies and mastery |
| 3 | Baltazar, set I, Concentration on the right button | Blessed Hammer 25 | none | 4658-4730 | the effect of Concentration. With another aura: 1709-1735 |
| 4 | Valhara, set I | Strafe 29 | 12939 | 1400-9613 | a hit with a bow |
| 5 | Valhara or any amazon | Multiple Shot | see the sheet | none given | what its share of 96/128 of the weapon applies to |
| 6 | Anjali, set I | Dragon Talon 17, Dragon Tail 15 | 5208, 2527 | 12-31, 35-96 (28-77 of fire included) | the kicks |
| 7 | Anjali, set I | Fists of Fire, Royal Strike | 4327 | 178-377 and 181-386, 198-454 and 201-463 | the charge-up skills |
| 8 | Clood, bare hands | Vengeance 3, Sanctuary 3 | 798, none | 4-13, 17-50 | a hit with elements, the aura without a capture |
| 9 | Qarom, set II | Smite 6, without then with Holy Shield 11 | none | 34-293, 125-394 | the shield and Holy Shield |
| 10 | Eikar, set I | Flame Wave 29 | none | 1085-1450 per second, 2772-3101 at once | a damage that lasts |
| 11 | a werebear druid | Shock Wave | none | see the sheet | the percent of the shape does not raise it |

The full list of values, second weapon sets and mercenaries included, is in the notes of TASK-220.

Points of rule to settle with the captures:

- the skills without a value: Hunger, Thorns, Lightning Bolt, Blade Fury, Echoing Strike, Blade Sentinel, Blade Shield;
- Charged Strike and Lightning Strike: the game may show the lightning alone;
- an aura that an item gives, put on a button;
- rounding of the diminishing values: Natural Resistance level 2 gives 21, or 22;
- order of the weapon sets: set I of Baltazar shows Blessed Hammer and Concentration;
- the mercenary: the game shows its normal attack only, so few values can be compared. Jab with a polearm, no synergy, no damage with a percent of the element.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each of the eleven captures of the description is compared with the sheet, and its result is noted in the task
- [ ] #2 A value that differs from the game is corrected with a test on a reference save, or gets its own bug task
- [ ] #3 business-rules.md no longer says to check for what the captures confirm
- [ ] #4 Each skill without a value either gets its rule from a capture, or keeps its reason in business-rules.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
