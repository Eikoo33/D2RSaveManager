---
id: TASK-119
title: Transfer tab laid out as in its mockup
status: Done
assignee: []
created_date: '2026-12-21T16:16:55Z'
updated_date: '2026-12-23T09:54:43Z'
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
- [x] #1 At 1100 px of width no half of the tab scrolls sideways
- [x] #2 Under each owner, character or mule, the lines of free cells and of the room left per item size are shown
- [x] #3 The two owners shown are remembered per game mode from one launch to the next
- [x] #4 One strip under the header holds the sub-tabs on the left, the help line and the selection bar; the bar is always in place, its buttons disabled when nothing is picked
- [x] #5 A picked item keeps its outline and gets a tick in the corner of its tile and a lit background
- [x] #6 The buffer window says in one short line that the items set aside stay in their save, and the drop hint is always visible
- [x] #7 When exactly one other owner is shown, the selection bar has a second button that moves the picked items to that owner
- [x] #8 A shared stash shown as an owner has a row of tabs with one grid shown, and the free cells per tab
- [x] #9 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [x] #10 The transfer is in the middle and the favourites are at the bottom over the full width; the two owners use the height left
- [x] #11 The card of an item floats, rounded and movable, closes during a drag, and shows no copies; the item it describes has a gold highlight, no blue outline; no card column
- [x] #12 The entries of the buffer and of the favourites strip have rounded corners
- [x] #13 The message of a refused drop is shown at the top of the window of the owner that refused, and the grid concerned writes refused here next to its title
- [x] #14 The title of an owner window names the owner (portrait, class, level, Mule badge), under three controls that choose an active character, a mule or a shared stash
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
| 1 | 2 | frontend-developer | `gridSpace`: free cells of one grid | 5f92931a | PASS on 7892f909 (second pass): 3175 tests, 100% | Done |
| 1 | 3 | frontend-developer | `shownOwners.ts`: owners remembered per game mode and side | ba505600 | PASS on 7892f909 | Done |
| 1 | 4 | frontend-developer | `MoveSelectionBar` always in place, buttons disabled without a selection | 3ddaa676 | PASS on 7892f909 | Done |
| 1 | 1 | frontend-developer | Texts of the tab (en, fr) | f08c366c | PASS on 7892f909 | Done |
| 2 | 6 | frontend-developer | `OwnerPanel` split: `OwnerPicker`, `OwnerTitle` | 90b8bd28 | PASS on 7892f909 | Done |
| 2 | 11 | frontend-developer | Buffer: note, invitation always visible, list that scrolls | 080af4e2 | PASS on 7892f909 | Done |
| 2 | 12 | frontend-developer | Favourites strip on one row over the full width | 7892f909 | PASS on 7892f909 | Done |
| 3 | 5 | frontend-developer | Second button that moves to the other owner | ae9e720b, fd794f6b, bd2be1a7 | PASS on bd2be1a7: 3224 tests, 100% | Done |
| 3 | 8 | frontend-developer | Shared stash as a row of tabs, free cells per tab (`StashTabs`) | 0227a322 | PASS on bd2be1a7 | Done |
| 3 | 7 | frontend-developer | Free room under the title of a character | 1f02bf3f | PASS on bd2be1a7 | Done |
| 3 | 10 | frontend-developer | Owners read at mount, remembered at each choice, per game mode | f450cda4 | PASS on bd2be1a7 | Done |
| 3 | 9 | frontend-developer | Refused drop at the top of the owner, "refused here" on the grid title | 02334be4 | PASS on bd2be1a7 | Done |
| 4 | 13 | frontend-developer | One strip: sub-tabs, help, selection bar | 6ab1cb95 | PASS on db332e4e: 3230 tests, 100% | Done |
| 4 | 14 | frontend-developer | Owner, buffer, owner, favourites under them, height filled, card column removed | dfc49de0, db332e4e | PASS on db332e4e | Done |
| 4 | 15 | frontend-developer | Cells that follow the width of the window | 6c89d947 | PASS on db332e4e | Done |
| 5 | 16 | frontend-developer | Item of the card marked in gold, card closed at the start of a drag | 8ffb3d70 | PASS on df9e5289: 3350 tests, 100% | Done |
| 5 | 17 | frontend-developer | Several floating cards on the shared base, opened by the hover | b7080328 | PASS on df9e5289 | Done |
| 5 | 18 | frontend-developer | Character in two columns: inventory, personal stash, cube | 5dcf3168 | PASS on df9e5289 | Done |
| 6 | merge | frontend-developer | main (TASK-118) merged into the branch | 534125de | PASS on df9e5289 | Done |
| 6 | fix | frontend-developer | Two columns side by side at 1440 px, free room without a frame | 3cbd3023 | PASS on 3cbd3023: 3354 tests, 100% | Done |
| 6 | docs | frontend-developer, doc-reviewer | Documents, wording reviewed, 21 facts fixed after the review | df9e5289, 774edef2, 5c3d9446, 3c35e614, a81ac966, 395b9b92, 40f45ad6 | doc_links: 0 problems | Done |
| 7 | fix | frontend-developer | A floating card follows its item on a resize | 1944bdf1 | PASS on 1944bdf1 (second pass): 3361 tests in 136 files, 100% lines and branches, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | Three controls to choose an owner and a title strip as the mockup; fold of the favourites strip kept | user |
| 2026-12-23 | Refused drop as the mockup: "refused here" next to the grid title, the message gives the reason without naming the grid (criterion 2 reworded) | user |
| 2026-12-23 | Character in the Transfer tab: two columns, inventory then personal stash then cube on the right | user |
| 2026-12-23 | "Move to {owner}" is absent, not disabled, when nothing is picked | developer, kept by the orchestrator, to show to the user |
| 2026-12-23 | A pinned card stays open during a drag; only the unpinned one closes | developer, kept by the orchestrator, to show to the user |
| 2026-12-23 | Each tab of a shared stash writes its number of free cells next to its name | developer, to show to the user |
| 2026-12-23 | Cells of 29 px at 1440 px (the largest that keeps the two columns side by side), 24 px at 1100 px in one column | orchestrator |
| 2026-12-23 | The help of the free room is written once for both sides; the block has no frame in this tab | orchestrator, from the mockup |
| 2026-12-23 | User guide left to TASK-147 | orchestrator |

