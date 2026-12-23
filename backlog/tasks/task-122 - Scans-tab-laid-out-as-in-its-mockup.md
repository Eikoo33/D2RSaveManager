---
id: TASK-122
title: Scans tab laid out as in its mockup
status: In Progress
assignee: []
created_date: '2026-12-21T17:13:04Z'
updated_date: '2026-12-23T10:07:42Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
type: enhancement
ordinal: 130000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the Scans tab (TASK-110): 9 findings, decided by the user on 2026-12-21. Today the state of the last scan is two small lines in a corner and does not say how the scan went; Scan now sits next to Save; the settings come before the history; an error is weakly signalled and its reason hidden; the rows have no headers and repeat the same counts. This task applies the decisions kept, on the graphic base of TASK-104. Layout asked by the user: the same arrangement as the Backups tab (TASK-121), with the Settings window on the right (the mockup draws it on the left). Mockups (static pages and screenshots, outside git): doc/design/scans-tab-mockup (scans.html, scans.png, narrow/scans-1100.png, scans-detail.png, src/). Decisions: notes of TASK-110. Open points to ask at the start: the new texts (column headers, the words that replace rewritten, the single word of the action for the header button and its toast), in English and in French. To study in the task before any change: which characters and stashes the counts of a row cover, against the files listed in its detail. No change of a business rule nor of the API. The filter that hides the unchanged scans is not part of this task: it has its own study.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A state block opens the tab: date and trigger of the last scan, its outcome with the errors in red, the next automatic scan, and Scan now as the main button
- [ ] #2 The settings are in a window on the right, labels above the fields and hints under them, with Save alone; the arrangement is the one of the Backups tab
- [ ] #3 A row with an error has a red bar on its left and a warning mark before its count, and its detail lists the unreadable files first, one per line with the reason
- [ ] #4 The history has column headers, the result before the content counts, one row per day and the time with its seconds on each row
- [ ] #5 The row and the detail of a scan no longer say that saves were rewritten: the words say what the user can check, and the green is gone
- [ ] #6 In the detail, each name that can be opened is a link to its sheet, and the line of the cache comes last
- [ ] #7 The gap between the counts of a row and the files of its detail is explained in the task, and fixed or documented on the user's decision
- [ ] #8 The action has one name everywhere: the header button, the button of the tab, the toast and the user guide
- [ ] #9 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 groma scan and groma lint run after the merge and reported
- [ ] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |
<!-- SECTION:NOTES:END -->
