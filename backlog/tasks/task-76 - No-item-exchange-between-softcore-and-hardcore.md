---
id: TASK-76
title: No item exchange between softcore and hardcore
status: To Do
assignee: []
created_date: '2026-12-18T15:28:16Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-9
dependencies: []
type: feature
ordinal: 84000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The game never lets a softcore character and a hardcore character exchange items: each mode has its own characters and its own shared stash. The item move of the application does not check it today: it can move an item from a softcore character or stash to a hardcore one and back. Refuse every move whose origin and destination are not of the same mode, through the move buffer included.

Known today: the scan reads the hardcore flag of a character and the mode of a shared stash (from its file name); the move does not use them. No hardcore save among the reference saves: the user offers to create a hardcore character (which also gives the hardcore shared stash file).

Open points to settle with the user when the task starts: a dead hardcore character (source only, or no move at all), the wording of the refusal, whether the interface hides the destinations of the other mode or shows them disabled with the reason.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A move between a softcore character and a hardcore character is refused, in both directions, and neither save is modified
- [ ] #2 A move between a character and the shared stash of the other mode is refused, in both directions
- [ ] #3 A move between the softcore shared stash and the hardcore shared stash is refused, in both directions
- [ ] #4 An item put into the move buffer from one mode cannot be dropped into the other mode
- [ ] #5 The preview of a move gives the same refusal as the move itself, with its own error code and a text in English and in French
- [ ] #6 The interface does not offer a destination of the other mode as a valid one, and says why
- [ ] #7 Moves inside one mode (character, its stash, the shared stash of its mode) work as before
- [ ] #8 Each refusal writes its line in the log (Move refused, with the code), checked by a test
- [ ] #9 business-rules.md, rules-implementation.md, functional-specification.md, api.md, openapi.yaml, frontend-item-move.md and the user guide describe the rule; golden files up to date
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
