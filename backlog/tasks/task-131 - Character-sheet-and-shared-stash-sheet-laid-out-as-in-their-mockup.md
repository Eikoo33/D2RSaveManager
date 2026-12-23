---
id: TASK-131
title: Character sheet and shared stash sheet laid out as in their mockup
status: Done
assignee: []
created_date: '2026-12-21T17:48:03Z'
updated_date: '2026-12-23T13:23:35Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-105
type: enhancement
ordinal: 139000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the character sheet (TASK-127): 20 findings over every sub-tab (Overview, Character, Mercenary, Skills, Quests and Waypoints, Items) and the sheet of a shared stash, decided by the user on 2026-12-21. Mockup E and TASK-105 settle the header of the sheet, the floating item card and the Overview of a mule; this task applies what they do not cover. Mockups (static pages and screenshots): doc/design/character-sheet-mockup (overview.html, character.html, mercenary.html, skills.html, quests.html, waypoints.html, items.html, stash.html and their PNG, narrow/, skills-detail.png, src/). Decisions: notes of TASK-127. The whole Mercenary page of the mockup is invented (no screenshot of it exists), and the waypoint names and the arrows of the skill trees come from the game, not from the application: check what the API gives before drawing them. Open points to ask at the start: the new texts (help lines, legends, Weapon set, the switch Quests / Waypoints and its counts, the place of an item on a row), in English and in French; the width of the side window for the long lines of the skills summary; to confirm with the user: the reading of the decision on the shared stash (the list column that offers the single shared stash of the mode disappears, the location opens the sheet directly). No change of a business rule nor of the API.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The weapon set is a labelled control at the same place on each sub-tab that shows it
- [x] #2 Overview has a visible help line that explains the marks of a tile, and the title of the cube holds on one line
- [x] #3 A filter field in Overview dims the tiles of the grids that do not match, and a row of the Items list writes the place of its item
- [x] #4 A value with sources is underlined; a click or the focus pins its detail, the item names in it are links, and Escape closes it
- [x] #5 Mercenary writes the name of the skill next to its icon and shows the auras next to the card, at the top
- [x] #6 Skills shows the three trees side by side at 1440 px and at 1100 px, with the name under each icon, the composition of a level in the side detail only, and the same word to go back to the summary as in Quests
- [x] #7 Quests and Waypoints has a switch with the count of each, one view at a time, in compact blocks per act where what is done is dimmed and what is left stands out, and a legend that changes with the view shown
- [x] #8 The action that archives the character sits in the action bar of the Overview sub-tab, at the place it has today in Items
- [x] #9 The windows fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [x] #10 In the Items sub-tab the card of the item is a column docked at the right of the list, with square frames, the favourite lists and the copies, like the Items tab
- [x] #11 An archived character or mule shows the mark Archived in <folder> and the main button Back to active characters
- [x] #12 The help line of the layouts is a legend row that starts with the word Legend, between two rules
- [x] #13 The gold of a character is written with the picture of the gold, then Character or Personal stash, then the amount
- [x] #14 Quests / Waypoints and the weapon set use the shared selector of the Collection wall
- [x] #15 The sub-tabs of the sheet hold on one row at 1440 px; at 1100 px the French ones take two rows; a character still opens on Overview
- [x] #16 In Skills, Quests and Waypoints and Mercenary, the summary and the detail are in a side window of 250 px; in Skills it goes under the trees when the sheet is narrower than 1000 px
- [x] #17 Character shows its three blocks on two rows at 1440 x 900 without scrolling, with a caption for the value in brackets of a resistance, the colours explained, and the remaining points written once, gold above 0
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
| 1 | 1 | frontend-developer | One filter rule for the items of a sheet, text of the place of an item | 07179749, e7f1157c, c310a2d6 | PASS on 158afb27: 3463 tests in 144 files, 100% | Done |
| 1 | 2 | frontend-developer | Underlined value whose detail is pinned by a click or the focus, item names as links, Escape closes | 3c76f9b5 | PASS on 158afb27 | Done |
| 1 | 3 | frontend-developer | Quests or waypoints, one view at a time, blocks per act, legend of the view shown, narrow summary beside | 7b33a9aa, fc4e99d9, e8e5a969 | PASS on 158afb27 | Done |
| 1 | 4-5 | frontend-developer | Three skill trees side by side with their arrows, names under the icons, composition of a level at the side only | b3720e5f, b4f638ae | PASS on 158afb27 | Done |
| 2 | 6 | frontend-developer | Sheet split by tab: `SheetOverview`, `SheetCharacter`, `SheetMercenary`, `SheetItems`, tests beside their component | 80e7ce91, 8c622844, b90eccf7, f71378ae, 8b7efcbe, 0cfd6699 | PASS on 158afb27 | Done |
| 3 | 7 | frontend-developer | Weapon set in one bar under the tabs, archived character with one badge and one button, Mercenary side window for the auras, floating item cards | 266802af, 99ac7f8b, 3e7bdf5a, 5a2bd410 | PASS on 158afb27 | Done |
| 3 | 8 | frontend-developer | Overview: filter that dims the tiles, legend row, archive list in the action bar | 7ed81f5a | PASS on 158afb27 | Done |
| 3 | 9 | frontend-developer | Character tab in three blocks | b97f837e, 44e5e53a | PASS on 158afb27 | Done |
| 3 | 10 | frontend-developer | Auras of the mercenary in the side window, name of its skill written | d9ba3165 | PASS on 158afb27 | Done |
| 3 | 11 | frontend-developer | Items tab with its docked card, the place of each item, a list that scrolls alone | 158afb27 | PASS on 158afb27 | Done |
| 4 | 12 | frontend-developer | Documents of the new layout | f2ac7e88 | doc_links: 0 problems | Done |
| 5 | room | frontend-developer | More room after the user feedback: wider skill trees with the summary under them in a narrow sheet, roomier Quests rows, doll and statistics at their full size | f5ee6a56, efa2a1a8, ae519851, b292ab77, 6bb15bcc, 711c8470, f0932500, 154791f7 | PASS on b292ab77 (3472 tests) and on 154791f7 (3473 tests), 100% | Done |
| 5 | scroll | frontend-developer | The sheet scrolls to the detail of a chosen skill or quest | 77036bca, 0271baa7 | PASS on 0271baa7: 3477 tests in 144 files, 100% | Done |
| 6 | review | doc-reviewer (6), frontend-developer | Wording of seven documents reviewed, 26 facts checked against the code and corrected | e5aaa11b, d34c3773 | doc_links: 0 problems | Done |
| 6 | closing | frontend-developer | Help sentences on each tab, approved dead code removed, main merged into the branch | c15d800a, 52455e46, 32093f63, 8101a9a2 | PASS on 8101a9a2: 3539 tests in 148 files, 100% lines (4447) and branches (3425), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions of 2026-12-22 on the mockups (doc/design/, shared base in doc/design/common/README.md):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Items sub-tab: the card of the item is a column docked at the right of the list, with square frames, the favourite lists and the copies, like the Items tab | user |
| 2026-12-22 | Archived character: badge Archived in <folder> and a main button Back to active characters (page archived) | user |
| 2026-12-22 | The help line of the layouts starts with the word Legend | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Quests and Waypoints: the choice of the view is the selector of the Collection wall (label Show, joined buttons with their count, the open one gold), a shared component | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |

