---
id: TASK-129
title: Favourites sub-tab laid out as in its mockup
status: Done
assignee: []
created_date: '2026-12-21T17:28:22Z'
updated_date: '2026-12-23T13:23:35Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
  - TASK-119
type: enhancement
ordinal: 137000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the Favourites sub-tab of the Transfer tab (TASK-126): 13 findings, decided by the user on 2026-12-21. Today the whole sub-tab scrolls as one page; nothing follows Put in the buffer but a toast of 4.5 s; a place is plain text; a not-found row is dimmed whole and explains nothing; adding from the search is silent; renaming has no visible way out; removing an entry cannot be undone. This task applies the decisions kept, on the graphic base of TASK-104 and with the strip of the Transfer tab (TASK-119). Mockups (static pages and screenshots): doc/design/favourites-mockup (t126.html, t126-star.html, t126.png, t126-star.png, narrow/, t126-detail.png, src/). Decisions: notes of TASK-126. Open points to ask at the start: the new texts (the help lines, the counts of a list, the note of a duplicated item, the causes of a not-found item, the foot sentence, Open Move, the toast with Undo), in English and in French; where the floating card goes for a row near the bottom and at 1100 px, where it covers the Add items window. To confirm first by a test: a list created while the filter of an item is on does not show. The visible Add button changes what the functional specification says of the result row (the whole row is the control): the requirement is updated. No change of a business rule nor of the API.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The sub-tab is three windows that fill the height and scroll alone: the lists, the open list, Add items; the actions stay in fixed feet
- [x] #2 The outcome of Put in the buffer stays in the foot of the list until closed, with a button that opens the Move sub-tab, and each row put shows that it is in the buffer
- [x] #3 Each found row has the buffer button of the Items tab, hidden where the buffer does not take the item
- [x] #4 A duplicated item says on its row that the first copy goes to the buffer
- [x] #5 The owner of a place is a link that opens its sheet on the item
- [x] #6 A not-found row keeps its text readable, gives the possible causes in one help line and has a visible button that removes it from the list
- [x] #7 A list shows its count of items and of items not found, and a disabled Put in the buffer has its reason written
- [x] #8 The Add items window names the list in its title and each result has a visible Add button; the row stays clickable
- [x] #9 Creating a list has a label above its field and a button named Create, in the fixed foot of the lists window
- [x] #10 Renaming a list has a Rename button, a cancel button and a help line, and a click elsewhere cancels
- [x] #11 The filter set by the star of an item names the item and has a text button that shows every list; creating a list under the filter clears it, and the new list shows
- [x] #12 Removing a found entry shows a message with Undo; removing a not-found entry asks a confirmation
- [x] #13 The floating card has the rounded look, can be moved, and does not list the other places of the item
- [x] #14 The feet of the list panels are aligned
- [x] #15 The item card floats next to the hovered row, as in the Move sub-tab: it stays until another row is hovered or it is closed, and can be pinned; a not-found row shows no card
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
| 1 | 1 | frontend-developer | Split without a change on screen, tests translated, shared fixture | 961357a5 to 2d85214b | PASS on 2d85214b: 3382 tests in 140 files, 100% | Done |
| 2 | 2-4 | frontend-developer | Three windows that fill the height (lists, open list, Add items), fixed feet, counts, creation and rename of a list | 1eeefa9d to 465e9048 | PASS on 465e9048: 3393 tests, 100% | Done |
| 3 | 5-7 | frontend-developer | Floating card beside the hovered row (shared base of the Transfer tab), rows with the buffer button, owner as a link, row not found | 8a90e4a8 to 4dd307fa | PASS on 4dd307fa: 3414 tests, 100% | Done |
| 4 | 8-10 | frontend-developer | Outcome of Put in the buffer in the window with Open Move, duplicate note, filter of an item (link of the star menu, clickable list names under a card) | 41f1c575 to 876c6da2 | PASS on 876c6da2: 3450 tests in 141 files, 100% | Done |
| 5 | 11-13 | frontend-developer | Add items window (title with the list, + Add, disabled without a list), Transfer strip with the help and the filter, narrow page | f2dbc11a to bf5f1c8f | PASS on bf5f1c8f: 3465 tests in 141 files, 100% | Done |
| 5 | API | rust-developer | `POST /api/favourites/{name}/items` takes an optional `position`; golden `favourites-add-at-position`, openapi, api.md | 72076e23, 91875ff5, merge 8e9eabb3 | GATES OK on 91875ff5: 3355 passed, 2 ignored; in-diff mutants: 0 missed | Done |
| 6 | 14 | frontend-developer | Undo: toast with an action for 4.5 s, the item goes back to its position | 92d3cd3c, da809605 | PASS on 39af64e0 | Done |
| 6 | 15 | frontend-developer | Documents: EF-FAV-07 and EF-FAV-08 created, Mermaid flow of the removal | ed12f10e, 9c5698d1, 468e5110 | doc_links: 0 problems | Done |
| 7 | merges | frontend-developer | main merged twice into the branch (Scans, Warlock, character sheet) | 40d9f705, 7c588e3a | PASS on 39af64e0 | Done |
| 7 | dead code | frontend-developer | Approved removals: `.centred-page` and `--page-width`, three text keys, `null` of `hover` and props `placeholder` / `exclude`, duplicate tooltip | e83bab93, b76ae3af, 4858cada, 9fa7e50e, 39af64e0 | PASS on 39af64e0: 3647 tests in 153 files, 100% lines (4578) and branches (3505), build OK; Rust GATES OK: 3362 passed, 2 ignored | Done |
| 8 | review | doc-reviewer (8), frontend-developer | Wording of eight documents reviewed, 38 facts checked against the code and corrected | 75ba9560, c5968b85 | doc_links: 0 problems | Done |
| 8 | fix | frontend-developer | A refusal no longer stays above another list, nor after a rename given up by an empty or unchanged name | ff49f82e, f6739a81 | PASS on f6739a81: 3654 tests in 153 files, 100% lines (4582) and branches (3504), ledger empty, build OK | Done |
| 9 | groma | frontend-developer, doc-reviewer (2) | After the merge 12b6b723 the groma lint found two duplicates between FavouritesView and MoveView (hover; rowOf / tileOf) and one stale accepted line. On the user decision they are fixed: one `useHoverCards` (hoverCards.ts) for both views, stale line removed | b66f57bc, 5d669dc7, 255e0e55, 4468e97e, merge 9ee35209 | PASS on 5d669dc7: 3663 tests in 154 files, 100% lines (4577) and branches (3500), build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions of 2026-12-22 on the mockups (doc/design/, shared base in doc/design/common/README.md):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The floating card of an item has the rounded look, is movable, and does not list the other places of the item | user |
| 2026-12-22 | The feet of the list panels are aligned | user |
| 2026-12-22 | In a narrow screen the lists of the card may take two lines (accepted) | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |

