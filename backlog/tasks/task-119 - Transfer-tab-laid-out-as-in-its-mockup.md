---
id: TASK-119
title: Transfer tab laid out as in its mockup
status: In Progress
assignee: []
created_date: '2026-12-21T16:16:55Z'
updated_date: '2026-12-23T08:26:41Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
type: enhancement
ordinal: 127000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the Transfer tab (TASK-108): 14 findings, decided by the user on 2026-12-21. Today the grids of the two owners start at the bottom of the screen under the help, the selection bar, the buffer and the favourites; the message of a refused drop is far from the drop; the tab gives no free-space figure; six controls choose two owners; the card column takes 386 px. This task applies the decisions kept, on the graphic base of TASK-104. Mockups (static pages and screenshots, outside git): doc/design/transfer-tab-mockup (t108.html, t108-card.html, t108.png, t108-card.png, narrow/t108-1100.png, t108-detail.png, src/). Decisions: notes of TASK-108. Open points to ask at the start: the new texts (the line of the buffer, refused here, the help under the free space), in English and in French; at 1100 px the left owner still scrolls in its window (fold Equipment and Mercenary or not). No change of a business rule nor of the API. The Undo of a move is not part of this task: it has its own study.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 At 1100 px of width no half of the tab scrolls sideways
- [ ] #2 The message of a refused drop is shown at the top of the window of the owner that refused, with the grid named
- [ ] #3 Under each owner, character or mule, the lines of free cells and of the room left per item size are shown
- [ ] #4 The title of an owner window names the owner (portrait, class, level, Mule badge) and opens one list with the active characters, the mules and the shared stashes
- [ ] #5 The two owners shown are remembered per game mode from one launch to the next
- [ ] #6 One strip under the header holds the sub-tabs on the left, the help line and the selection bar; the bar is always in place, its buttons disabled when nothing is picked
- [ ] #7 A picked item keeps its outline and gets a tick in the corner of its tile and a lit background
- [ ] #8 The buffer window says in one short line that the items set aside stay in their save, and the drop hint is always visible
- [ ] #9 When exactly one other owner is shown, the selection bar has a second button that moves the picked items to that owner
- [ ] #10 A shared stash shown as an owner has a row of tabs with one grid shown, and the free cells per tab
- [ ] #11 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [ ] #12 The transfer is in the middle and the favourites are at the bottom over the full width; the two owners use the height left
- [ ] #13 The card of an item floats, rounded and movable, closes during a drag, and shows no copies; the item it describes has a gold highlight, no blue outline; no card column
- [ ] #14 The entries of the buffer and of the favourites strip have rounded corners
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 groma scan and groma lint run after the merge and reported
- [ ] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 1 | 2 | frontend-developer | freeSpace.ts: free cells of any grid (a stash tab) | - | - | In progress |
| 1 | 3 | frontend-developer | shownOwners.ts: owners shown remembered per game mode and per side, in the browser | - | - | To do |
| 1 | 4 | frontend-developer | MoveSelectionBar: prop that keeps it in place, buttons disabled without a selection | - | - | To do |
| 1 | 1 | frontend-developer | Keys of the new texts, in English and in French, from the mockup | - | - | To do |
| 2 | 6 | frontend-developer | OwnerPanel split: OwnerPicker (three controls), OwnerTitle (portrait, class, level, Mule badge) | - | - | To do |
| 2 | 11 | frontend-developer | Buffer: note line, permanent drop hint, Empty the buffer at the bottom, list over the height | - | - | To do |
| 2 | 12 | frontend-developer | Favourites as a strip over the full width, folded by default | - | - | To do |
| 3 | 5 | frontend-developer | Second button of the selection bar: opens Move to on the owner shown opposite | - | - | To do |
| 3 | 8 | frontend-developer | Shared stash: row of tabs, one grid, free cells per tab; a hovered tab opens during a drag | - | - | To do |
| 3 | 7, 9, 10 | frontend-developer | Free room under the title of a character; refusals and warnings at the top of the target owner; owners read again at the mount and at a change of mode | - | - | To do |
| 4 | 13, 14, 15 | frontend-developer | Strip (sub-tabs, help, selection bar); layout owner, buffer, owner, favourites below, card column removed; cells from 24 to 34 px that follow the window | - | - | To do |
| 5 | 16, 17 | frontend-developer | Item described in gold, card closed at the start of a drag; floating cards on the shared base, opened by the hover, kept by the pin | - | - | To do |
| 6 | 18 | writer, doc-reviewer | Documents: frontend-item-move.md, ui-design.md 7.8, functional-specification.md, frontend.md, testing.md; wording review | - | - | To do |
| 6 | 19 | orchestrator | Screenshots at 1440 x 900, 1100 px and 3840 x 2160 against the mockup | - | - | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions of 2026-12-22 on the mockups (doc/design/, shared base in doc/design/common/README.md):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Layout: the transfer in the middle, the favourites at the bottom over the full width, the owner choice as before | user |
| 2026-12-22 | The floating card of an item has the rounded look and is movable. The entries of the buffer and of the favourites strip are rounded | user |
| 2026-12-22 | Open point: the floating card shows no copies in the mockup; the user has not decided whether it keeps them | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Closed: the floating card of an item shows no copies in this tab, as the mockup draws it | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |

Decisions at the launch (answers of the user to the questions of the audit, dialog of 2026-12-22; task started on 2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | The owner is chosen by three controls and the window has a title band as the mockup (criterion 4 to reword at the end) | user |
| 2026-12-22 | The second button of the selection bar opens Move to on the other owner; no new placement rule | user |
| 2026-12-22 | The hover opens the card of an item, the pin keeps it, the next hover opens another one; a click still picks the item | user |
| 2026-12-22 | The cells go from 24 to 34 px with the window, on top of the page zoom | user |
| 2026-12-22 | Other points of the audit (texts of the mockup translated, no folding at 1100 px, the other owner is the one shown that holds no picked item, warnings at the top of the target owner, a hovered stash tab opens during a drag, the fold of the favourites kept and folded by default): the recommendation of the audit is taken | orchestrator, told to the user |
| 2026-12-22 | Open point: the floating card shows no copies in the mockup; criterion 13 says no copies: the card of this tab shows no copies block | orchestrator, from criterion 13 |
| 2026-12-23 | A card never moved that grows must stay in the window here too (left by TASK-105 for this tab) | orchestrator |
<!-- SECTION:NOTES:END -->
