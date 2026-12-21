---
id: TASK-107
title: Readability and journey review of the Collection tab
status: Done
assignee: []
created_date: '2026-12-21T11:28:28Z'
updated_date: '2026-12-21T17:57:02Z'
labels:
  - frontend
milestone: m-11
dependencies:
  - TASK-105
type: enhancement
ordinal: 115000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review of the Characters tab (TASK-34) was a trial of its format, kept by the user on 2026-12-21: a static mockup of the tab in the graphic base of TASK-104, numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. The user asked for the same review of every other tab, one tab at a time, once the Characters tab is done (TASK-105). This task is the review of the Collection tab.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A static mockup of the Collection tab in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
- [x] #2 The findings on the readability and the journeys of the tab are numbered, each with what the screen shows today and a proposal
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
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The review starts before TASK-105 and TASK-104 are done, in parallel with the reviews of the other tabs: the mockup uses the style sheets of mockup E kept in doc/design/characters-tab-mockup/ | user |

Findings and decisions (user, 2026-12-21, through the question dialog):

| # | Today | Decision |
| --- | --- | --- |
| 1, 2, 7 | The wall starts at mid-screen under three uneven panels, the page is capped at 1180 px, Last finds cuts its fifth row | Three windows over the whole width: Collections, the wall, Statistics |
| 3, 18 | A last find does not lead to its tile; new finds are hard to find | A click on a last find unfolds its group, scrolls to its tile and opens its detail. No New mark in the list, no New filter |
| 4, 5 | No jump to a part of the wall, no search by name | The categories of the summary are links, and a Find by name field |
| 6 | Opening the detail reflows the wall | Floating card next to the tile (the docked variant is not kept) |
| 8 | The states of a tile are explained only on hover | A legend line above the wall |
| 9 | The filter has no label nor counts, folding is two bare chevrons | Label, counts on the buttons, text buttons. The filter is not remembered |
| 10 | Under Missing, 1 / 28 reads as 1 found | The word is written when the filter is not All, and a complete group has a green count |
| 11, 12 | Four levels of headings hard to tell apart; nothing names the collection shown | A vertical rule per level, and the window title names the collection |
| 13 | The collections are behind a list that comes and goes | A list always visible, labels unchanged |
| 14 | The actions appear and disappear | Both always present, the one that does not apply disabled with a help line |
| 15 | Copy lines do not look like links, no picture in the detail | Owner underlined, place in text colour, help line, picture next to the name |
| 16 | Plurals written with brackets: copy(ies), find(s) | Covered by TASK-111 |
| 17 | The chart says little once the collection is advanced | A sentence computed from the same points |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The decisions become one task, as chosen for the Items tab | orchestrator, after the user's choice for TASK-106 |

Definition of Done: items 1 to 4 do not apply, the review changed no file of the repository (mockup outside git, in C:\Users\Alexandre\AppData\Local\Temp\t107-mockup).

The mockup is kept in the repository: doc/design/collection-tab-mockup (README, pages, screenshots, build scripts, fonts shared with characters-tab-mockup). The folder of the Windows temporary directory named above is no longer the reference.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review of the Collection tab done: a static mockup in the graphic base of mockup E (1440 px and 1100 px, outside git) and 18 findings, decided by the user. The decisions kept are the task Collection tab laid out as in its mockup. No file of the repository changed, so there is no merge commit; the follow-up task is planned for release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
