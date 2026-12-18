---
id: TASK-76
title: >-
  Softcore and hardcore: a mode of the application, no item exchange between the
  two
status: To Do
assignee: []
created_date: '2026-12-18T15:28:16Z'
updated_date: '2026-12-18T15:32:51Z'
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
Two parts, one task.

1. No exchange. The game never lets a softcore character and a hardcore character exchange items: each mode has its own characters and its own shared stash. The item move of the application does not check it today: it can move an item from a softcore character or stash to a hardcore one and back. Refuse every move whose origin and destination are not of the same mode, through the move buffer included.

2. A mode of the application. A selector softcore / hardcore, at the level of the whole application, decides what is shown: characters, shared stashes, search, counts of copies, move buffer. One mode at a time, so that the destinations of the other mode are never offered; the refusal by the backend stays, as the safety net.

Known today: the scan reads the hardcore flag of a character, its 'died' flag, and the mode of a shared stash (from its file name); neither the move nor the search uses them. No hardcore save among the reference saves: the user offers to create a hardcore character (which also gives the hardcore shared stash file, and the hardcore Chronicle left unverified in TASK-25).

Open points: what the game does with the save of a hardcore character that died (see the notes), and from it whether such a character can still be the origin or the destination of a move; the wording of the refusal; where the selector sits in the header and how the mode is remembered.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A move between a softcore character and a hardcore character is refused, in both directions, and neither save is modified
- [ ] #2 A move between a character and the shared stash of the other mode is refused, in both directions
- [ ] #3 A move between the softcore shared stash and the hardcore shared stash is refused, in both directions
- [ ] #4 An item put into the move buffer from one mode cannot be dropped into the other mode
- [ ] #5 The preview of a move gives the same refusal as the move itself, with its own error code and a text in English and in French
- [ ] #6 Moves inside one mode (character, its stash, the shared stash of its mode) work as before
- [ ] #7 Each refusal writes its line in the log (Move refused, with the code), checked by a test
- [ ] #8 business-rules.md, rules-implementation.md, functional-specification.md, api.md, openapi.yaml, frontend-item-move.md and the user guide describe the rule; golden files up to date
- [ ] #9 A selector softcore / hardcore of the application shows one mode at a time: characters, shared stashes, search and its counts of copies only hold the saves of the mode chosen; there is no position mixing the two
- [ ] #10 The selector is hidden while the saves hold a single mode, and the application then shows that mode
- [ ] #11 Each mode has its own move buffer: changing the mode loses nothing and shows the buffer of the mode chosen
- [ ] #12 The mode chosen is kept from one opening of the application to the next
- [ ] #13 The mode is a parameter of the routes that list or search, described in api.md and openapi.yaml, with golden files up to date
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
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | A selector of mode at the level of the application replaces the filter of the search first asked for | user, on the orchestrator's advice |
| 2026-12-18 | The selector is hidden while no hardcore save exists | user |
| 2026-12-18 | Two positions only, softcore or hardcore: no view mixing the two | user |
| 2026-12-18 | One move buffer per mode | user |
| 2026-12-18 | Dead hardcore character: the user expects its save to disappear and asked to check. Not settled: a web search gave no official answer. What the repository shows: the save format has a 'died' flag (0x08 of the character flags, read by d2r-save character.rs) and the character list already shows a badge Hardcore and dead, which only makes sense if the file of a dead hardcore character stays in the folder. To verify on a real hardcore character before deciding the rule | orchestrator |
<!-- SECTION:NOTES:END -->
