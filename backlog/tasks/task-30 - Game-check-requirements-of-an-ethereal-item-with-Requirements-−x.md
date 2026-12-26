---
id: TASK-30
title: 'Game check: requirements of an ethereal item with "Requirements −x%"'
status: Done
assignee: []
created_date: '2026-12-16T19:01:52Z'
updated_date: '2026-12-26T14:06:47Z'
labels:
  - game-data
milestone: m-12
dependencies: []
type: game-check
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-12). The application applies the requirement percent first, then the −10 of an ethereal item (ethereal Reaper's Toll: 104 / 79; the other order gives 107 / 81), a hypothesis taken from memory (TASK-4). Compare with an item shown by D2R.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The strength and dexterity the game shows for such an item are noted and compared with the application
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Checked in the game by the user on 2026-12-26, three ethereal items. The order of the application is right: the percent first, then 10 less. Breath of the Dying, War Pike (165 / 106, -20 %): game 122 / 75. The Redeemer, Mighty Scepter (125 / 65, -60 %): game 40 / 16 on a Sorceress, as the application. Dreadfang, Legend Sword (175 / 100, -33 %): game 104 / 55 on a Warlock, application 108 / 57. The 2 points of difference on a Warlock come from his passive skill Levitate (skills.txt of Reign of the Warlock: passive_mastery_item_req_percent = -1*min(ln78,50), 2 % per level, weapons only): the game shows the requirements of the one who looks. User decisions: the card keeps the requirements of the item alone, and Levitate is counted in TASK-27. Defect found: the percent of the Hel rune of a runeword is not applied (application 155 / 96 for the War Pike), a bug task of milestone 1.9. No code nor document changed by this check.
<!-- SECTION:FINAL_SUMMARY:END -->
