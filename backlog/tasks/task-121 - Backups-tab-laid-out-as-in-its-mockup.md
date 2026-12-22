---
id: TASK-121
title: Backups tab laid out as in its mockup
status: Done
assignee: []
created_date: '2026-12-21T17:04:35Z'
updated_date: '2026-12-22T23:03:03Z'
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
- [x] #1 The tab is one screen without sub-tabs: the state with Back up now, Restore, History and Settings are four windows that each scroll alone
- [x] #2 The state window gives the last backup (date and trigger) and the next backups in normal text
- [x] #3 The result of Back up now stays under the button until the next run, and a disabled Back up now has its reason written under it
- [x] #4 Back up now sits with the state and Save at the foot of the settings; a mark near Save says when a setting changed and is not saved
- [x] #5 The introduction is folded behind one line and unfolds on a click
- [x] #6 The Restore window has its title, the game mode shown written above the list, a help line, and a mark on each row that says it opens
- [x] #7 The folder and bin actions of a dated backup are drawn icons at the contrast of the text
- [x] #8 The sentence about the permanent deletion of the older backups is in the normal text colour and weight, and Save asks a confirmation when the number of kept backups goes down
- [x] #9 In a disabled block only the controls are dimmed: its labels and its reason line stay readable; the Git block stays whole
- [x] #10 A history row with failures writes their cause on a second line, in the game red
- [x] #11 The history and the dated backups are visible on the same screen
- [x] #12 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [x] #13 A click on a dated backup lists its characters by folder inside the Restore window, as simple rows, with the way back to the backups
- [x] #14 A click on a character of a backup opens its read-only sheet in a window over the tab, at the size of the sheet, with the day of the backup, the mark Read only and the main button Restore
- [x] #15 The deletion of a dated backup asks a confirmation whose button is the dangerous one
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
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Shared classes of style.css: page with a side column, window foot, field, facts, history row, trigger chip | 63923816 / 70db26ee | PASS, 2693 tests | Done |
| 1 | 2 | frontend-developer | Shared state backups.ts | ceb65354 / a3b9388d | PASS, 2695 tests | Done |
| 2 | 3 | frontend-developer | History window BackupHistory.vue, causes under the row, pager in the foot | 094f7c95 / 05e7df31 | PASS, 2720 tests | Done |
| 2 | B1 | rust-developer | BackupRun.failures: every cause of a failed backup, at most 50 then an ellipsis | bcf2bd70 / 05e7df31 | GATES OK, 3342 tests | Done |
| 3 | A | frontend-developer | vitest.config.ts: the contract folder allowed (a cached test refused a changed openapi.yaml) | cb79f5f9 / d6345f03 | PASS, 2740 tests | Done |
| 3 | B2 | frontend-developer | The history writes every cause served | e1e34325 / d6345f03 | PASS, 2740 tests | Done |
| 3 | 4 | frontend-developer | State window BackupState.vue | f753abe3 / d6345f03 | PASS, 2740 tests | Done |
| 4 | 5 | frontend-developer | BackupView: grid of four windows, no sub-tabs, one periodic reading | ea1c0bfe | PASS | Done |
| 5 | 6, 7, 8 | frontend-developer | Settings window (Save in the foot, change mark, folded introduction, confirmation when the kept backups go down), list of dated backups, characters of a backup as rows | f53f4fe5 / 2c852ffa | PASS, 2788 tests in 122 files | Done |
| 6 | 9 | frontend-developer | Read-only sheet in a window over the tab (BackupSheet.vue, PopWindow height), height of the Restore window, short result under Back up now | 5e7372d9 / eb086ad1 | PASS, 2808 tests in 123 files | Done |
| 7 | fix | frontend-developer | A backup without change says so under Back up now; character row (CharacterRow.vue of TASK-105) hides its class when too short | 761a1cc0 / 05e635da | PASS, 2814 tests | Done |
| 8 | 10 | general agent, doc-reviewer | Documents (16 files, new requirement EF-COP-05, Vitest cache pitfall in CLAUDE.md), wording reviewed | 585398ca, 9c62283c | doc_links.py: no problem | Done |
| 9 | 11 | frontend-developer | A backup that failed as a whole writes Failed in the history (key backup.runFailed) | 4ffec49c / 84f2a9cd | PASS, 2816 tests in 123 files | Done |
| 10 | final | runners | Merged result (main merged into the branch at c0f3d447, backend unchanged afterwards) | fff4c296 / 4c5746b8 into main | Front PASS on 84f2a9cd: 2816 tests, 100% lines and branches, empty ledger, build ok. Rust GATES OK on c0f3d447: 3342 passed, 2 ignored | Done |
<!-- SECTION:PLAN:END -->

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

