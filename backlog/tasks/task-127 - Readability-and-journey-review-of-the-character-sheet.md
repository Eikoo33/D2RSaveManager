---
id: TASK-127
title: Readability and journey review of the character sheet
status: Done
assignee: []
created_date: '2026-12-21T17:14:58Z'
updated_date: '2026-12-21T17:57:04Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
type: enhancement
ordinal: 135000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Same review as for the tabs (TASK-106 to TASK-110), asked by the user on 2026-12-21 for the screens outside the tabs: a static mockup of the character sheet in the graphic base of mockup E (doc/design/characters-tab-mockup/), numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. Started in parallel with the others, before TASK-104 is done. It covers the sheet opened from the Characters tab: equipment, grids, skills, quests, and the sheet of a shared stash. To check first: what mockup E already settles for the sheet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A static mockup in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
- [x] #2 The findings on the readability and the journeys are numbered, each with what the screen shows today and a proposal
- [x] #3 The user decided each finding, and each decision is in the notes of this task
- [x] #4 The decisions kept are Backlog tasks of their own, with their acceptance criteria
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Findings and decisions (user, 2026-12-21, through the question dialog):

| # | Sub-tab | Today | Decision |
| --- | --- | --- | --- |
| 1, 2 | all | The tab bar takes two rows; the sub-tab is forgotten at each character | One row. The sub-tab is not remembered: a character opens on Overview |
| 3 | Skills, Quests, Mercenary | Mockup E removes the column that holds their summary and detail | A side window of fixed width in these sub-tabs, below at 1100 px. This completes TASK-105 |
| 4 | several | The weapon set is two unlabelled letters | A labelled control, at the same place on each sub-tab |
| 5, 7 | Overview | The marks of a tile are not explained; the title Horadric Cube breaks | A visible help line, the title on one line |
| 6 | Overview, Items, stash | Finding where an item sits takes two sub-tabs | A filter that dims the tiles of the grids, and the place written on the row |
| 8 | Character, Mercenary | The detail of a value is hover-only | Underlined value, pinned on click or focus, item names as links |
| 9, 10, 11 | Character | 62 (10) not explained; remaining points written twice; Other under the fold | Three columns, captions, one value for the remaining points |
| 12 | Mercenary | The skill is an icon, the auras come last | The name next to the icon, the auras at the top |
| 13, 14, 15 | Skills | Third tree under the fold; names hidden; two words to go back | Three trees side by side, names visible, composition in the side detail, the same word as in Quests |
| 16, 17 | Quests and Waypoints | Waypoints 1300 px down; what is left does not stand out | A switch, compact blocks, and (user's own addition) a legend that changes with the view shown, quests or waypoints |
| 18 | Items | Archive to is hidden in one sub-tab | User's own answer: the same place, but in the Overview sub-tab (no fixed foot, not in the header) |
| 19, 20 | shared stash | The grids push the list out, the filter seems dead, the header differs | Sub-tabs like a character and the same header; user's own addition: the column that chooses the shared stash is removed, since only one exists per game mode |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The decisions become one task, which depends on TASK-105 | orchestrator, after the user's choice for TASK-106 |
| 2026-12-21 | Reading of the user's words on the shared stash: the list column that offers the single stash disappears and the location opens the sheet directly; to confirm when the task starts | orchestrator |
| 2026-12-21 | The mockup is kept in the repository under doc/design/, fonts shared with characters-tab-mockup | user |

Definition of Done: items 1 to 4 do not apply to the review itself (no code changed).

The mockup is kept in the repository: doc/design/character-sheet-mockup (README, pages, screenshots, build scripts, fonts shared with characters-tab-mockup). The folder of the Windows temporary directory named above is no longer the reference.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review of the character sheet done: static mockups of every sub-tab and of the shared stash sheet in the graphic base of mockup E, and 20 findings, decided by the user. The decisions kept are the task Character sheet and shared stash sheet laid out as in their mockup. No code changed, so there is no merge commit; the follow-up task is planned for release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