Split on the user's decision of 2026-12-23: the shared stash (former criteria 12 and 13, increments 13 to 17 of the audit) moves to TASK-153. User answers of 2026-12-23 are recorded in the decisions table at the first validated increment.

Decisions of 2026-12-23

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The task is split in two: the shared stash sheet moves to TASK-153 | user |
| 2026-12-23 | A game mode never has two shared stashes; the stash sheet gets no close cross | user |
| 2026-12-23 | Mercenary: the side window holds the auras | user |
| 2026-12-23 | Character and Mercenary: the card of an item is a floating card | user |
| 2026-12-23 | The weapon set is at the right of the bar under the tabs | user |
| 2026-12-23 | Side window of 250 px, its long lines on two rows | user |
| 2026-12-23 | At 1100 px the French tabs take two rows (criterion 1 reworded) | user |
| 2026-12-23 | Items tab at 1100 px: the list and the card stay side by side | user |
| 2026-12-23 | The legend shows every mark | user |
| 2026-12-23 | A click on an item name in a detail opens its card in place | user |
| 2026-12-23 | Waypoints: the side window shows the same summary as Quests | user |
| 2026-12-23 | Only the list scrolls; one filter text | user |
| 2026-12-23 | Skills: a bit more room for the trees; when the sheet is too narrow the right part goes under the trees | user |
| 2026-12-23 | Quests: roomier rows, even if the tab scrolls | user |
| 2026-12-23 | Character: the doll goes back to its former size (criterion 7 reworded: two rows at 1440 px) | user |
| 2026-12-23 | Help sentences: those of the mockup | user |
| 2026-12-23 | Dead code approved: three text keys, widths and classes of the mercenary and of the preview, `closeUnpinned`, prop `size` of `ItemCardColumn` | user |
| 2026-12-23 | `closeUnpinned` and the prop `size` are kept: `MoveView` and `StashDetail` use them. The container `merc-wearer`, used only by the two removed queries, went with them | developer, accepted by the orchestrator, to show to the user |
| 2026-12-23 | Character: the mockup sentence "Blue: raised by items. Gold: at its maximum." is left out, the legend of the same row says it and the tab then holds at 1440 x 900 without scrolling | developer, accepted by the orchestrator, to show to the user |
| 2026-12-23 | Skills: the help sentence sits above the trees, not in the summary, which is under the trees at 1440 px | developer, accepted by the orchestrator, to show to the user |
| 2026-12-23 | The link button rule of CLAUDE.md covers every text that opens what it names (commit 613004e1) | orchestrator |
| 2026-12-23 | The user guide is left to TASK-147; the sentence of the shared stash of the mockup to TASK-153 | orchestrator |

