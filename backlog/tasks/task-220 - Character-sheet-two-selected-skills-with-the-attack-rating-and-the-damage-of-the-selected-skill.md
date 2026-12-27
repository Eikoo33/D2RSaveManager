---
id: TASK-220
title: >-
  Character sheet: two selected skills, with the attack rating and the damage of
  the selected skill
status: To Do
assignee: []
created_date: '2026-12-27T19:45:03Z'
updated_date: '2026-12-27T20:16:49Z'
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
- [ ] #1 Several mockups of the interface are shown to the user, who chooses one before any code
- [ ] #2 The user selects two skills or auras on the character sheet; a Paladin has at most one aura per selection
- [ ] #3 The sheet shows the attack rating and the damage of the selected skill
- [ ] #4 The values agree with a capture of the game for each skill delivered, on a reference save
- [ ] #5 business-rules.md gives the rule of each skill and its source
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
Game reference for the damage of a selected skill (user's captures, 2026-12-27, Clood, paladin level 91, bare hands, out of town). The character screen of the game shows a second line named after the aura, the damage of the aura itself: Holy Freeze (level 3) 4-10, Holy Shock (level 22) 1-604, Holy Fire (level 3) 4-24. The first line, Attack Damage, was 22-33, 3-1824 and 31-82, equal to the application. The user said this second line belongs to this task.
<!-- SECTION:NOTES:END -->
