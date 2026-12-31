---
id: TASK-108
title: Readability and journey review of the Transfer tab
status: Done
assignee: []
created_date: '2026-12-21T11:28:39Z'
updated_date: '2026-12-21T17:57:02Z'
labels:
  - frontend
milestone: m-11
dependencies:
  - TASK-105
type: enhancement
ordinal: 116000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review of the Characters tab (TASK-34) was a trial of its format, kept by the user on 2026-12-21: a static mockup of the tab in the graphic base of TASK-104, numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. The user asked for the same review of every other tab, one tab at a time, once the Characters tab is done (TASK-105). This task is the review of the Transfer tab.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A static mockup of the Transfer tab in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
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
| 1, 9 | The grids start at the bottom of the screen; at 1100 px each half scrolls sideways | Buffer and favourites in a side column, the two owners over the full height |
| 2 | The message of a refused drop is far from the drop | At the top of the window of the owner that refused, the grid named |
| 3 | No free-space figure in the tab | The lines of free cells and of room left under each owner. Nothing more during a drag |
| 4 | Six owner controls, the owner shown hard to find | The window title names the owner and opens one list |
| 5 | The owners are not remembered | Both remembered per game mode |
| 6, 11 | The selection bar appears and pushes the page; the sub-tabs are not aligned | One fixed strip: sub-tabs, help, selection bar always in place |
| 7 | A picked item looks like a unique | Outline kept, with a tick and a lit background |
| 8 | The card column takes 386 px and has no link with its item | Floating card next to the hovered item, the item outlined in blue |
| 10 | The help is one long sentence; the buffer does not say what it is | One short line in the buffer window, the drop hint always visible |
| 12 | No way back after a move | A study first: TASK-120 |
| 13 | Move to ignores the owner shown opposite | A second button in the selection bar, to that owner (the preselection in the window is not kept) |
| 14 | A shared stash stacks all its tabs | A row of tabs, one grid shown, free cells per tab |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The decisions become one task, TASK-119, as chosen for the Items tab, plus the study TASK-120 | orchestrator, after the user's choices |

Definition of Done: items 1 to 4 do not apply, the review changed no file of the repository (mockup outside git, in C:\Users\Alexandre\AppData\Local\Temp\t108-mockup).

The mockup is kept in the repository: doc/design/transfer-tab-mockup (README, pages, screenshots, build scripts, fonts shared with characters-tab-mockup). The folder of the Windows temporary directory named above is no longer the reference.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review of the Transfer tab done: a static mockup in the graphic base of mockup E (1440 px and 1100 px, outside git) and 14 findings, decided by the user. The decisions kept are TASK-119 (Transfer tab laid out as in its mockup) and the study TASK-120 (undo of a move). No file of the repository changed, so there is no merge commit; the follow-up tasks are planned for release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
