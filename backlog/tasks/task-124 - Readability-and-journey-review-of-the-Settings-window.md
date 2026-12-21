---
id: TASK-124
title: Readability and journey review of the Settings window
status: Done
assignee: []
created_date: '2026-12-21T17:14:47Z'
updated_date: '2026-12-21T17:57:03Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
type: enhancement
ordinal: 132000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Same review as for the tabs (TASK-106 to TASK-110), asked by the user on 2026-12-21 for the screens outside the tabs: a static mockup of the Settings window in the graphic base of mockup E (doc/design/characters-tab-mockup/), numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. Started in parallel with the others, before TASK-104 is done. It covers the general settings, the data panel (export and import) and the log panel.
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

| # | Today | Decision |
| --- | --- | --- |
| 1, 2 | Unsaved changes are invisible and easy to lose; unsaved values can be replaced silently | A common foot that names the changed fields, a changed mark, a confirmation at closing, and a reload that replaces only the untouched fields |
| 3, 4, 6, 7 | Flat list with pale hints; the form does not fit 900 px; the log in two nested scrolls; Settings is both the title and the first tab | Titled groups on two columns, readable hints, a window that fills the height with one scroll, first tab named General |
| 5 | The saves folder hint names a WSL path; a folder imposed by an environment variable may ignore a change silently (supposed) | The WSL half is removed, and the imposed folder is checked in the task |
| 8, 9, 10 | An error is only a red word; the filter opens on Debug, not written; nothing says the log is limited to 200 events; the date repeats | Coloured edges and counts, filter on the level written with a link, the number of events said, one row per day, and a show more control up to the limit of the route. The counts are not buttons |
| 11, 14 | The Data tab is one paragraph and two equal buttons; no way to find the data folder | Three blocks: Export, Import, Where the files are |
| 12 | In the import window the warning is plain text and the choice is under the fold | Warning framed at the top, the question under it, the reason of the disabled button in the foot, the settings as a row, the file name |
| 13 | A collection row does not say whether it changes anything | A word on the rows that differ |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The decisions become one task, as chosen for the Items tab | orchestrator, after the user's choice for TASK-106 |
| 2026-12-21 | The mockup is kept in the repository under doc/design/, fonts shared with characters-tab-mockup | user |

Definition of Done: items 1 to 4 do not apply to the review itself (no code changed).

The mockup is kept in the repository: doc/design/settings-window-mockup (README, pages, screenshots, build scripts, fonts shared with characters-tab-mockup). The folder of the Windows temporary directory named above is no longer the reference.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review of the Settings window done: a static mockup of its three tabs and of the import window in the graphic base of mockup E, and 14 findings, decided by the user. The decisions kept are the task Settings window laid out as in its mockup. No code changed, so there is no merge commit; the follow-up task is planned for release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