Decisions (2026-12-22):

| Decision | By |
|---|---|
| Each green layout task is merged into main and pushed, its branch deleted; the user guide is entirely in TASK-147 | user |
| The history row writes every cause of a failure, so the backend changes inside this task (BackupRun.failures), against its first description (no change of the API) | user |
| A git error after Back up now is written under the button only, no notification (RG-GIT-01 to update) | user |
| A confirmation when the number of kept backups goes down, also from 0 to N, with a dangerous button | user |
| Save is the main button; Back up now is a plain framed button (the opposite of the mockup) | user |
| The folded introduction is at the top of the Settings window | user |
| Day, Read only and Restore go into the header of the sheet (two named slots of CharacterDetail) | user |
| The result of a restore is a band under the header of the sheet | user |
| A disabled When block gets a reason line: Automatic backups are off. | user |
| Names of the variables --automatic and --automatic-border, Manual chip in pale gold, hints in --muted, cause in the game red | developer, accepted by the orchestrator as the mockup |
| The result under Back up now is the one of the last backup, automatic ones included; a failure shows its first cause there, the history gives them all; the success and failure notifications of a backup are removed | developer, to show to the user |
| Vitest cache: server.fs.allow limited to ../doc/technical in vitest.config.ts only | developer |

Still to ask the user: a run that failed entirely leaves the result column empty (leave it, or write Failed); the texts Last backup:, Next daily backup:, Next backup during the game:; '0 files copied' under the button against 'No change' in the history; the dead-code candidates (return value of runBackup, title and error line of the unfolded detail of BackupHistory, selector .row of its 900 px rule).

Decisions and checks at the end of the task (2026-12-22 and 2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | A backup that failed as a whole writes Failed in red in the result column of the history | user |
| 2026-12-22 | Under Back up now, a backup that copied nothing writes the same No change as the history | orchestrator, to show to the user |
| 2026-12-22 | The Git block is dimmed like the other blocks when the saves folder is not a git repository, with its reason line readable: criterion 9 read as "labels and reason stay readable" for it too | orchestrator, to show to the user |
| 2026-12-22 | Confirmation dialogs keep no title band; the Save notification is kept | orchestrator, to show to the user |
| 2026-12-23 | Accepted groma finding of the duplicate choose of BackupView and TransferView removed: no longer reported (commit 0c9f6844) | orchestrator |

| Check | Result |
|---|---|
| Screenshots at 1440 x 900, 1100, 1920 x 1080 and 3840 x 2160 against backups-1440.png | Conform, except the differences decided by the user (Save main, Back up now plain, ghost icons) |
| groma scan after the merge | created 6, refreshed 134, findings 30 |
| groma lint (tools/groma_lint.py) | 30 findings, 30 accepted, 0 new, 0 stale lines |
| Not checked | The Restore sheet keeps the card column of the old character sheet until TASK-105 is merged: to look at again then |

Dead-code candidates, not removed, to show to the user: return value of runBackup; title and error line of the unfolded detail of BackupHistory; selector .row of its 900 px rule; readOverview; localStorage key backupTab; key restore.backToCharacters; read-only mode of CharacterCard; the test run.targetDirs.length of BackupState.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Backups tab is one screen of four windows (state with Back up now, Restore, History, Settings) that fill the height and scroll alone. A dated backup lists its characters inside the Restore window, and a character opens its read-only sheet in a window over the tab, with Restore. The history writes every cause of a failure (new field BackupRun.failures) and Failed for a backup that failed as a whole. Save asks a confirmation when the number of kept backups goes down. Runners: front 2816 tests in 123 files, 100% lines and branches; Rust GATES OK, 3342 tests. Merge commit into main: 4c5746b8. Ships in release 1.8. The user guide follows in TASK-147.
<!-- SECTION:FINAL_SUMMARY:END -->
