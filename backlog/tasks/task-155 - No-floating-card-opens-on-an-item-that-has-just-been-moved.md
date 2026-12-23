---
id: TASK-155
title: No floating card opens on an item that has just been moved
status: Done
assignee: []
created_date: '2026-12-23T12:12:39Z'
updated_date: '2026-12-23T15:13:43Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 163000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23: when an item is moved, its floating card must not open at the arrival. Today the card opens on hover (hover() of MoveView.vue calls open of useFloatingCards), so after a drop the pointer rests on the moved item and its card opens. Expected: after a move, no card opens on the moved item until the pointer leaves it and comes back, or the user clicks it. Scope: every place where an item is moved by a drag or a button and the card opens on hover (Transfer panels and buffer, character sheet). Open points to ask at the start: none known; default taken by the orchestrator: the card opens again at the next entry of the pointer. To start after TASK-129 is merged (same files).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After an item is dropped at its place in the Transfer tab, no floating card opens on it while the pointer stays on it
- [x] #2 The card of the moved item opens again when the pointer leaves the item and comes back, or on a click
- [x] #3 The same holds for a move into or out of the buffer and for a move made from the character sheet
- [x] #4 A pinned card open before the move stays open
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
| 1 | 1 | frontend-developer | `justMoved(items)` of `useHoverCards`: `hover` ignores the items just moved, found by owner, place, cell and content; a `mousemove` elsewhere lifts the rule; called by `MoveView` at the drop and at the answer of the move, and by `ItemMoveDialog` after a series | 8835275a / merge of main 5a03888e | PASS on 5a03888e: 3680 tests in 154 files, 100% lines (4594) and branches (3506), build OK | Done |
| 2 | review | doc-reviewer | Wording of frontend (section Items just moved, diagram checked) and functional-specification; architecture, frontend-item-move and ui-design read | a717ebc1 | documents only | Done |
| 3 | 2 | frontend-developer | Six facts of the review corrected in architecture, functional-specification and frontend | 0fbb7f9f / merge of main c6e4e61f, merge 31ab296f | PASS on c6e4e61f: 3722 tests in 155 files, 100% lines (4615) and branches (3540), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | When an item is moved, no floating card opens on it at its arrival | user |
| 2026-12-23 | The moved item is recognised by its owner, its place, its cell and its content hash, not by its id (the id of a compact or duplicate item can change after a write) | developer |
| 2026-12-23 | No timer: a move of the mouse on the view, outside the item at its new place, lifts the rule | developer |
| 2026-12-23 | A refused drop, a drop on its own place and an abandoned drag are not moves: the card opens as before | developer, to show to the user |
| 2026-12-23 | Character sheet and stash sheet: nothing to change, no card opens there on hover and the only move is Move to… (criterion 3 met by the dialog) | developer |

| Check | Result |
|---|---|
| Final runner | PASS on c6e4e61f (same tree as the merge 31ab296f, backlog aside): 3722 tests in 155 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Not checked | the behaviour with a real mouse in a browser (order of the mouse events after a drop): drop on a neighbour cell, into and out of the buffer, Move to… |
| Known limits | the pinned card of a compact or duplicate item still closes when it changes owner, as before; with the same owner on both sides the rule can be lifted too early when the mouse moves between the two rereads; a first hover can be ignored when the mouse comes straight onto the item without moving elsewhere in the view |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale |

Documents modified: functional-specification.md (EF-DEP-04), frontend.md (table, diagram, section Items just moved), frontend-item-move.md, ui-design.md, architecture.md, testing.md.

Definition of Done item 3 left unchecked: the user guide does not describe this hover; it is redone in TASK-147. Two code comments say drawn / shows where the documents now say read (`hoverCards.ts`, `MoveView.vue`): left as is.

Fix after the user's try with a real mouse (2026-12-23):

| Date | Finding or decision | By |
|---|---|---|
| 2026-12-23 | The user saw the rule work from the right panel to the left one only; it must hold for every way and for the buffer | user |
| 2026-12-23 | Cause: with the same owner on both sides, the first mouse move outside the item lifted the rule as soon as one panel had reread it (the left one is reread first); the rule also fell when the item arrived beside the pointer, as in the buffer | developer |
| 2026-12-23 | Fix: no mouse move counts before the item has arrived; then the rule falls once the pointer has been on the item and left it, or goes on another item | developer |

| Check | Result |
|---|---|
| Runner | PASS on d90a4643: 3740 tests in 155 files, 100% lines (4623) and branches (3548), build OK; two documents changed afterwards |
| Headless Chromium with a simulated mouse and a mocked API (developer) | old code: the card opens from left to right with the same owner on both sides; new code: no card at the arrival in every way tried; drop on the doll and Move to… tried in Vitest only |
| Merge | c4761fb7 on main (branch fix/no-card-after-move-all-ways); groma lint 29 findings, 29 accepted, 0 new |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In the Transfer tab, an item that has just been moved (drop on a grid or a doll, into or out of the buffer, Move to…) opens no floating card while the pointer stays on it; the card opens again once the pointer has left it. A refused move changes nothing and a pinned card stays open. Merge commit 31ab296f on main. Ships in release 1.8. To try with a real mouse.
<!-- SECTION:FINAL_SUMMARY:END -->