Known limits

| Limit | Where it goes |
|---|---|
| A card does not follow its item while a window scrolls; two shifted cards lose their horizontal shift after a follow | shared base `floatingCards.ts`, to plan |
| A card opened by the hover takes the focus when its tile already had it | shared base |
| Random failures of front tests on WSL (one per pass at most, never twice the same) | TASK-152 |

Checks

| Check | Result |
|---|---|
| frontend-test-runner on 1944bdf1 (code of the merge 129933c4, same tree) | PASS at the second pass: 3361 tests, 136 files, 100% lines and branches, ledger empty, build OK; first pass: one random failure in CollectionWall.test.ts, not touched |
| Backend | not touched by the branch, last green unchanged |
| tools/doc_links.py on main after the merge | 0 problems |
| groma scan and lint after the merge | 30 findings, 30 accepted, 0 new |
| Screenshots at 1440 x 900 and 1100 x 800 | three windows, two columns at 1440, one at 1100 without sideways scroll, shared stash tabs, floating card on hover |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Transfer tab laid out as its mockup: owner, buffer, owner at the height of the window, the favourites strip under them, one strip with the sub-tabs, the help and the selection bar, owners remembered per game mode, shared stash as a row of tabs, refused drop shown at the top of the owner, floating cards opened by the hover. Merge commit 129933c4 on main. Ships in release 1.8. The user guide follows in TASK-147.
<!-- SECTION:FINAL_SUMMARY:END -->
