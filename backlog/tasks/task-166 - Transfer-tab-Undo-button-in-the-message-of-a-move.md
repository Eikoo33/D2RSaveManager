---
id: TASK-166
title: 'Transfer tab: Undo button in the message of a move'
status: In Progress
assignee: []
created_date: '2026-12-23T16:17:48Z'
updated_date: '2026-12-23T16:20:19Z'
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
- [ ] #1 After the drop of one item in the Move sub-tab, the message of the move carries an Undo button and stays 10 seconds instead of 4.5
- [ ] #2 Undo moves the item back to its owner, place and cell (or slot) of origin through the move route, and the two panels reread
- [ ] #3 When the cell of origin was taken meanwhile, nothing is written and a message says that the place of origin is taken
- [ ] #4 Any other refusal of the undo (game running, item changed) shows as a refused drop does and writes nothing
- [ ] #5 No Undo button after Move to… nor after a refused move, and none for a hidden item taken out of a shared stash
- [ ] #6 Only the last move can be undone: a new move replaces the offer
- [ ] #7 functional-specification.md (EF-DEP), business-rules.md, frontend-item-move.md and ui-design.md describe the undo and the cases without it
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
Answers of the user at the launch (dialog, 2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | An item that came from the buffer has the Undo button: it goes back to its place of origin and does not go back into the buffer | user |
| 2026-12-23 | A return to an equipment slot is done even when the preview gives warnings (level, strength): the item was there before the move | user |
| 2026-12-23 | Every item is covered from the first version, the items whose id holds a # included (found again by their place) | user |
<!-- SECTION:NOTES:END -->
