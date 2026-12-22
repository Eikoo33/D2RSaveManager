---
id: TASK-121
title: Backups tab laid out as in its mockup
status: To Do
assignee: []
created_date: '2026-12-21T17:04:35Z'
updated_date: '2026-12-22T15:55:53Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
type: enhancement
ordinal: 129000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the Backups tab (TASK-109): 14 findings, decided by the user on 2026-12-21. Today the tab has two sub-tabs: a long form with the actions and the history below the fold, and Restore, hidden at the opening. The state of the backups is small and gives no last backup; the result of Back up now is a toast; the warning about permanent deletion is fine print. This task applies the decisions kept, on the graphic base of TASK-104. Mockups (static pages and screenshots, outside git): doc/design/backups-tab-mockup (backups.html, backups-1440.png, backups-1100.png, backups-detail.png, backups-1440x1080.png, src/). Decisions: notes of TASK-109. Open points to ask at the start: the new texts (Last backup:, the help line of Restore, the reason under a disabled Back up now, the mark of unsaved changes, the line that unfolds the introduction, the confirmation when the number of kept backups goes down), in English and in French. To check first: with which settings a backup started by Back up now runs when the form holds unsaved values (read the backend handler). No change of a business rule nor of the API.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The tab is one screen without sub-tabs: the state with Back up now, Restore, History and Settings are four windows that each scroll alone
- [ ] #2 The state window gives the last backup (date and trigger) and the next backups in normal text
- [ ] #3 The result of Back up now stays under the button until the next run, and a disabled Back up now has its reason written under it
- [ ] #4 Back up now sits with the state and Save at the foot of the settings; a mark near Save says when a setting changed and is not saved
- [ ] #5 The introduction is folded behind one line and unfolds on a click
- [ ] #6 The Restore window has its title, the game mode shown written above the list, a help line, and a mark on each row that says it opens
- [ ] #7 The folder and bin actions of a dated backup are drawn icons at the contrast of the text
- [ ] #8 The sentence about the permanent deletion of the older backups is in the normal text colour and weight, and Save asks a confirmation when the number of kept backups goes down
- [ ] #9 In a disabled block only the controls are dimmed: its labels and its reason line stay readable; the Git block stays whole
- [ ] #10 A history row with failures writes their cause on a second line, in the game red
- [ ] #11 The history and the dated backups are visible on the same screen
- [ ] #12 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [ ] #13 A click on a dated backup lists its characters by folder inside the Restore window, as simple rows, with the way back to the backups
- [ ] #14 A click on a character of a backup opens its read-only sheet in a window over the tab, at the size of the sheet, with the day of the backup, the mark Read only and the main button Restore
- [ ] #15 The deletion of a dated backup asks a confirmation whose button is the dangerous one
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
| 2026-12-22 | Deletion of a dated backup: question with a dangerous button (doc/design/dialogs-mockup/confirm-danger) | user |
| 2026-12-22 | Proposal, not confirmed by the user: an open backup lists its characters by folder inside the Restore window, with the way back (page backups-restore). Where the read-only sheet opens is not drawn | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Accepted: an open backup lists its characters by folder inside the Restore window, as simple rows, with the way back to the backups (page backups-restore). The window grows and the history shrinks. Still not drawn: where the read-only sheet of the character opens | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The read-only sheet of a character of a backup opens in a window over the tab, at the size of the sheet (not a window that fills the screen), with the day of the backup, the mark Read only and the main button Restore (page backups-restore-sheet) | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |
<!-- SECTION:NOTES:END -->
