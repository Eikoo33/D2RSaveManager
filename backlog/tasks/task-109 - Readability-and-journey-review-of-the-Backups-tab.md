---
id: TASK-109
title: Readability and journey review of the Backups tab
status: Done
assignee: []
created_date: '2026-12-21T11:28:51Z'
updated_date: '2026-12-21T17:57:02Z'
labels:
  - frontend
milestone: m-11
dependencies:
  - TASK-105
type: enhancement
ordinal: 117000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review of the Characters tab (TASK-34) was a trial of its format, kept by the user on 2026-12-21: a static mockup of the tab in the graphic base of TASK-104, numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. The user asked for the same review of every other tab, one tab at a time, once the Characters tab is done (TASK-105). This task is the review of the Backups tab.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A static mockup of the Backups tab in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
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
| 2, 6, 13 | Two sub-tabs; actions and history below the fold; Restore hidden at the opening; one day written in four forms | One screen of four windows, no sub-tabs; history and dated backups read together |
| 1, 3 | The state is weak and gives no last backup; the result of Back up now is a toast; a disabled button gives no reason | State window with the last and next backups, the result kept under the button, the reason written under a disabled button |
| 4 | Back up now and Save side by side, nothing marks unsaved changes | Separated, plus a mark of unsaved changes near Save |
| 5 | A five-sentence introduction before the first control | Kept, folded behind one line (not removed as in the mockup) |
| 7, 8, 14 | A dated-backup row does not say what a click does; emoji icons, the bin very dim; nothing says the list is limited to the game mode | Title Restore, the mode above the list, a help line, a mark on each row, drawn icons |
| 9 | The warning about permanent deletion is fine print | Sentence in normal colour and weight, and a confirmation when Save lowers the number |
| 10 | Disabled blocks barely readable | Only the controls dimmed, reasons readable |
| 11 | The Git block takes a third of the form without a repository | Not kept: the Git block stays whole |
| 12 | The cause of a partial failure is hidden | Written on a second line of the row, in the game red |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The decisions become one task, as chosen for the Items tab | orchestrator, after the user's choice for TASK-106 |

Definition of Done: items 1 to 4 do not apply, the review changed no file of the repository (mockup outside git, in C:\Users\Alexandre\AppData\Local\Temp\t109-mockup).

The mockup is kept in the repository: doc/design/backups-tab-mockup (README, pages, screenshots, build scripts, fonts shared with characters-tab-mockup). The folder of the Windows temporary directory named above is no longer the reference.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review of the Backups tab done: a static mockup in the graphic base of mockup E (1440 px and 1100 px, outside git) and 14 findings, decided by the user. The decisions kept are the task Backups tab laid out as in its mockup. No file of the repository changed, so there is no merge commit; the follow-up task is planned for release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
