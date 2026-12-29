---
id: TASK-236
title: 'Characters tab: a nicer card for each character'
status: Done
assignee: []
created_date: '2026-12-28T23:22:36Z'
updated_date: '2026-12-29T07:03:03Z'
labels:
  - frontend
  - docs
milestone: m-15
dependencies: []
type: enhancement
ordinal: 244000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request (2026-12-29), with a screenshot of the card of Azula (Sorceress, level 91, badges "RotW" and "33 objets", date): make the card of a character of the Characters tab prettier.

Today (`CharacterCard.vue`): a flat rectangle, a portrait of 44 px outlined in the colour of the class, the name in that colour, the class and the level, a row of badges, the date of the save. The card stayed plain while the windows and the blocks of the sheet got their textures (TASK-151, TASK-231).

What the new design must keep:

- the states: hover, ticked, dragged, hardcore banner, dead, mule and its free room, partial read, homonym folders, ladder;
- the checkbox on hover, the click that opens the sheet, the drag to a folder;
- the contrast of the names in the colour of the class (ui-design.md gives those of the Barbarian, the Assassin and the Sorceress);
- a readable list with many characters: the number of cards visible without scrolling is compared before and after.

Open points, to ask the user through the question dialog when the task starts, with mockups (two or three designs side by side, on the reference saves):

| Point | Proposal |
| --- | --- |
| Look of the card | the gold strip and the veil of the blocks of the sheet (TASK-231), or a frame of its own around the portrait |
| Portrait | larger, on the whole height of the card |
| Level | more visible than today, for example on the portrait |
| Badges | keep all, or lighten: "RotW" says nothing when every character of the mode shown has it |
| Date of the save | keep, or show it in a shorter form |
| Same look elsewhere | the rows of the narrow list (`CharacterRow`), or the cards alone |

No code before the user has chosen a design.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open points are asked to the user with mockups, before development
- [x] #2 The card of a character has the design chosen by the user
- [x] #3 Every state of the card stays visible: hover, ticked, dragged, hardcore, dead, mule and its free room, partial read, homonyms, ladder
- [x] #4 The ticking, the opening and the drag to a folder work as before
- [x] #5 The texts of the card keep a contrast of at least 4.5, or the user accepts the exception
- [x] #6 ui-design.md and frontend.md describe the new card
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | orchestrator | Mockups of three designs, then of the chosen one and of the row | | | done |
| 2 | 2 | frontend-developer | New card, new row (narrow list and restore window), documents | `1bc75770`..`25d3e896` / `d0dda86e` | green, 4465 passed, coverage without gap, build without warning | done |
| 2 | 2b | frontend-developer | Long names smaller, on one line; mockup kept in `doc/design/` | `21e85246`..`c6780646` / `d0dda86e` | same run | done |
| 3 | 3 | orchestrator, 3 doc-reviewer | Reviews of the documents, corrections, Groma, merge | `a003b70b`, `e6e153d1` / `d0dda86e` | same run, on `a90e94d9` | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | Design B: the portrait over the whole height of the card, melting into the metal, a bar in the colour of the class, the level on the portrait. Refused: A (gold strip of the blocks of the sheet), C (small window with an ornament band) | user |
| 2026-12-29 | The RotW badge leaves the card: the header already gives the game mode | user |
| 2026-12-29 | The number of items and the date of the save take a line each | user |
| 2026-12-29 | Cards at least 270 px wide and a smaller name, so that the longest names are not cut. Accepted on the corrected mockup | user |
| 2026-12-29 | The rows of the narrow list take the same style, on two lines: name, then class and level | user |
| 2026-12-29 | The rows of the restore window (Backups tab) take it too | user |
| 2026-12-29 | A name has 15 characters at most. From 12 characters on, it is written smaller to keep one line. It wraps only when it still does not fit, and is never cut | user |
| 2026-12-29 | The cards, the rows and the restore window are accepted on the pictures of the application | user |
| 2026-12-29 | The pictures and the PDF of the user guide are made once, with TASK-235, which changes the sheet too. The task is merged before them | user |
| 2026-12-29 | Groma: `characterName.ts` goes into the existing component `characters-view` | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The cards of the Characters tab have a new design: the portrait over the whole height, the level on it, a bar in the colour of the class, worn metal behind. The number of items and the date take a line each. The RotW badge is gone. The rows of the narrow list and of the restore window have the same style, on two lines. A name of 12 characters or more is written smaller and keeps one line.

Fully visible at 1440 x 900: 13 cards instead of 9, 8 rows instead of 10. Lowest contrast of a text: 4.65 (Warlock).

Merge: `d0dda86e`. Release 1.10. Runner: 4465 tests passed, coverage without gap, build without warning. Groma: 31 findings, all accepted.

Left to TASK-235, on the user's decision: the pictures and the PDF of the user guide.
<!-- SECTION:FINAL_SUMMARY:END -->
