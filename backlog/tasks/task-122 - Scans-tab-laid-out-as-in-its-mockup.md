---
id: TASK-122
title: Scans tab laid out as in its mockup
status: Done
assignee: []
created_date: '2026-12-21T17:13:04Z'
updated_date: '2026-12-23T11:35:40Z'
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
- [x] #1 A state block opens the tab: date and trigger of the last scan, its outcome with the errors in red, the next automatic scan, and Scan now as the main button
- [x] #2 The settings are in a window on the right, labels above the fields and hints under them, with Save alone; the arrangement is the one of the Backups tab
- [x] #3 A row with an error has a red bar on its left and a warning mark before its count, and its detail lists the unreadable files first, one per line with the reason
- [x] #4 The history has column headers, the result before the content counts, one row per day and the time with its seconds on each row
- [x] #5 The row and the detail of a scan no longer say that saves were rewritten: the words say what the user can check, and the green is gone
- [x] #6 In the detail, each name that can be opened is a link to its sheet, and the line of the cache comes last
- [x] #7 The gap between the counts of a row and the files of its detail is explained in the task, and fixed or documented on the user's decision
- [x] #8 The action has one name everywhere: the header button, the button of the tab, the toast and the user guide
- [x] #9 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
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
| Wave | # | Agent | Content | Commits | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Split without a change on screen: `ScanState`, `ScanSettings`, `ScanHistory`, shared state `scans.ts`, tests moved and translated | 26672d5a, 0c787abf, d0f2e305, f4d86360, 6acd0d5d, e7e5b332 | PASS on e7e5b332: 3386 tests in 140 files, 100% | Done |
| 2 | 2 | frontend-developer | Page in two windows: scans (state, intro, history, pager in the foot) and settings on the right, 300 px (264 px narrow) | d83f1789 | PASS on 9f3612c9: 3393 tests, 100% | Done |
| 2 | 3 | frontend-developer | Settings: label above, hint under, Save alone in the foot, disabled without a change, mark "Changes not saved" | 9f3612c9, 4ef86c51 | PASS on 9f3612c9, then on c70c0570 | Done |
| 3 | 4 | frontend-developer | State block: date and trigger, result with errors in red, next scan, Scan now as the main button; last scan read with the history | dea8a171, b86c2568 | PASS on c70c0570: 3406 tests, 100% | Done |
| 3 | 5 | frontend-developer | Rows: column headers, result before the content, line of the day, time with seconds, red bar, warning mark, shared trigger badge | a129562f, 444f3329, 7902f9c0, c70c0570 | PASS on c70c0570 | Done |
| 4 | 6 | frontend-developer | Detail: unreadable files first, cache line last, names as links for the owners the Characters tab can open | b6e942ff, 0cf65a6f | PASS on e18a7cdc: 3415 tests, 100% | Done |
| 4 | 7 | frontend-developer | One name of the action: Scan now (header button, tab button, hint), toast Scan done | bf4bb0dc | PASS on e18a7cdc | Done |
| 4 | 8 | frontend-developer | Words: changed, removed, counted again; no green | be38a621, e18a7cdc | PASS on e18a7cdc | Done |
| 4 | 9 | frontend-developer | Height and narrow page: guards of the list that scrolls alone | aab83f65 | PASS on e18a7cdc | Done |
| 4 | 10 | frontend-developer | Gap of the counts written in the tab: header "Content read (mode shown)" and a hint | 59fcb427 | PASS on e18a7cdc | Done |
| 5 | docs | frontend-developer, doc-reviewer | Documents, wording reviewed (3 documents), 9 facts fixed after the review | 60b3909b, 7b9e6232 | doc_links: 0 problems | Done |
| 5 | dead code | frontend-developer | Approved removals: rules `.window-page`, local rules without an element, class `card` of the main window, text `rescan` | 4a5a3557, 7dd31c6d, f34f3b4f, 3900c477 | PASS on 3900c477 (second pass; first pass: one random failure in MoveView.test.ts): 3415 tests in 140 files, 100% lines and branches, build OK | Done |
| 6 | 11 | frontend-developer | One function `scanNow()` of `scans.ts` for the header button and Scan now; stale line removed from `tools/groma-accepted.txt` | 6b11bea8, 1fd21d8e, 55792dca, c118efed | PASS on c118efed: 3419 tests in 140 files, 100% lines and branches, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |

Decisions

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Words: "N changed, N removed" / "N modifiées, N retirée", status "counted again" / "recomptée" | user |
| 2026-12-23 | One name of the action in the web interface: "Scan now" / "Scanner maintenant"; the menu of the notification area keeps "Rescan" | user |
| 2026-12-23 | The state block is at the head of the history window, as the mockup: two windows, not three | user |
| 2026-12-23 | Settings window on the right, in stone as in the Backups tab, 300 px (264 px in a narrow page) | user |
| 2026-12-23 | Gap of the counts: written in the tab (header and hint), not fixed by the API | user |
| 2026-12-23 | A name of the detail that cannot be opened (other game mode, save removed since) stays plain text | user |
| 2026-12-23 | The duplicate found by the groma lint is fixed, not accepted: the header button and Scan now call the same function; the header button now brings the scan history back to its first page | user |
| 2026-12-23 | Dead code removed: rules `.window-page`, local rules of the Scans tab without an element, class `card` of the main window, text `rescan` | user |
| 2026-12-23 | Save as in the Backups tab (disabled without a change, mark "Changes not saved", shared class `.unsaved`); column headers of the mockup; one more reading on the front for the last scan; existing texts for the game running and the automatic scan disabled; introduction always visible; warning character as the "partial read" badge | orchestrator |
| 2026-12-23 | Characters and stashes are read when the tab opens and at each change of the store revision, never every 5 s; no message when this reading fails | developer, accepted by the orchestrator |
| 2026-12-23 | Hint under Scan now: "Reads the saves at once." / "Lit les sauvegardes tout de suite."; hint of the counts: "The content read is that of the game mode shown during the scan. Changed and removed saves count every mode." | developer, accepted by the orchestrator, to show to the user |
| 2026-12-23 | Criterion 8 is met for the interface; the user guide is left to TASK-147 | orchestrator |

What the counts cover (criterion 7)

| Data of a row | What it covers |
|---|---|
| characters, stashes, items | the game mode shown during the scan, plus the characters of unknown mode; archived ones included; listed items only |
| unreadable files | the game mode shown, plus the saves of unknown mode |
| changed and removed saves, lines of the detail | every save, whatever its mode |
| saves read from disk and from the cache | every mode |

Checks

| Check | Result |
|---|---|
| Screenshots | 1440 x 900, 1100 x 800, 1920 x 1200 and the detail of a scan open, compared with the mockup |
| Final runner | PASS on 3900c477 (second pass; first pass: one random failure in MoveView.test.ts): 3415 tests in 140 files, 100% lines and branches, build OK |
| Backend | not touched by the task, not run again |
| doc_links | 0 problems |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale lines |

Documents modified: functional-specification.md (EF-SCAN-09 created; EF-SCAN-04, EF-SCAN-08, RG-LANG-01), frontend.md, ui-design.md, architecture.md, frontend-character-sheet.md, testing.md, README of the Scans mockup.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Scans tab in two windows: the scans (state block with Scan now, history with headers, one line per day, time with seconds, detail with links) and the settings on the right. Words a player can check, one name of the action, the gap of the counts explained in the tab. Merge commit 881b6290 then 7d326c2a on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
