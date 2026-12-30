---
id: TASK-237
title: Weapon sets I and II follow the tabs of the game
status: Done
assignee: []
created_date: '2026-12-29T09:07:58Z'
updated_date: '2026-12-29T12:42:43Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-15
dependencies:
  - TASK-235
type: enhancement
ordinal: 245000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The application calls "weapon set I" the set that was in hand at the last save (slots 4 and 5), and "II" the other one (slots 11 and 12). When a character is saved on the tab II of the game, the two names are the wrong way round. The user saw it on Azula: her two Dream are on the tab I of the game, and the application shows them as set II.

On 2026-12-26 (TASK-29) the user chose to leave the names as they are. On 2026-12-29 the user asked that I and II always follow the tabs of the game, after a field of the save was found.

**The field.** The header of a `.d2s` holds a number at the byte 16, 4 bytes long. `read_character_section` reads it as "active weapon" and drops it.

| Character of the user, 2026-12-29 | Value |
| --- | --- |
| Azula, saved with her set II in hand, as the user says | 1 |
| Anjali, Clood, Eikard, Ella, Kara, Urdyl, Vara | 1, tab to check in the game |
| the other characters | 0 |

Only Azula confirms its meaning so far.

**What the names touch.** The list is to complete at the start:

- the sheet: equipment, statistics, auras, active skills, skills of the buttons;
- the labels of the location of an item, in the search and in the details;
- the item move to a weapon slot, which writes in the slots 4, 5, 11 and 12;
- the parameters `leftSkill1` to `rightSkill2` of the API, and the choices kept by the browser;
- the overlay (`feature/overlay`).

**Points to ask the user at the start.**

| Point | Proposal |
| --- | --- |
| Set shown when the sheet opens | the set in hand at the last save, with its real number |
| Choices of skills already kept by the browser | they follow the tab of the game after the change; an old choice may be on the wrong set once |
| Item move to a weapon slot | the user chooses the tab of the game; the file slot is worked out from the field |

**To check before the code.** The save also holds the skills of the two buttons for each weapon set. It is not known if their order follows the tabs or the set in hand.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The meaning of the field is checked in the game on a character saved on the tab I, then on the tab II
- [x] #2 The order of the skills of the buttons in the save is checked on the same two saves
- [x] #3 The points of the description are asked to the user before development
- [x] #4 Weapon sets I and II of the application are the tabs I and II of the game, whichever set was in hand at the last save
- [x] #5 A move to a weapon slot puts the item on the tab that the user chose, whichever set was in hand at the last save
- [x] #6 business-rules.md, api.md and the procedures that name the slots describe the new rule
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
| 1 | 1 | rust-developer | weapon sets by tab of the game: reading, write, warnings, `weaponSetInHand`, golden files, contract, documents | `87c72859`, `453789a5`, `d8c573a1`, `b8287297`, `3a32f825` / `682a2471` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 1 | 2 | frontend-developer | sheet and Transfer tab open on the set in hand, `hasSecondWeaponSet` removed, documents | `d4247c94`, `aa304bb8`, `95ce655e`, `ff86c985`, `a7314eb5` / `505995ab` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 2 | 3 | rust-developer | an item without a slot goes first to a hand of the set in hand | `953442b3`, `849a9229` / `771ccd17` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 2 | 4 | doc-reviewer | wording of the documents | `7e5226d1` / `0b10036b` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 3 | 5 | orchestrator | pictures and PDF of the guide, Groma, merge into `main` | | | in progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Meaning of the field, checked on 2026-12-29:

| Character | Field | Tab in hand in the game | By |
| --- | --- | --- | --- |
| Azula | 1 | II, at the last save (her two Dream are on the tab I) | the user |
| Anjali | 1 | II (capture, two Mosaic claws) | capture of the user |
| a character with 0 | 0 | to check | |

**Meaning of the field settled (2026-12-29).** This table replaces the previous one, and settles the acceptance criteria 1 and 2.

| Character | Field | Tab in hand at the save | Slots 4 and 5 | Slots 11 and 12 | First pair of skill buttons |
| --- | --- | --- | --- | --- | --- |
| Azula, save of 2026-12-28 | 1 | II | Lidless Wall | Warshrike, Dream (tab I) | not compared |
| Azula, save of 2026-12-29 10:08 | 0 | I | Warshrike, Dream (tab I) | Lidless Wall | Throw and Enchant, as the game shows on the tab I |
| Clood | 1 | II | empty | Herald of Zakarum (tab I) | the second pair, Fist of the Heavens and Holy Shield, is the one of the tab I |
| Anjali | 1 | II | two Mosaic | empty | Dragon Talon and Attack, as the game shows on the tab II |

- 0 is the tab I, 1 is the tab II.
- The slots 4 and 5 and the first pair of skill buttons are those of the set in hand. The two swap together.
- So with the field at 1, everything of the two sets is to swap: the hands and the buttons.

**Decisions**

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | The sheet opens on the set in hand at the last save, with its real number | user |
| 2026-12-29 | For a move to a hand, the user chooses the tab of the game | user |
| 2026-12-29 | Warnings of a move: the set aimed at for a hand, the set in hand at the last save for the other slots | user |
| 2026-12-29 | The skill choices kept by the browser are kept as they are, and follow their number | user |
| 2026-12-29 | `read_d2s` gives the slots and the buttons by tab, so that no reading path is missed. The slot of the file is worked out once, at the write | orchestrator |
| 2026-12-29 | The API speaks in tabs everywhere. A new field `weaponSetInHand` (1 or 2) gives the set in hand | orchestrator |
| 2026-12-29 | A value of the field other than 1 is read as the tab I | orchestrator |
| 2026-12-29 | The Transfer tab opens on the set in hand too, when it offers the choice | orchestrator |

**Decisions during the work (2026-12-29)**

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | A weapon of the tab II is named "(weapon set II)" everywhere | user |
| 2026-12-29 | The Transfer tab always offers the choice I / II | user |
| 2026-12-29 | `hasSecondWeaponSet` removed, no longer used | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Weapon sets I and II of the application are the two weapon tabs of the game, whichever set was in hand at the last save. The sheet and the Transfer tab open on the set in hand. An item moved to a weapon slot lands on the tab chosen.

Merged into `main` by `0d2e37d5`, shipped in release 1.10. Checks: backend GATES OK, 4093 tests passed; front end 4592 tests passed, coverage without a gap, build OK. Groma scanned and curated, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
