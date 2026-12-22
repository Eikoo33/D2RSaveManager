---
id: TASK-128
title: About window and new version notice laid out as in their mockup
status: To Do
assignee: []
created_date: '2026-12-21T17:24:53Z'
updated_date: '2026-12-22T15:55:54Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
type: enhancement
ordinal: 136000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the About window and of the new version notice (TASK-125): 7 findings, decided by the user on 2026-12-21. Today, once the notice is closed, nothing says a newer version exists; up to date and could not check look the same; the cross of the notice ignores the version for good; the licences are a dead end; the user guide is absent from the window; the four header buttons are signs without words. This task applies the decisions kept, on the graphic base of TASK-104. Mockups (static pages and screenshots): doc/design/about-window-mockup (about-update.html, about-uptodate.html, about-unchecked.html, banner.html, banner-ignored.html, header-detail.html and their PNG). Decisions: notes of TASK-125. Open points to ask at the start: the new texts (the three states of the version, You have version, the group titles, the hint of each link, the word under each header button, the single word of the scan action decided in TASK-122), in English and in French; the wording of the state not checked for a beta version and for a check without answer. The dot on the About button softens the meaning of Ignore this version: the requirement on the new version notice in functional-specification.md is updated with it. The frame of the dialog is shared with the Settings window (TASK-124). No change of the API.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The About window writes one of three states of the version: the latest, a newer one available with Download, not checked
- [ ] #2 A dot stays on the About button of the header while a newer version exists, even after the notice was ignored
- [ ] #3 The notice says which version runs, has Download as a framed button and Ignore this version as a text button in place of the cross
- [ ] #4 The licence and the third-party components are links that lead to their text
- [ ] #5 The links of the window are in two groups, Help and Sources and licenses, one link per line with a hint; the user guide comes first
- [ ] #6 Each of the four header buttons has a word under it
- [ ] #7 The windows fill the height of the browser window and the dialog stays whole at 1440 x 900 and at 1100 px of width
- [ ] #8 The About window keeps the square frame of the panels and uses the shared window component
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
| 2026-12-22 | The About window keeps the square frame of the panels | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |
<!-- SECTION:NOTES:END -->