Sizes delivered

| Tab | Sizes |
|---|---|
| Skills | columns of 90 x 84 px at 1440 x 900, summary under the trees; summary at the right from a sheet of 1000 px (window of about 1582 px); 61 x 84 px at 1100 px |
| Quests | icon 36 px, row 40 px, difficulty column 64 px, act block of 340 px at least |
| Character | doll 272 px (cells of 34 px), statistics and others 340 px, resistances 440 px, two rows at 1440 px |
| Items | docked card of 306 px under a window of about 1584 px |

Checks

| Check | Result |
|---|---|
| Final runner | PASS on 8101a9a2 (same tree as the merge 7daa84e5): 3539 tests in 148 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task (no file of backend/ in the merge); last `GATES OK` of main on 50c023c6, not run again |
| Screenshots | 1440 x 900: Overview, Character, Mercenary, Skills, Quests, Items with its card; 1100 x 800: Overview in French (tabs on two rows), Skills, Character |
| Not checked | the floating card on Character and Mercenary in a screenshot; the smooth scroll (headless Edge does not play it); a mercenary with an item outside its four slots (deduced from the CSS) |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale |

Documents modified: functional-specification.md, frontend.md, frontend-character-sheet.md, frontend-item-move.md, ui-design.md, ui-design-character-sheet.md, architecture.md, testing.md, README of the character sheet mockup, CLAUDE.md.

2026-12-23, user (dialog): the Character tab stays without the sentence 'Blue: raised by items. Gold: at its maximum.'; the help sentence of Skills stays above the trees.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Character sheet laid out as its mockup: tabs split by component, skill trees with arrows, quests or waypoints one view at a time, Character in blocks, auras of the mercenary at the side, docked card in Items, floating cards elsewhere, a help sentence on each tab. Merge commit 7daa84e5 on main (CLAUDE.md: 613004e1). Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
