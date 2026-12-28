---
id: TASK-220
title: >-
  Character sheet: two selected skills, with the attack rating and the damage of
  the selected skill
status: Done
assignee:
  - '@claude'
created_date: '2026-12-27T19:45:03Z'
updated_date: '2026-12-28T18:09:25Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-15
dependencies: []
type: feature
ordinal: 228000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-27): on the character sheet, the user selects two skills or auras, as the game does with its two skill buttons, and the sheet gives the attack rating and the damage for the selected skill. For a Paladin, one selection holds at most one aura. The first step proposes several changes of the interface to reach this, as mockups, and the user chooses. Open points, to ask when the task is launched: whether the two selections are the left and the right skill of the game or any two skills; whether the choice of the active aura of TASK-27 becomes one of these two selections; which skills are computed first (the game shows a damage and an attack rating per skill: Zeal, Berserk, Flame Wave…); whether the selection is kept between two visits; whether a mercenary is concerned; how each skill is checked against a capture of the game.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Several mockups of the interface are shown to the user, who chooses one before any code
- [x] #2 The user selects two skills or auras on the character sheet; a Paladin has at most one aura per selection
- [x] #3 The sheet shows the attack rating and the damage of the selected skill
- [x] #4 business-rules.md gives the rule of each skill and its source
- [x] #5 The two skills shown at first are those of the save, for each weapon set, and a change is kept by the browser
- [x] #6 The mercenary has its own skills to select, with their attack rating and their damage
- [x] #7 Each skill without a capture of the game is marked to check in business-rules.md, and TASK-233 lists the captures to take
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
Branch `feature/selected-skills`, worktrees `wt/skills-*`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | orchestrator | Mockups, variant B chosen; `doc/design/selected-skills-mockup/` | on the branch | no code | done |
| 1 | 1 | rust-developer | `d2r-save`: the four skill buttons of the header (left and right, weapon sets I and II), every version read | `3edcb9a0` / `5b3a463a` | verify without mutants green, 3731 tests | done |
| 1 | 2 | rust-developer | `d2r-core`: `skilldesc.txt` gives the formula of the damage (`descdam`) and of the attack rating (`descatt`) of each skill; the formula reader learns the words these columns use | `713f3662` / `382438ba` | verify without mutants green, 3729 tests | done |
| 1 | 2b | rust-developer | `d2r-core`: `missiles.txt` of both kinds of game embedded, damage of a missile by level | `735b067d` / `fd05fc94` | verify without mutants green, 3742 tests | done |
| 2 | 3 | rust-developer | Weapon skills: attack rating and damage, `descdam` 7, 1, 19, 13, 14, 26 | `ba6243ec` / `c8943ae0` | verify without mutants green, 3767 tests | done |
| 2 | 3b | rust-developer | Shield and kick skills: `descdam` 10, 15, 16 (Smite, Dragon Talon, Dragon Flight, Dragon Tail) | `97bbd5a1` / `707e0680` | joined: verify without mutants green, 3853 tests | done |
| 2 | 4 | rust-developer | Direct spells and elemental arrows: `descdam` 5 and 12, with synergies and masteries | `a5490afb` / `f8e373e9` | checked with 4b | done |
| 2 | 4b | rust-developer | Weapon skills and spells joined in one entry point; skills that use both (Fire Arrow, Power Strike, Fire Claws...) | `7b7e5712` / `f8e373e9` | verify without mutants green, 3799 tests | done |
| 2 | 5a | rust-developer | `d2r-core`: skills each button can take, own aura for each weapon set, shape of the druid | `8564da46`, `0c8c96d8` / `707e0680` | joined: verify without mutants green, 3853 tests | done |
| 2 | 5b | rust-developer | API: usable skills, selected pair, shape of the druid, Holy Shield as a choice, values of each; `openapi.yaml`, golden files | `b43e827b`, `def0fa46` / `be7c6167` | verify without mutants green, 3869 tests | done |
| 2 | 5c | rust-developer | Save of Anjali (assassin) added to the reference saves, golden files, test of the kicks | `c5d4c404` / `608c4bb7` | verify without mutants green, 3856 tests | done |
| 3 | 6 | frontend-developer | Skills block, menu, choice kept by the browser, way back to the skills of the game; radio buttons of the own aura removed. In two steps: 6a data and choices, 6b block and menu | 6a `ef80267e`, 6b `323b1736` / `f6c8ce40` | coverage and build green, 4393 tests | done |
| 3 | 7 | rust-developer | Damage over time and by second: `descdam` 8, 9, 23, 27 | `078be5cf` / `707e0680` | joined: verify without mutants green, 3853 tests | done |
| 3 | 8 | rust-developer | Mixed and own formulas: `descdam` 6, 11, 17, 18, 20, 21, 22, 24, 28 | `5a174c57` / `66059aae` | verify without mutants green, 3862 tests | done |
| 3 | 9 | rust-developer | Auras with damage: `descdam` 25 (captures of Clood) | `48de3c38`, `689eaddd` / `66059aae` | with 8 and the API: verify without mutants green, 3885 tests | done |
| 4 | 10 | rust-developer, frontend-developer | Mercenary: own skills of each act. 10a calculation and API, 10b block of the Mercenary tab | 10a `4eb20d57` / `95f7d365`, 10b `c403ad4c` / `f79cc9b9` | 10a: 3911 tests; 10b: coverage and build green, 4407 tests | done |
| 5 | 11 | orchestrator, user | Captures of the game per family | | moved to TASK-233 (user, 2026-12-28) | moved |
| 5 | 10c | rust-developer | Shock Wave asks for the shape of the bear | `317acf33` / `e776b26a` | 3913 tests pass, coverage gate red: one line and one branch of `shapes.rs` | sent back, see 10d |
| 5 | 10d | rust-developer | Missing case in a test of `shapes.rs`, shared reader `one_of` for `shape` and `dated`, a test counted twice | `61e055c5`, `71fb43f0`, `b0be8008` / `ed4e6b64` | verify without mutants green, 3913 tests | done |
| 5 | 12 | orchestrator, doc-reviewer | Documents, user guide, screenshots, PDF, Groma, merge | `28b07f8a`, `b74e57c9`, `f8c91fc5`, `ed4e6b64` / `ce1498b5` | front end 4407 tests, coverage 100 %, build green; Rust GATES OK | done |

