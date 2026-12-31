---
id: TASK-29
title: 'Game check: Eikar''s weapon set II'
status: Done
assignee: []
created_date: '2026-12-16T19:01:50Z'
updated_date: '2026-12-26T13:39:23Z'
labels:
  - game-data
milestone: m-12
dependencies: []
type: game-check
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Open point of the character statistics. Switch Eikar to weapon set II in the game and compare its Character screen with the application on the same set. Hypothesis: the save always keeps the weapons in hand in slots 4 and 5, and the game swaps them when the set changes. Already confirmed by Eikar's and Ilda's screenshots: Anya's scrolls, item_stamina_perlevel not counted, the mana percent on the base value, the ethereal requirement 91 − 10 = 81 (TASK-17).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Character screen of the game on weapon set II and the application agree, or the difference is reported to the user
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Check of 2026-12-26, with the user in the game and the application reading the same save:

| Step | Result |
|---|---|
| Eikar on tab II in the game, save of 2026-12-24 (weapons in slots 4 and 5, nothing in 11 and 12) | the 16 values the sheet computes for set II agree with the Character and Advanced Stats screens: strength 54, dexterity 27, vitality 485, energy 27, life 1843, mana 325, stamina 640, resistances in Hell -59 / 5 / -9 / -31, magic damage reduced 2, physical damage reduced 10%, gold 156%, magic find 111%, cast rate 60% |
| Save and exit on tab II, save read again | the two weapons moved to slots 11 and 12, slots 4 and 5 are empty; the values of the two sets swapped in the application |
| Not compared | damage, attack rating, defense and the other advanced lines: the sheet does not compute them |

Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | The labels stay as they are: set I of the application is the set in hand at the last save, not always the tab I of the game. The rule is written in business-rules.md, no code change | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hypothesis confirmed in the game: the save keeps the weapons in hand in slots 4 and 5, and the game swaps them with slots 11 and 12 when the weapon set changes. The 16 values of the sheet agree with the game on the same set. The rule is written in business-rules.md (section Which items are active), on main; no code change. Ships in release 1.9.
<!-- SECTION:FINAL_SUMMARY:END -->
