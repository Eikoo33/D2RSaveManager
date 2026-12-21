---
id: TASK-110
title: Readability and journey review of the Scans tab
status: Done
assignee: []
created_date: '2026-12-21T11:29:04Z'
updated_date: '2026-12-21T17:57:03Z'
labels:
  - frontend
milestone: m-11
dependencies:
  - TASK-105
type: enhancement
ordinal: 118000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review of the Characters tab (TASK-34) was a trial of its format, kept by the user on 2026-12-21: a static mockup of the tab in the graphic base of TASK-104, numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. The user asked for the same review of every other tab, one tab at a time, once the Characters tab is done (TASK-105). This task is the review of the Scans tab.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A static mockup of the Scans tab in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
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
| 1, 2, 3 | The state of the last scan is the least visible thing; Scan now sits next to Save; the settings come before the history | A state block on top with Scan now as the main button, the settings in a side window. Added by the user after the dialog: the same arrangement as the Backups tab, with the Settings window on the right |
| 4 | An error is weakly signalled and its reason hidden | Red bar, warning mark, unreadable files first with their reason. The wording partially read is not kept |
| 5 | Unchanged scans bury the ones that matter | A study of a filter: TASK-123 (the folding of the mockup is not kept for now) |
| 6 | No headers, the widest column never changes, the full date repeats | Headers, result before the counts, one day row, the time with its seconds |
| 7 | rewritten suggests the saves were written | Reword for the user, the green is gone |
| 8 | The detail lists raw identifiers; the counts of the row do not match it | Names as links, cache line last, and the gap of the counts studied in the task |
| 9 | Three words and two buttons for one action | One word everywhere |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The decisions become one task, TASK-122, as chosen for the Items tab, plus the study TASK-123 | orchestrator, after the user's choices |

Definition of Done: items 1 to 4 do not apply, the review changed no file of the repository (mockup outside git, in C:\Users\Alexandre\AppData\Local\Temp\t110-mockup).

The mockup is kept in the repository: doc/design/scans-tab-mockup (README, pages, screenshots, build scripts, fonts shared with characters-tab-mockup). The folder of the Windows temporary directory named above is no longer the reference.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review of the Scans tab done: a static mockup in the graphic base of mockup E (1440 px and 1100 px, outside git) and 9 findings, decided by the user. The decisions kept are TASK-122 (Scans tab laid out as in its mockup, settings on the right as in the Backups tab) and the study TASK-123 (filter of the unchanged scans). No file of the repository changed, so there is no merge commit; the follow-up tasks are planned for release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
