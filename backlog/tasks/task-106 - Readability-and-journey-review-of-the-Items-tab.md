---
id: TASK-106
title: Readability and journey review of the Items tab
status: Done
assignee: []
created_date: '2026-12-21T11:28:18Z'
updated_date: '2026-12-21T17:57:01Z'
labels:
  - frontend
milestone: m-11
dependencies:
  - TASK-105
type: enhancement
ordinal: 114000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review of the Characters tab (TASK-34) was a trial of its format, kept by the user on 2026-12-21: a static mockup of the tab in the graphic base of TASK-104, numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. The user asked for the same review of every other tab, one tab at a time, once the Characters tab is done (TASK-105). This task is the review of the Items tab.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A static mockup of the Items tab in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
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
| 2026-12-21 | The review starts before TASK-105 and TASK-104 are done, in parallel with TASK-102: the mockup uses the style sheets of mockup E kept in doc/design/characters-tab-mockup/ | user |

Findings and decisions (user, 2026-12-21, through the question dialog):

| # | Today | Decision |
| --- | --- | --- |
| 1 | The owner column and the buttons do not line up from row to row | A fixed last column for the buttons, empty when a button does not apply |
| 2 | The copies of a group look the same in the list | Each copy shows the property lines that differ from the other copies |
| 3 | The open group and the copies box say the same thing twice | The box only when it lists copies the visible rows do not show; otherwise one line with the count |
| 4 | Owner and location of the chosen item are under its card | At the top of the card |
| 5 | The card column is empty until a click and costs the status icons under 1200 px | Floating card, no column |
| 6 | The status icons need a hover to be understood | Words after the number when the width allows it |
| 7 | Two favourite buttons side by side, one leaves the tab | Keep both, with a text label on hover and a different shape for the one that navigates (the single star button of the mockup is not kept) |
| 8 | The owner name is a link that does not look like one | Permanent thin underline |
| 9 | Facet values vanish while typing and the blocks move | Every value stays in place, dimmed with 0 (to check: feasible without a change of the API) |
| 10 | Active filters spread over the column, Reset filters at its bottom | A line of removable chips above the results, with Reset filters |
| 11 | The count gives items, the paging counts rows | Both counts, and a foot line always visible with the rows shown and Show more |
| 12 | Full export sits in the results toolbar but ignores the search | Moved to the bottom of the search window, its explanation written under it |
| 13 | Location names the filter of the saves and the place of an item | Rename the filter block (word to choose in TASK-117) |
| 14a | Opening a group selects its first copy | Opening a group selects nothing |
| 14b | An example button replaces the typed search; the syntax help is small and faint | Readable help only; the examples keep replacing the search |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The decisions become one task, TASK-117, which depends on TASK-104 | user |

Definition of Done: items 1 to 4 do not apply, the review changed no file of the repository (mockup outside git, in C:\Users\Alexandre\AppData\Local\Temp\t106-mockup).

The mockup is kept in the repository: doc/design/items-tab-mockup (README, pages, screenshots, build scripts, fonts shared with characters-tab-mockup). The folder of the Windows temporary directory named above is no longer the reference.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review of the Items tab done: a static mockup in the graphic base of mockup E (1440 px and 1100 px, outside git) and 14 findings, each decided by the user. The decisions kept are TASK-117 (Items tab laid out as in its mockup). No file of the repository changed, so there is no merge commit; TASK-117 is planned for release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