| Formulas of the damage (`descdam`) | Skills of a class, passive ones left out |
| --- | --- |
| none | 91 (curses, most summons, war cries, most auras) |
| 5 | 55 |
| 7 | 17 |
| the 25 others | 1 to 5 each |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Game reference for the damage of a selected skill (user's captures, 2026-12-27, Clood, paladin level 91, bare hands, out of town). The character screen of the game shows a second line named after the aura, the damage of the aura itself: Holy Freeze (level 3) 4-10, Holy Shock (level 22) 1-604, Holy Fire (level 3) 4-24. The first line, Attack Damage, was 22-33, 3-1824 and 31-82, equal to the application. The user said this second line belongs to this task.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The two selections are the left and right skill buttons of the game, one pair per weapon set, read in the save. The user can change them on the sheet; the browser keeps the change, and a control goes back to the skills of the game | user |
| 2026-12-28 | An aura chosen as a skill is the active aura: the selection replaces the radio buttons "Active aura of the character" of TASK-27. The boxes of the auras of the items and of the mercenary stay | user |
| 2026-12-28 | Scope: every skill of every class, not only those of the characters of the user | user |
| 2026-12-28 | The mercenary is concerned: its own skills (Jab of act 2, and those of the other acts), besides its aura | user |

| Finding (2026-12-28) | Detail |
| --- | --- |
| The save holds the four buttons | In the eight reference saves read (version 105), four 32-bit words from byte 104: left and right of weapon set I, left and right of weapon set II. Picsou: Berserk / Battle Command; Ilda: Chain Lightning / Telekinesis. The other versions (97 to 99) are to check |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | Mockup B: a Skills block under the equipment, one card per skill | user |
| 2026-12-28 | The menu offers the active skills of level 1 or more, items included; no passive skill | user |
| 2026-12-28 | Delivery by family of formula. A skill without a capture of the game is delivered and marked to check in business-rules.md | user |
| 2026-12-28 | The families are the formulas `descdam` of skilldesc.txt, which the character screen of the game reads | orchestrator |

| Open point | Detail |
| --- | --- |
| missiles.txt | Not in the repository. Some formulas read a missile (`descmissile1`, `m1en`): Fire Ball, Fire Wall, Fist of the Heavens, Flame Wave... The file is to add before increments 4, 7 and 8 |
| Meaning of each `descdam` | The number names a function of the game, not described by the tables. Each one is deduced, then checked with a capture |

| Date | Finding or decision | By |
| --- | --- | --- |
| 2026-12-28 | The user allows the extraction of the game tables, from a copy of the archives in another folder | user |
| 2026-12-28 | missiles.txt taken from build 3.4.95032 with CascLib (commit 52f2edc), read from the copy: Reign of the Warlock 231770 bytes, 742 rows; Expansion 218529 bytes, 736 rows. This closes the open point missiles.txt | orchestrator |
| 2026-12-28 | skills.txt, skilldesc.txt and hireling.txt of the repository equal those of the game on every cell, in both sets | orchestrator |
| 2026-12-28 | Every missile named by descmissile1 to 3 exists in missiles.txt (24 names in Reign of the Warlock, 17 in the Expansion) | orchestrator |
| 2026-12-28 | skillcalc.txt and misscalc.txt of the game give the meaning of each code of the formulas (m1en, ln12, edns...). They do not give the meaning of the descdam numbers | orchestrator |

| Point to check in the game (2026-12-28) | Detail |
| --- | --- |
| Order of the weapon sets | Baltazar: set I must show Blessed Hammer / Concentration, set II Attack / Attack |
| Rounding of dm12 | Natural Resistance level 2: 21 with two divisions (the application), 22 with the single division skillcalc.txt describes |
| enms and exms | skillcalc.txt says they include the elemental mastery, the reader does not add it. To settle before increment 4 |

| Value to check in the game (reference saves) | Attack rating | Damage |
| --- | --- | --- |
| Picsou, set I, Berserk 25 | 6195 / 6195 | 807-933 and 402-503 |
| Picsou, set II, Berserk 27 | 5711 / 5711 | 157-318 for each weapon |
| Valhara, set I, Strafe 29 | 12939 | 1400-9613 |
| Valhara, set II, Strafe 26 | 12452 | 438-1818 |
| Qarom, set I, bare hands, Zeal 23 | 3580 | 21-71 |
| Ilda, set I, Chain Lightning 28 | none | 15-6314 |
| Ilda, set II, Chain Lightning 22 | none | 13-4050 |
| Baltazar, no aura, Blessed Hammer 25 | none | 1709-1735 |
| Baltazar, Concentration active, Blessed Hammer 25 | none | 4658-4730 |
| Clood, Fist of the Heavens 22 | none | 1836-1956 |

| Left without a value | Reason |
| --- | --- |
| Damage of Multiple Shot, Blade Sentinel, Blade Shield | 96/128 of the weapon: what the share applies to is not known |
| Hunger | its 75 % penalty is not understood |
| Enhanced Entropy | no damage in the tables |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | Fire Claws: the user chooses the shape, werewolf or werebear, on the card of the skill; the browser keeps it | user |
| 2026-12-28 | No partial damage is shown: a value is complete or absent | orchestrator |
| 2026-12-28 | The own aura counts for the weapon set whose button holds it. By default it is the aura of the save, so the column With skills changes for a paladin | orchestrator, from the decision of the user on the auras |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | Smite: a checkbox Holy Shield on the card of the skill, kept by the browser. The save does not say whether Holy Shield is active | user |
| 2026-12-28 | A copy of the save of Anjali (assassin) joins the versioned reference saves, to test the kicks on a real character | user |
| 2026-12-28 | An aura that an item gives as a skill counts as the own aura, without an invested point. What the game does is to check | orchestrator |

| Value to check in the game (2026-12-28) | Attack rating | Damage |
| --- | --- | --- |
| Qarom, set II, Smite 6, with / without Holy Shield 11 | none | 125-394 / 34-293 |
| Anjali, set I, Dragon Talon 17 | 5208 | 12-31 |
| Anjali, set I, Dragon Tail 15 | 2527 | 35-96, and 28-77 fire |
| Anjali, set II, Dragon Talon 13 | 4136 | 11-28 |
| Anjali, set II, Dragon Tail 11 | 2068 | 24-66, and 17-47 fire |
| Eikar, set I, Flame Wave 29 | none | 1085-1450 per second, 2772-3101 at once |
| Eikar, set II, Flame Wave 26 | none | 890-1190 per second, 2373-2660 at once |

Correction (2026-12-28), Dragon Tail of Anjali: 35-96 (set I) and 24-66 (set II) are the totals. The fire part, 28-77 and 17-47, is included in them.

| Choice of increment 8 (2026-12-28), to check in the game | Detail | By |
| --- | --- | --- |
| Charged Strike, Lightning Strike | damage of the weapon, and the lightning apart. The game may show the lightning alone | developer, accepted by the orchestrator |
| Fists of Fire, Claws of Thunder, Blades of Ice | physical damage of each claw only, the elements of the items left out | developer, accepted by the orchestrator |
| Blade Fury, Echoing Strike | attack rating only: the share of the weapon is not understood | developer, accepted by the orchestrator |
| Thorns, Lightning Bolt | no value: the tables do not settle the formula | developer, accepted by the orchestrator |

| Value to check in the game (no aura) | Attack rating | Damage |
| --- | --- | --- |
| Clood, bare hands, Vengeance 3 | 798 | 4-13 |
| Anjali, set I, Fists of Fire | 4327 for each claw | 178-377 and 181-386 |
| Anjali, set I, Claws of Thunder | 4634 for each claw | 178-377 and 181-386 |
| Anjali, set I, Blades of Ice | 4557 for each claw | 178-377 and 181-386 |
| Anjali, set I, Royal Strike | 4327 | 198-454 and 201-463 |
| Anjali, set II, Royal Strike | 3178 | 18-66 |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-28 | The three captures of the auras of Clood are reproduced: Holy Freeze 3 4-10, Holy Shock 22 1-604, Holy Fire 3 4-24. For Holy Fire, the real save has 7 points in Resist Fire, the reference copy 6 (4-22) | orchestrator |
| 2026-12-28 | Sanctuary: same rule, no capture. Clood level 3: 17-50, to check in the game | developer, accepted by the orchestrator |
| 2026-12-28 | One shape and one Holy Shield for both buttons and both weapon sets. Holy Shield is unticked at first | developer, accepted by the orchestrator |
| 2026-12-28 | A skill of the save that can no longer be used gives Attack | developer, accepted by the orchestrator |

| Changed behaviour | Before | After |
| --- | --- | --- |
| Own aura of Baltazar, set I | none by default, chosen with a radio button | Concentration, from the right button |
| Damage of the mercenary of Baltazar, set I | 184-208 without the own aura | 391-443 |

| Date | Decision (mercenary) | By |
| --- | --- | --- |
| 2026-12-28 | The skill shown first is the first one of hireling.txt that deals damage, whatever the weapon | orchestrator |
| 2026-12-28 | Jab is accepted with every weapon of the act 2 mercenary, polearms included. The table asks for a spear: to check | developer, accepted by the orchestrator |
| 2026-12-28 | No synergy for a mercenary. No damage when its items give a percent of the element of the skill. To check | developer, accepted by the orchestrator |

| Mercenary of (weapon set I), to check in the game | Attack rating of Jab | Damage without aura | Damage with the auras |
| --- | --- | --- | --- |
| Anjali | 8664 | 257-285 | 382-415 |
| Baltazar | 7182 | 214-243 | 339-373 |
| Clood | 7860 | 228-256 | 353-386 |
| Eikar | 8254 | 242-271 | 367-401 |
| Ilda | 13996 | 703-3690 | the same |
| Lydia | 8254 | 242-271 | 392-438 |
| Picsou | 6717 | 1005-4747 | 1130-4877 |
| Qarom | 6646 | 188-215 | 294-336 |
| Valhara | 15211 | 480-1123 | 1163-2461 |

The game shows the normal attack of a mercenary, not the one of its skill: the comparison is limited. No reference save has a mercenary of acts 1, 3 or 5.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The criterion that asked for a capture of each skill is replaced: the captures are TASK-233 | user |
| 2026-12-28 | Groma: two new components (Selected skills, Selected skills block), the other files join existing ones | user |
| 2026-12-28 | Groma finding on `shape` and `dated`: one shared function. The finding on the constructors of the API values is accepted | user |
| 2026-12-28 | Merge into `main` once the final check is green | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Character tab shows the skills of the two buttons of the game, for each weapon set, with their attack rating and their damage. The skills come from the save. The user can choose others, the browser keeps the choice, and a link gives those of the save back. The aura of the right button is the active aura. The Mercenary tab has the same block for the skills of the mercenary.

- Merge commit: ce1498b5. Release: 1.10.
- Checks: cargo xtask verify without mutants green (3913 tests), front end 4407 tests, coverage 100 %, build green. The mutations were not run on the whole backend.
- Groma: two new components, 31 findings, all accepted.
- Documents: functional-specification, business-rules, rules-implementation, api, openapi, data-model, architecture, frontend-character-sheet, ui-design-character-sheet, testing, development, new-class-or-skills, user guide with its screenshots and PDF, README.
- Limit: most values come from the tables of the game, without a capture. They are marked to check, and TASK-233 lists the captures. Some skills have no value: their reason is in business-rules.md.
<!-- SECTION:FINAL_SUMMARY:END -->
