---
id: TASK-166
title: 'Transfer tab: Undo button in the message of a move'
status: Done
assignee: []
created_date: '2026-12-23T16:17:48Z'
updated_date: '2026-12-23T16:49:21Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: feature
ordinal: 174000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Result of the study TASK-120. After a move nothing lets the user go back. Chosen form (user, dialog of 2026-12-23): an Undo button in the message of the move, as in the mockup doc/design/transfer-tab-mockup, without a change of the API. The undo is a second move in the other direction, through the same route and the same checks; it does not restore a file. The front end knows the origin at the drag (Dragged of MoveView.vue) and the arrival from the answer of the move; an item whose id holds a # (duplicate, compact item) is found again by its place after the reread (idAt of MoveView.vue, justMoved of hoverCards.ts). The messages can already carry a button (ToastAction of store.ts). Open points to ask at the start: an item that came from the buffer (no button, or back to its place without going back into the buffer); a return to an equipment slot whose preview gives warnings (undo anyway, or refuse); the items whose id holds a # (covered from the first version, or left without a button). Note of the study: the .bak copy of a save is unique, so the undo replaces the copy made before the move by the one made after it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After the drop of one item in the Move sub-tab, the message of the move carries an Undo button and stays 10 seconds instead of 4.5
- [x] #2 Undo moves the item back to its owner, place and cell (or slot) of origin through the move route, and the two panels reread
- [x] #3 When the cell of origin was taken meanwhile, nothing is written and a message says that the place of origin is taken
- [x] #4 Any other refusal of the undo (game running, item changed) shows as a refused drop does and writes nothing
- [x] #5 No Undo button after Move to… nor after a refused move, and none for a hidden item taken out of a shared stash
- [x] #6 Only the last move can be undone: a new move replaces the offer
- [x] #7 functional-specification.md (EF-DEP), business-rules.md, frontend-item-move.md and ui-design.md describe the undo and the cases without it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | `moveUndo.ts` (the offer of the last move, its end), `toast` of `store.ts` returns its id, Undo button in the message of a drop of `MoveView.vue`, undo as a second move, refusals and their place, `ItemMoveDialog.vue` ends the offer, texts `itemMove.undo`, `itemMove.undone`, `itemMove.originTaken`, documents | 70e2ef60, ed56317d, 12361a46, 9319b1c1, f9480cb1, 44fad1a1 / merge of main e7a63732 | PASS on e7a63732: 3925 tests in 161 files, 100% lines (4791) and branches (3663), ledger empty, build OK | Done |
| 2 | review | doc-reviewer (two) | Wording of business-rules.md, functional-specification.md, rules-implementation.md, frontend-item-move.md, ui-design.md; nine facts sent back to the developer | c1ac0532, 05000747 | documents only | Done |
| 2 | 2 | frontend-developer | The offer ends with its message: a click on Undo during the fade of the toast, after the 10 seconds, does nothing (seen red) | ee5c2374 / merge e2fd5770 | PASS on 05000747: 3927 tests in 161 files, 100% lines (4793) and branches (3665), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Answers of the user at the launch (dialog, 2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | An item that came from the buffer has the Undo button: it goes back to its place of origin and does not go back into the buffer | user |
| 2026-12-23 | A return to an equipment slot is done even when the preview gives warnings (level, strength): the item was there before the move | user |
| 2026-12-23 | Every item is covered from the first version, the items whose id holds a # included (found again by their place) | user |

Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The button is shown at once; an item whose id changes with the drop (duplicate, compact item) is found again by its place at the click | developer, shown to the user |
| 2026-12-23 | The offer ends at the next message, at the next drop, when Move to… opens, at a change of game mode and at the end of the 10 seconds | developer, shown to the user |
| 2026-12-23 | A drop out of a shared stash reads that stash again to know whether the item is hidden; when this reading fails the drop is refused with its reason | developer, shown to the user |
| 2026-12-23 | A refused undo says "its place of origin is taken" for a cell, and for an equipment slot when a shown side holds the item on it; otherwise the message of the server is shown | developer |
| 2026-12-23 | The undo unticks the item | developer |

| Changed behaviour | Before | After |
|---|---|---|
| Message of a done drop | 4.5 seconds, no button | 10 seconds with Undo (4.5 seconds and no button for a hidden item taken out of a shared stash) |
| Drop out of a shared stash | the stash is not read again | the stash is read again; a failed reading refuses the drop |

| Check | Result |
|---|---|
| Final runner | PASS on 05000747, head of the branch merged: 3927 tests in 161 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Facts found by the reviewers | nine, all right, all fixed: the rank of the item after an undo (unchanged inside one list, last from a list to another), the three cases of a taken place of origin, the place of the refusal, the exception of the hidden item, the click on Undo that clears the refusal, the failed reading in the diagram, the duration without a button, the order of the cases, the click during the fade |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 28 findings, 28 accepted, 0 new, 0 stale |

Not proved: every test mocks the API; no undo was done against a real server by the orchestrator. The build of the branch is served on a test server for the user to try. Case left out of the specification: when the item on the slot of origin has the same fingerprint as the moved item, the message of the server is shown. The notes of TASK-120 say the item goes "at the end of its list" without the case of a move inside one list; business-rules.md now gives both cases.

Documents modified: functional-specification.md (EF-DEP-07), business-rules.md, rules-implementation.md, frontend-item-move.md (diagram), frontend.md, ui-design.md, architecture.md, api.md, testing.md, transfer-tab-mockup/README.md. Definition of Done item 3: the user guide is updated by TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
After a drop in the Move sub-tab, the message carries an Undo button for 10 seconds. The undo is a second move through the same route: it puts the item back at its owner, place and cell or slot of origin, and is refused with its reason when the place is taken. No change of the API. Merge commit e2fd5770 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
