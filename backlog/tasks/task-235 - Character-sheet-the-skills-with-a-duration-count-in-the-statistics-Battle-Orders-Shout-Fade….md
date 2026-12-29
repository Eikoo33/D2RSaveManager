---
id: TASK-235
title: >-
  Character sheet: the skills with a duration count in the statistics (Battle
  Orders, Shout, Fade…)
status: Done
assignee: []
created_date: '2026-12-28T18:34:41Z'
updated_date: '2026-12-29T10:22:40Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-15
dependencies:
  - TASK-219
type: feature
ordinal: 243000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's answer when TASK-219 started (2026-12-28): the skills with a duration must count too, not only the passive skills. TASK-219 delivers the passive skills. This task adds the skills with a duration, which are bigger: the save does not say whether they are active.

Skills of this kind that act on the character, from `aurastat` of skills.txt (the curses, the summons and the charges are left out):

| Class | Skills |
| --- | --- |
| Barbarian | Shout, Battle Orders, Battle Command, Frenzy, Concentrate, Berserk |
| Sorceress | Frozen Armor, Shiver Armor, Chilling Armor, Enchant |
| Paladin | Holy Shield |
| Druid | Werewolf, Werebear, Feral Rage, Maul, Cyclone Armor |
| Necromancer | Bone Armor |
| Assassin | Quickness, Fade, Venom |
| Warlock | Engorge, Consume, Psychic Ward, the three Hex skills |

Open points, to ask the user through the question dialog when the task starts:

