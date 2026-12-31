---
id: TASK-128
title: About window and new version notice laid out as in their mockup
status: Done
assignee: []
created_date: '2026-12-21T17:24:53Z'
updated_date: '2026-12-23T15:44:51Z'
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
- [x] #1 The About window writes one of three states of the version: the latest, a newer one available with Download, not checked
- [x] #2 A dot stays on the About button of the header while a newer version exists, even after the notice was ignored
- [x] #3 The notice says which version runs, has Download as a framed button and Ignore this version as a text button in place of the cross
- [x] #4 The licence and the third-party components are links that lead to their text
- [x] #5 The links of the window are in two groups, Help and Sources and licenses, one link per line with a hint; the user guide comes first
- [x] #6 Each of the four header buttons has a word under it
- [x] #7 The windows fill the height of the browser window and the dialog stays whole at 1440 x 900 and at 1100 px of width
- [x] #8 The About window keeps the square frame of the panels and uses the shared window component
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
| 1 | 1 | frontend-developer | Shared state of the version check (`updateCheck.ts`); state of the version in the About window (latest, newer one with Download, not checked); notice that names the running version, with Download and Ignore this version; dot on the About button while a newer version exists; a word under each of the four header buttons; links in two groups with a hint (`links.ts`, `ExternalIcon.vue`); `:is(button, a).primary` | d6471340, 24026b30, 1d172a4d, 09eb159c, fc38adad, e3c65b95, b379c749 | PASS on ab7348a2: 3752 tests in 156 files, 100% lines (4643) and branches (3577) | Done |
| 2 | review | doc-reviewer, frontend-developer | Wording of the documents, then the facts of the review corrected (widths, looks, texts) | 20ec014e, 56710b95 / merges of main 94cd87f8, 3fdfe99f, 34475be8 | PASS on 94cd87f8 (3770 in 156 files) and on 34475be8: 3792 tests in 156 files, 100% lines (4652) and branches (3585), ledger empty, build OK | Done |
| 3 | orchestrator | orchestrator | CLAUDE.md: the four header buttons are `ghost` buttons with a word | merge 47f6d296 | documents only | Done |
<!-- SECTION:PLAN:END -->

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

Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The texts of the window and of the notice are those of the mockup | user |
| 2026-12-23 | The four header buttons keep a word under their sign (Scan, Guide, Settings, About) and stay without frame | user |
| 2026-12-23 | The name of the application is hidden in the header under 1900 px of width | user |
| 2026-12-23 | The links Licence and Third-party components open GitHub: the application does not serve these texts | user |
| 2026-12-23 | One wording for the state "not checked", whatever its cause | developer, accepted by the orchestrator |

| Check | Result |
|---|---|
| Final runner | PASS on 34475be8 (the commit after it holds CLAUDE.md only): 3792 tests in 156 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Screenshots on a test server, About window at 1440 x 900 and 1100 x 800 | state "not checked", two groups of links, the window whole, square frame |
| Screenshots of the French header at 1440 and 1100 px | the four words under the signs, one line, nothing cut |
| Not checked on screen | the states "latest" and "newer version", the notice, the dot on the About button (covered by the tests only) |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale |

Documents modified: functional-specification.md, frontend.md, ui-design.md, architecture.md, testing.md, CLAUDE.md.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The About window tells the state of the version, groups its links under Help and Sources and licenses, and keeps the square frame of the panels. The notice of a new version names the running one, and a dot stays on the About button while a newer version exists. Each of the four header buttons carries a word. Merge commit 47f6d296 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
