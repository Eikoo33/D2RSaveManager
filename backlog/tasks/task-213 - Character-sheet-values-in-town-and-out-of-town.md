---
id: TASK-213
title: 'Character sheet: values in town and out of town'
status: To Do
assignee: []
created_date: '2026-12-27T13:25:22Z'
labels:
  - frontend
  - backend
  - docs
milestone: m-13
dependencies:
  - TASK-27
type: feature
ordinal: 221000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The character sheet shows the values out of town, with the auras ticked in the choice of the auras. In town the game counts less: the own aura of a mercenary (Might, Blessed Aim...) does not act, and the auras of the mercenary do not reach the character. The user wants to see both: the values in town and the values out of town, without unticking the auras by hand.

Seen in game on 2026-12-27 (Valhara and her mercenary Ilzan): in town, Ilzan 842-1832 (Concentration of his weapon only) and Valhara 919-6302; out of town with Might engaged, Ilzan 1100-2338 and Valhara 1519-10K. An aura stays on its bearer in town.

Open points, to ask the user when the task is launched:
- how the choice is shown (a switch town / out of town, or both values side by side);
- which default (the application shows the out-of-town values today);
- whether the choice applies to the mercenary tab, the character tab, or both at once;
- what exactly the game drops in town beyond the auras of a mercenary: auras of the character on the mercenary, item auras of the character on herself (kept in the captures), to check in game.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sheet of a character can show the values the game shows in town
- [ ] #2 The sheet of a character can show the values the game shows out of town, with the chosen auras
- [ ] #3 In town, the own aura of the mercenary counts for nobody and the auras of the mercenary do not reach the character
- [ ] #4 In town, an aura carried by the character or by an item of the character still counts for its bearer
- [ ] #5 The values of Valhara and Ilzan measured in game on 2026-12-27, in town and out of town, are pinned by tests
- [ ] #6 The user guide explains the two views
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