Decisions of 2026-12-23

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The filter of an item is kept, with two entries: a link in the menu of the star and the clickable list names under an item card | user |
| 2026-12-23 | The card follows the rule of the Transfer tab: it floats beside the row, stays until another row is hovered, can be pinned and moved (criterion 2 reworded) | user |
| 2026-12-23 | Placement of the card: the common rule of the floating cards | user |
| 2026-12-23 | Undo puts the item back at its place: the API takes a `position` | user |
| 2026-12-23 | The panel of the Move sub-tab keeps its brief message | user |
| 2026-12-23 | The three windows stay when there is no list | user |
| 2026-12-23 | Duplicate note hidden at 1300 px and under, as a tooltip on x2 | user |
| 2026-12-23 | Texts: those of the mockup, translated | user |
| 2026-12-23 | Both brief: the outcome leaves when another list opens, the Undo toast lasts 4.5 s | user |
| 2026-12-23 | Add items is a side window, in worn metal | user |
| 2026-12-23 | Dead code removed: `.centred-page` and `--page-width`; keys `moveView.hoverHint`, `itemMove.characters`, `chars.spaceFor`; `null` of `hover` and props `placeholder` / `exclude` of `ItemSearchPicker`; duplicate tooltip of the buffer button | user |
| 2026-12-23 | Two tests that only checked the removed class are deleted with it; a compact item is always refused by the search | developer, accepted by the orchestrator |
| 2026-12-23 | README l. 195 ("greyed") left: it is the copy of release note 1.5 | developer, accepted by the orchestrator |
| 2026-12-23 | The user guide is left to TASK-147 (it still says "the chosen list" and a card "on the right") | orchestrator |

Checks

| Check | Result |
|---|---|
| Final front runner | PASS on f6739a81: 3654 tests in 153 files, 100% lines (4582) and branches (3504), ledger empty, build OK |
| Rust runner | GATES OK on 39af64e0: 3362 passed, 0 failed, 2 ignored; the two openapi.yaml identical; backend not changed after it |
| Screenshots | 1440 x 900 and 1100 x 800 with a list; floating card beside the hovered row |
| Undo on a test server | with the backend of the branch, the removed item goes back to its position |
| Not checked | the look of the toast with its button (headless Edge passes its 4.5 s); the empty state, the filter, the rename and the row not found in a screenshot of the final build; the Mermaid flow rendered |
| Known, not treated | a refusal of an action still running on list A, arriving after list B is opened, shows above B (`toBuffer`, `removeEntry` of `FavouriteEntries.vue`); read in the code, not reproduced |
| doc_links | 0 problems |
| groma | first run after 12b6b723: 31 findings, 2 new, 1 stale; after the follow-up 9ee35209: 29 findings, 29 accepted, 0 new, 0 stale |

Documents modified: functional-specification.md (EF-FAV-07, EF-FAV-08 created; EF-FAV-01 to 06, RG-FAV-03), business-rules.md, api.md, openapi.yaml, data-model.md, architecture.md, configuration.md, frontend.md, frontend-item-move.md, frontend-character-sheet.md, ui-design.md, ui-design-character-sheet.md, testing.md, new-item-quality-or-field.md, README of the Favourites mockup.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Favourites sub-tab in three windows: the lists, the open list and Add items. Floating item card, buffer button per row, owners as links, outcome of Put in the buffer with Open Move, filter of an item, rename with its buttons, Undo that puts a removed item back at its position (API: optional position). Merge commit 12b6b723 (follow-up 9ee35209) on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
