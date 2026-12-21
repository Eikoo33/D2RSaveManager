---
id: TASK-120
title: 'Study: undo of an item move from the Transfer tab'
status: To Do
assignee: []
created_date: '2026-12-21T16:16:59Z'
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
- [ ] #1 The study says whether an undo is possible without a change of the API, and what a change would be otherwise
- [ ] #2 The cases where the undo cannot be offered are listed, each with what the user sees
- [ ] #3 The user chose a form (button in the message, list of the last moves, or nothing), and the choice is a Backlog task or a recorded refusal
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
