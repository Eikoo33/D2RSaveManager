---
id: TASK-130
title: Settings window laid out as in its mockup
status: To Do
assignee: []
created_date: '2026-12-21T17:32:11Z'
updated_date: '2026-12-22T15:55:54Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
type: enhancement
ordinal: 138000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the Settings window (TASK-124): 14 findings over its three tabs, decided by the user on 2026-12-21. Today unsaved changes are invisible and lost without a question; the form is one flat list with pale hints and does not fit a 900 px screen; the log shows about ten rows in two nested scrolls and an error is only a red word; the Data tab is one paragraph and two equal buttons; in the import window the warning is plain text and the question is under the fold. This task applies the decisions kept, on the graphic base of TASK-104. Mockups (static pages and screenshots): doc/design/settings-window-mockup (settings-general.html, settings-log.html, settings-data.html, settings-data-import.html and their PNG, narrow/, src/). Decisions: notes of TASK-124. Open points to ask at the start: the new texts (group titles, the foot of unsaved changes, the confirmation at closing, the lines of the log, the blocks of the Data tab, the words of the import window), in English and in French. To check first: what the settings route answers when an environment variable imposes the saves folder, and what the window can say of it. The frame of the dialog is shared with the About window (TASK-128). No change of a business rule nor of the API.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A foot common to the three tabs names the settings changed and not saved and keeps Cancel and Save; a changed field has a mark, and so has its tab
- [ ] #2 Closing the window with unsaved changes asks a confirmation
- [ ] #3 When the settings are reloaded while the form is open, only the fields the user did not touch are replaced, and the foot says so
- [ ] #4 The general settings are in titled groups on two columns, with hints in readable text, and the first tab is named General
- [ ] #5 The window fills the height of the browser window: every general setting is visible at 1440 x 900 without scrolling, and each tab has one scroll only
- [ ] #6 The hint of the saves folder names no WSL path, and the case of a folder imposed by an environment variable is checked and reported in the task
- [ ] #7 A log row of an error or of a warning has a coloured edge, and the counts of errors and warnings of the rows read are written
- [ ] #8 The log filter opens on the level written at present, with a link to the tab that sets it
- [ ] #9 The log says how many events it shows, has one row per day with the time alone in the rows, and a control that shows more events, up to the limit of the route
- [ ] #10 The Data tab has three blocks: Export with what it holds and what it does not hold, the saves named; Import with the rule on what is replaced shown before a file is chosen; where the files are, with the button that opens the logs folder
- [ ] #11 In the import window the warning is framed at the top with the question right under it, the reason of a disabled Import is written in the foot, the settings are a row like the rest, and the file name is shown
- [ ] #12 In the import window a collection whose start or count differs from the current one says that it replaces it
- [ ] #13 The window keeps the square frame of the panels and uses the shared window component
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
Decisions of 2026-12-22 on the mockups (doc/design/, shared base in doc/design/common/README.md):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The Settings window keeps the square frame of the panels | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |
<!-- SECTION:NOTES:END -->
