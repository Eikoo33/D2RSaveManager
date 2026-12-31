---
id: TASK-120
title: 'Study: undo of an item move from the Transfer tab'
status: Done
assignee: []
created_date: '2026-12-21T16:16:59Z'
updated_date: '2026-12-23T16:18:17Z'
labels:
  - frontend
  - backend
milestone: m-11
dependencies: []
type: spike
ordinal: 128000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the review of the Transfer tab (TASK-108, finding 12): after a move, nothing lets the user go back; the item is dragged back by hand to a cell to remember. The mockup shows an Undo button in the message of the move. The user asked on 2026-12-21 for a study before any decision. To check: whether the front end can move the item back without a change of the API (the origin is known at the drag, the answer of the move gives the new place, but the id of an item changes with its owner, so the item must be found again after the reread); what happens for a move of several items, for a move to a shared stash, and when the game or another move changed the saves in between. Other form proposed: a short list of the last moves with Put back. It is a study: its result is a proposal and a follow-up task, not code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The study says whether an undo is possible without a change of the API, and what a change would be otherwise
- [x] #2 The cases where the undo cannot be offered are listed, each with what the user sees
- [x] #3 The user chose a form (button in the message, list of the last moves, or nothing), and the choice is a Backlog task or a recorded refusal
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Result of the study (2026-12-23, read-only, nothing run):

| Point | Finding |
|---|---|
| Undo without a change of the API | possible for the common case: one item dropped with the mouse. It is a second move in the other direction through `POST /api/items/move`, with every check of the backend |
| What the front end knows | the origin at the drag (`Dragged` of `MoveView.vue`: id, content hash, owner, location, x, y); the arrival from the answer of the move (location, x, y, content hash; no id, no owner) |
| Id of the item | an id of 8 hexadecimal digits follows the item everywhere; only an id that holds a `#` (duplicate, compact item) changes, and the interface already finds such an item again by its place (`idAt`, `justMoved`) |
| Cell of origin taken meanwhile | the backend refuses (`ItemMoveError::Cell`), nothing is written |
| Not a true roll-back | the graft puts the item at the end of its list, so the file does not get its former bytes back |
| The `.bak` copy | it is unique per save: the undo replaces the copy made before the move by the one made after it |
| Button | the messages can already carry one (`ToastAction` of `store.ts`) |

| Case | Undo offered? |
|---|---|
| Move to… (several items) | no |
| To or from a shared stash | yes, except a hidden item taken out of a shared stash (RG-DEP-18 refuses its return) |
| Item that came from the buffer | to decide at the start of TASK-166 |
| Return to an equipment slot with warnings | to decide at the start of TASK-166 |
| Game started, saves changed, another move since | the backend refuses, nothing is written; only the last move can be undone |
| Refused move | no button |

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Form chosen: an Undo button in the message of the move, for the drop of one item, without a change of the API | user |
| 2026-12-23 | The message stays 10 seconds when it carries Undo | user |
| 2026-12-23 | When the cell of origin is taken, the undo is refused and says so | user |

Follow-up task: TASK-166.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Study done: a move can be undone without a change of the API, by a second move in the other direction, for the drop of one item. The user chose an Undo button in the message of the move, shown 10 seconds, refused when the cell of origin is taken. It is the Backlog task TASK-166. No code in this task.
<!-- SECTION:FINAL_SUMMARY:END -->
