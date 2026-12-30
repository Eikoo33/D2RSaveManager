---
id: TASK-222
title: >-
  Overlay: reference card, permanent bonuses of two set items, spell level by
  item level, ethereal rules
status: To Do
assignee: []
created_date: '2026-12-27T20:43:23Z'
updated_date: '2026-12-28T16:41:05Z'
labels:
  - backend
  - game-data
  - docs
milestone: m-13
dependencies: []
type: bug
ordinal: 230000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Game checks (test E, 2026-12-27) show three gaps of the card of an item that the user never found, described from the game tables. (1) Civerb's Cudgel (maximum damage per character level) and Trang-Oul's Claws (+25 % to poison skill damage) have a bonus in the columns of the own set bonuses with an empty add func. The documents say that these bonuses never come and the description leaves them out. The game always gives them, even with one piece worn. (2) Seven uniques have a chance to cast a skill at level 0 in the tables (Stormrider, Boneslayer Blade, Snowclash, Hellslayer, Lightsabre, Stormspire, The Rising Sun). The game computes the level from the item level. The card does not describe these lines. (3) An item that is always ethereal (Ethereal Edge, Ghostflame, Shadowkiller, Wraithflight): the game adds 50 % to the base damage, rounded down, before the enhanced damage, lowers strength and dexterity required by 10, and shows no durability line for an indestructible item.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The reference card of Civerb's Cudgel shows its maximum damage per character level, and the one of Trang-Oul's Claws its +25 % to poison skill damage, as permanent properties
- [ ] #2 The reference card of each of the seven uniques describes its chance to cast, in the form the user chooses for a level that depends on the item level
- [ ] #3 The reference cards of Ethereal Edge and Ghostflame show 238-422 and 150-228 for the rolls of the captures, requirements lowered by 10, and no durability line
- [ ] #4 business-rules.md replaces the rule 'these bonuses never come' and the mark 'to check in the game' of the level 0 by the rules checked in the game, with the formula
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
Game checks of 2026-12-27 (user's captures, items held by the character "test", then worn by Urdyl).

| Item | Item level | Skill (required level) | Level in game |
|---|---|---|---|
| Stormrider | 97 | Charged Bolt (1) | 20 |
| Boneslayer Blade | 57 | Holy Bolt (6) | 13 |
| Snowclash | 79 | Blizzard (24) | 14 |
| Hellslayer | 87 | Fire Ball (12) | 19 |
| Lightsabre | 87 | Chain Lightning (18) | 18 |
| Stormspire | 99 | Charged Bolt (1) | 20 |
| The Rising Sun | 87 | Meteor (24) | 16 |

Formula that fits the seven: level = floor((item level - required level of the skill) / 4) + 1, at most 20.

| Check | In game |
|---|---|
| Urdyl (druid, level 90, strength 170), bare hands | 2-5, attack rating 250 |
| Civerb's Cudgel alone | 21-348, attack rating 325 |
| Civerb's Cudgel with Civerb's Icon | 21-348, attack rating 325 |
| Civerb's Cudgel with Icon and Ward (strength 185) | 22-367, attack rating 406 |
| Ethereal Edge (Silver-edged Axe 62-110, +156 %) | 238-422, dexterity 55, strength 156, Indestructible, no durability line |
| Ghostflame (Legend Spike 31-47, +227 %) | 150-228, dexterity 57, strength 55, Indestructible, no durability line |

The maximum of the Cudgel is 129 = 18 + 21 + 90 (1 per level). The owned Cudgel and the owned Trang-Oul's Claws already show their line in the application: it is saved in the item as an ordinary property.

Open points, to ask the user when the task is launched:
- what the reference card shows for a chance to cast whose level depends on the item level (nothing, a range "level 1 to 20", a sentence);
- whether the ethereal rules are already applied by the whole description of the reference card, or still left out.

| Date | Decision | By |
|---|---|---|
| 2026-12-28 | Chance to cast whose level depends on the item level: the card shows the possible range (example: level 14 to 19), from the lowest to the highest level that the item can have, with the formula checked in the game | user |
<!-- SECTION:NOTES:END -->
