---
id: TASK-241
title: >-
  Active skills: the skills that the items cast or hold in charges (Fortitude,
  Treachery, Demon Limb…)
status: Done
assignee: []
created_date: '2026-12-29T11:02:45Z'
updated_date: '2026-12-29T12:42:45Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-15
dependencies:
  - TASK-237
  - TASK-239
type: enhancement
ordinal: 249000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Some items cast a skill by themselves, or hold charges of a skill. Fortitude has "20% chance to cast level 15 Chilling Armor when struck". The sheet does not count these skills. The user asked on 2026-12-29 to simulate them with the choice of the block "Active skills", and to do it in a generic way for every item.

The rule reads the statistics of the items (chance to cast, charges). No list of items is written in the code.

**Skills found in the game tables (Reign of the Warlock) that change a value of the sheet**

| Skill | Items that give it |
| --- | --- |
| Chilling Armor | Fortitude (when struck, 15), magic items (charges) |
| Frozen Armor, Shiver Armor | magic items (charges) |
| Fade | Treachery (when struck, 15), Last Wish (when struck, 11), Spirit Ward (when struck, 8) |
| Venom | Treachery (on striking, 15), Grief (on striking, 15), Dragon (when struck, 18), Arachnid Mesh and Andariel's Visage (charges, 3) |
| Enchant | Obedience (on kill, 21), Demon Limb (charges, 23), Todesfaelle Flamme (charges, 10), Lava Gout (on striking, 10), Immortal King's Soul Cage (when struck, 5), magic items (charges) |
| Burst of Speed | Hustle in a weapon (on striking, 1) |
| Cloak of Shadows | Nadir (charges, 13), Darksight Helm (charges, 5) |
| Blaze | Enlightenment (when struck, 15), Infernostride (when struck, 8) |
| Shout, Battle Orders, Battle Command | magic items (charges) |
| Mark of the Wolf, Mark of the Bear | Metamorphosis (on striking, 1): not in the list of the skills with a duration yet |
| Delirium Change | Delirium (when struck, 1): not in the list yet, its shape is to study |

The curses (Decrepify, Amplify Damage…) act on the monsters. Bone Armor, Cyclone Armor and Psychic Ward have no value on the sheet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An item worn that casts a skill with a duration (on striking, on attack, on kill, when struck) puts this skill in the list
- [x] #2 The charges of an item do the same
- [x] #3 The line tells what triggers the skill, with its chance, or that it comes from charges
- [x] #4 An active skill of an item changes the same values as the skill of the character, at the level of the item
- [x] #5 Mark of the Wolf, Mark of the Bear and Delirium Change are studied, and counted or left out with a reason
- [x] #6 No item is named in the code
- [x] #7 A skill given by the character and by an item has two lines, each at its own level, and only one of them can be active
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
All the increments of TASK-237 to TASK-242 are gathered on the branch `feature/active-skills`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | skills of the items in the list and in the values, item and trigger in the API | `5d75aa13` / `4cdf9ee2` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 1 | 2 | frontend-developer | line with the item and the trigger, one line for the character and one for the item | `837ce765`, `9f3ebfa4` / `8c5807bb` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 2 | 3 | rust-developer | Delirium | `cb34e0c0` / `40e04dd7` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 3 | 4 | orchestrator | pictures and PDF of the guide, Groma, merge into `main` | | | in progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
**Decisions**

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | Chances to cast and charges both count | user |
| 2026-12-29 | One line per skill, with its highest level and the item that gives it | user |
| 2026-12-29 | Generic: the statistics of the items decide, no list of items | user |
| 2026-12-29 | In 1.10, as soon as possible | user |
| 2026-12-29 | The level of an item is fixed: the bonuses to skills do not raise it. To check in the game | orchestrator |
| 2026-12-29 | The casts at a level-up and at the death are left out. Otherwise the Venom 23 of a Rainbow Facet would hide the real Venom of an Assassin, with the rule of the highest level | orchestrator, told to the user |

| 2026-12-29 | Replaces the line on the highest level: the skill of the character and the one of an item each have their line, and the user chooses. Among the items, the highest level | user |

| 2026-12-29 | Delirium is added with the values of the tables. The user does not have the item, so it is not checked in the game | user |
| 2026-12-29 | The items of the mercenary are in TASK-242 | user |

**Checked in the game (capture of the user, 2026-12-29)**

Valhara, in town, tab I, Chilling Armor just cast by Fortitude.

| Value | Game | Application |
| --- | --- | --- |
| defense with Chilling Armor 15 | 6097 | 6097 |
| attack rating | 5446 | 5446 |
| damage of the attack, without the aura of the mercenary | 919-6302 | 902-6219 physical and 17-83 elemental: 919-6302 |
| life, mana, stamina | 798, 407, 250 | the same |
| resistances (fire, cold, lightning, poison) | 18, -13, 55, 3 | the same |

Her items give +2 to all skills. The level 17 would give 6481. So the bonuses to skills do not raise the level of an item.

Capture of the user, 2026-12-29: Kara in town, normal attack, before and after Venom 3 cast by the charges of Arachnid Mesh.

| Value | Game | Application | Result |
| --- | --- | --- | --- |
| Attack damage, no active skill | 6-60 | 6-60 | confirmed |
| Attack damage, Venom of the belt | 96-170 | 96-170 (poison 90-110 added) | confirmed |
| Attack rating | 75 | 75 | confirmed |

The charges follow the rule of the other skills cast by the items: the level written on the item counts, and the bonuses to the skills do not raise it. The game draws the damage in yellow before, in green with Venom.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The active skills hold the skills that the items cast or hold in charges, Delirium included, with the item, the trigger and the chance. Confirmed in the game on Valhara (Fortitude) and Kara (charges of Arachnid Mesh). The points left to check are in TASK-233.

Merged into `main` by `0d2e37d5`, shipped in release 1.10. Checks: backend GATES OK, 4093 tests passed; front end 4592 tests passed, coverage without a gap, build OK. Groma scanned and curated, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
