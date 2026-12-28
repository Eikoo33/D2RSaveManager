---
id: TASK-220
title: >-
  Character sheet: two selected skills, with the attack rating and the damage of
  the selected skill
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-27T19:45:03Z'
updated_date: '2026-12-28T12:01:04Z'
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
- [ ] #6 The two skills shown at first are those of the save, for each weapon set, and a change is kept by the browser
- [ ] #7 The mercenary has its own skills to select, with their attack rating and their damage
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

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The two selections are the left and right skill buttons of the game, one pair per weapon set, read in the save. The user can change them on the sheet; the browser keeps the change, and a control goes back to the skills of the game | user |
| 2026-12-28 | An aura chosen as a skill is the active aura: the selection replaces the radio buttons "Active aura of the character" of TASK-27. The boxes of the auras of the items and of the mercenary stay | user |
| 2026-12-28 | Scope: every skill of every class, not only those of the characters of the user | user |
| 2026-12-28 | The mercenary is concerned: its own skills (Jab of act 2, and those of the other acts), besides its aura | user |

| Finding (2026-12-28) | Detail |
| --- | --- |
| The save holds the four buttons | In the eight reference saves read (version 105), four 32-bit words from byte 104: left and right of weapon set I, left and right of weapon set II. Picsou: Berserk / Battle Command; Ilda: Chain Lightning / Telekinesis. The other versions (97 to 99) are to check |
<!-- SECTION:NOTES:END -->
