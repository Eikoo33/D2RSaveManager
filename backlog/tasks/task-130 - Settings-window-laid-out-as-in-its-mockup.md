---
id: TASK-130
title: Settings window laid out as in its mockup
status: Done
assignee: []
created_date: '2026-12-21T17:32:11Z'
updated_date: '2026-12-23T16:05:11Z'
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
- [x] #1 A foot common to the three tabs names the settings changed and not saved and keeps Cancel and Save; a changed field has a mark, and so has its tab
- [x] #2 Closing the window with unsaved changes asks a confirmation
- [x] #3 When the settings are reloaded while the form is open, only the fields the user did not touch are replaced, and the foot says so
- [x] #4 The general settings are in titled groups on two columns, with hints in readable text, and the first tab is named General
- [x] #5 The window fills the height of the browser window: every general setting is visible at 1440 x 900 without scrolling, and each tab has one scroll only
- [x] #6 The hint of the saves folder names no WSL path, and the case of a folder imposed by an environment variable is checked and reported in the task
- [x] #7 A log row of an error or of a warning has a coloured edge, and the counts of errors and warnings of the rows read are written
- [x] #8 The log filter opens on the level written at present, with a link to the tab that sets it
- [x] #9 The log says how many events it shows, has one row per day with the time alone in the rows, and a control that shows more events, up to the limit of the route
- [x] #10 The Data tab has three blocks: Export with what it holds and what it does not hold, the saves named; Import with the rule on what is replaced shown before a file is chosen; where the files are, with the button that opens the logs folder
- [x] #11 In the import window the warning is framed at the top with the question right under it, the reason of a disabled Import is written in the foot, the settings are a row like the rest, and the file name is shown
- [x] #12 In the import window a collection whose start or count differs from the current one says that it replaces it
- [x] #13 The window keeps the square frame of the panels and uses the shared window component
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 groma scan and groma lint run after the merge and reported
- [x] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Window that fills the height of the page (prop `tall` of `PopWindow`); general settings in titled groups on two columns; foot that names the changes not saved; question before a close that loses changes; note with links to the Scans and Backups tabs; Log tab (coloured edge, counts, one row per day, Show more events up to 1000, filter on the written level); Data tab in three blocks (`ImportRule.vue`, `SlottedText.vue`); import window with the warning and the question first | e5ff7d45, 3cd1bb04, 29d2a720, 50f024e5, da91d2eb, b06ca197, 64729c47, 7ca1ffe0, dcb306da, af6ef264 | developer: 3770 tests in 156 files | Done |
| 2 | review | doc-reviewer (3) | Wording of six documents | 9e756350 | documents only | Done |
| 3 | 2 | frontend-developer | Approved dead code removed (prop `top` of `PopWindow`, texts `log.hierarchy`, `data.intro`, `data.import.datedFate.choiceUnreadable`); sixteen facts of the review corrected | a204e8fe, 9eb06cba, 9864777b | developer: 3788 tests in 156 files | Done |
| 4 | 3 | frontend-developer | Three facts of the second review, check after the merge of TASK-128 | 3c8a2433, 033793a1 | PASS on 3c8a2433: 3840 tests in 157 files, 100% lines (4731) and branches (3644) | Done |
| 5 | 4 | frontend-developer | A cross in the title of the Settings window (prop `closable` of `PopWindow`), which does what Cancel does | f3b04848, 6632891d / merge of main d4f309ff, merge e2c0bc21 | PASS on f3b04848: 3859 tests in 159 files, 100% lines (4715) and branches (3610), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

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

Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The texts of the window are those of the mockup | user |
| 2026-12-23 | The French title of the first group stays « Sauvegardes » | user |
| 2026-12-23 | Dead code approved and removed: prop `top` of `PopWindow` with `.at-top`, texts `log.hierarchy`, `data.intro`, `data.import.datedFate.choiceUnreadable` | user |
| 2026-12-23 | A cross is added in the title of the window (the mockup had none); it does what Cancel does | user, on a screenshot |
| 2026-12-23 | The list "The export does not hold" keeps its four lines: the technical files of the data folder are not named | user |
| 2026-12-23 | "Show more events" adds 200 events, up to 1000 | user |
| 2026-12-23 | Criterion 6: a saves folder imposed at start-up cannot be told by the window, the backend does not say it. A task of its own: TASK-164 | user |

| Check | Result |
|---|---|
| Final runner | PASS on f3b04848 (the commit after it holds documents only; same front end as the merge e2c0bc21): 3859 tests in 159 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Screenshots on a test server: General at 1440 x 900 and 1100 x 800, Log and Data at 1440 x 900, title with the cross | every general setting in view at 1440 x 900 without scrolling, two columns, three blocks of the Data tab, cross clear of the gold corner |
| Not checked on screen | the import window, the foot with changes, the question at the close, the French texts |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 28 findings, 28 accepted, 0 new, 0 stale |

Documents modified: functional-specification.md, frontend.md, ui-design.md, architecture.md, configuration.md, README of the settings mockup, testing.md. The user guide still says "Settings tab" and "the last 200 events": TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Settings window follows its mockup: general settings in titled groups on two columns, a foot that names the changes not saved, a question before they are lost, a cross in the title, a Log tab with days, counts and more events, a Data tab in three blocks and an import window that puts the warning first. Merge commit e2c0bc21 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