| Point | Proposal |
| --- | --- |
| How the user says that a skill is active | one checkbox per skill, unticked at first, kept by the browser, like Holy Shield of Smite |
| Where the checkboxes are | beside the choice of the auras, under the statistics |
| What they change | every value they touch: life, mana, stamina, defense, attack rating, damage, resistances and selected skills, not the advanced statistics alone |
| Skills that the character has only from its items (Battle Orders of Call to Arms) | they count, at the level that the items give |
| Skills that exclude each other (Quickness and Fade, the three armors of the Sorceress) | ticking one unticks the other |
| Mercenary | the ones that act on the party (Shout, Battle Orders, Battle Command) count for it too |
| Holy Shield of Smite | the checkbox that exists becomes one of these |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open points of the description are asked to the user before development
- [x] #2 The user says which skills with a duration are active, and the browser keeps the choice
- [x] #3 Each value they change shows it, and its detail names the skill and its level
- [x] #4 business-rules.md gives the rule of each skill and its source
- [x] #5 The values are compared with captures of the game, or marked to check
- [x] #6 Each tab lists in Other auras only the auras that change a value of its sheet
- [x] #7 In Other auras, the level and the items of an aura are those of the weapon set shown
- [x] #8 The Character tab shows the damage around the character of an aura given by an item, with the masteries and the percents of the items in its detail
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
- [x] #6 The guide pictures that show a card or a row of a character (new design of TASK-236) are retaken with those of the sheet, then the PDF: characters, new-version, archive, move-to, restore-backup and every picture with the list beside a sheet
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | Table of the skills from the game data, domain: available skills, choice, exclusions, bonuses, rules | `9a8a4a6a`..`114e22e6` / `6b4a2045` | GATES OK, 4004 passed, 0 failed, 2 ignored | done |
| 2 | 1b | rust-developer | Domain: level of the set that gives the skill, tenths of a second for Venom, lines of speed (Frenzy, Quickness, Blaze) | `9c51c2af`..`4405efce` / `48a7a9ac` | GATES OK, 4017 passed, 0 failed, 2 ignored | done |
| 3 | 2 | rust-developer | Speeds of the auras, cost of the scan, API: parameter, list of the skills, contract, golden files | `6d4b33aa`..`e15fdbb9` / `8492fb2b` | GATES OK, 4028 passed, 0 failed, 2 ignored | done |
| 4 | 3 | frontend-developer | Checkboxes under the statistics, kept by the browser, details | `5b826481`..`093e6556` / `4b49edb0` | front 4529 passed; Rust GATES OK, 4048 passed, 2 ignored | done |
| 4 | 3b | rust-developer | Removal of the parameters `shape` and `holyShield`, level of the skill of a button with Battle Command | `e24d69a0`..`3e6a883d` / `4b49edb0` | front 4529 passed; Rust GATES OK, 4048 passed, 2 ignored | done |
| 4 | 3c | frontend-developer | Level that counts on the cards, the reset link unticks the active skills | `56a9c0da`, `1064f6a2` / `4b49edb0` | front 4529 passed; Rust GATES OK, 4048 passed, 2 ignored | done |
| 5 | 3d | rust-developer, frontend-developer | Other auras: each tab lists only the auras that have an effect there | `897c412b`, `2c75fc4e`..`ece35e75` / `4b49edb0` | front 4529 passed; Rust GATES OK, 4048 passed, 2 ignored | done |
| 6 | 3e | rust-developer, frontend-developer | Damage around the character of an aura given by an item (Holy Shock of Dream), as a card of the block Skills | `1fb21f4c`, `c5a0e8bc` / `4b49edb0` | front 4529 passed; Rust GATES OK, 4048 passed, 2 ignored | done |
| 6 | 3f | rust-developer | The percent of the element counts twice for the damage that Holy Shock adds to the attacks (capture of Azula) | `7b6a0bde`, `3a9009cc` / `4b49edb0` | front 4529 passed; Rust GATES OK, 4048 passed, 2 ignored | done |
| 6 | 3g | rust-developer | Measure and optimisation of the scan | `07c4a8e6`..`1f3ead50` / `4b49edb0` | front 4529 passed; Rust GATES OK, 4048 passed, 2 ignored | done |
| 6 | 3h | rust-developer, frontend-developer | The percent of the element counts twice for Enchant too; red damage with Enchant active (second capture of Azula) | `dd81814a`, `708fe1b8` / `4b49edb0` | front 4529 passed; Rust GATES OK, 4048 passed, 2 ignored | done |
| 7 | 4 | orchestrator, doc-reviewer | Documents, guide, PDF, Groma, merge | `791fe0f8`..`b1c8abe7` / `4b49edb0` | front 4529 passed; Rust GATES OK, 4048 passed, 2 ignored | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | One checkbox per skill the character has, under the statistics beside Other auras, unticked at first, kept by the browser. Ticking a skill unticks the ones the game excludes | user |
| 2026-12-28 | The skills with charges count too, at their maximum charge: Frenzy, Feral Rage, Maul, Concentrate, Berserk | user |
| 2026-12-28 | The level is that of the weapon set that gives the skill (Call to Arms in the other set). For a skill of the character, it is that of the set that gives the highest level. It replaces the level of the set shown, decided earlier the same day | user |
| 2026-12-28 | Shout, Battle Orders and Battle Command also change the values of the mercenary | user |
| 2026-12-28 | This task and TASK-231 start together as soon as TASK-219 is merged | user |
| 2026-12-28 | The length of the poison of Venom is shown in tenths of a second (0.4 s) | user |
| 2026-12-28 | Frenzy, Quickness and Blaze are in the list, with new lines for the attack speed and the run / walk speed given by the active skills | user |
| 2026-12-28 | Feral Rage counts its charges: 52 % of life stolen at level 20, not the 88 % of its description. To check in the game | orchestrator |
| 2026-12-28 | The three hexes and Cloak of Shadows are in the list: they also give a bonus to the one who casts them | developer, accepted by the orchestrator |
| 2026-12-29 | The auras active on the sheet count in the lines of speed too (Fanaticism, Vigor…) | user |
| 2026-12-29 | Frenzy is in the list only with a melee weapon in each hand in the set shown | user |
| 2026-12-29 | A single line of run / walk speed: Increased Speed is one of its sources | orchestrator |
| 2026-12-29 | The scan may cost at most 5 % more than before the task (measured 20 % more after increment 1b) | orchestrator |
| 2026-12-29 | The look of the block Active skills is approved on pictures | user |
| 2026-12-29 | The link "Back to the skills of the game" of the Character tab also unticks the active skills | user |
| 2026-12-29 | The link of the Mercenary tab unticks nothing | orchestrator |
| 2026-12-29 | The card of a selected skill shows the level that its values count, Battle Command included. The menus and the Skills tab keep the level without it | orchestrator |
| 2026-12-29 | The parameters `shape` and `holyShield` leave the API. The fields of the answer stay: the cards read them | orchestrator |
| 2026-12-29 | The Mercenary tab does not list an aura that has no effect on the mercenary (Holy Shock of Azula, from Dream). Same for every aura without an effect | user |
| 2026-12-29 | The Character tab follows the same rule (Holy Freeze of the mercenary). An aura that only gives mana, stamina or speed is not listed for the mercenary, whose sheet shows none of them. The choice stays common to both tabs | orchestrator |
| 2026-12-29 | This correction is made in this task: it touches the same files | orchestrator |
| 2026-12-29 | In Other auras, an aura shows only the level of the weapon set shown, with the mention of that set | user |
| 2026-12-29 | Its items are those that count with the weapon set shown. An aura that this set does not have is not listed, and keeps its ticked state | orchestrator |
| 2026-12-29 | The Character tab shows the damage that an aura given by an item deals around the character, masteries and percents of the items included | user |
| 2026-12-29 | This damage is a third card "Aura" of the block Skills, after Left and Right | user |
| 2026-12-29 | This addition is made in this task, before its merge | user |
| 2026-12-29 | The card is there only for an aura ticked in Other auras. The auras of the items of the mercenary have no such card | orchestrator |
| 2026-12-29 | The percent of the element counts twice for the damage that Holy Shock adds to the attacks. Capture of the user: Azula, Throw 580-48K; the application gave 576-3087, the corrected rule gives 580-47918 | game |
| 2026-12-29 | Sanctuary given by an item changes no other value of the sheet: its card is always shown, without a checkbox | user |
| 2026-12-29 | The scan is optimised before the merge | user |
| 2026-12-29 | The names of the weapon sets I and II are corrected in a task of their own, after this one | user |
| 2026-12-29 | The percent of the element counts twice for Enchant. Capture of the user: Azula, Enchant 9 (54-79 in its tooltip), Throw 580 becomes 673. Counted once: 634 | game |
| 2026-12-29 | With Enchant active, the damage is red although a poison damage counts. Without it, it is green | game |
| 2026-12-29 | The rules and the table of the states are a new component of Groma. The other new files join existing ones. The duplicate of the three tables of the game is accepted | user |
| 2026-12-29 | The filter that no mutation can test stays written as a closure | user |
| 2026-12-29 | The 40 pictures of the guide are kept in the better quality, the PDF weighs 33 MB | user |

Scan of the 14 reference characters, in ms:

| Build | Cold | Warm |
| --- | --- | --- |
| before the task | 144 | 91 |
| before the optimisation | 161 | 108 |
| after | 95 | 42 |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The user ticks the skills with a duration that are active on a character. Every value that they change counts them, for the character and, for Shout, Battle Orders and Battle Command, for its mercenary.

- Other auras: each tab lists only the auras that have an effect there, with the level and the items of the weapon set shown.
- The aura of an item that hurts around the character (Holy Shock of Dream) has a card with its damage.
- The percent of an element counts twice for Holy Shock, Holy Fire, Holy Freeze, Enchant and Venom. Captures of Azula confirm Holy Shock and Enchant.
- The scan is faster than before the task: 95 ms instead of 144 cold, 42 instead of 91 warm.
- The cards show the level that their values count.
- User guide, its 40 pictures and its PDF are up to date, the new cards of TASK-236 included.

Runners on the merged result: front end 4529 passed; Rust GATES OK, 4048 passed, 2 ignored. Groma: 32 findings, all accepted.

Merged into main by 4b49edb0 (b468ef77 only held the first increments). Ships in release 1.10. What is left to check in the game is in TASK-233.
<!-- SECTION:FINAL_SUMMARY:END -->
