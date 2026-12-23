---
id: TASK-178
title: 'Overlay study: can a run be recognised from the save writes'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:26Z'
updated_date: '2026-12-23T22:14:14Z'
labels:
  - backend
milestone: m-13
dependencies: []
references:
  - doc/design/overlay-v1-mockup/README.md
type: spike
ordinal: 186000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user wants the run counter of a session guessed from the saves, since nothing is read from the game. Nobody knows yet whether a save write tells a game exit from a periodic save. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The study says what changes in a .d2s between two writes of the same session and between two games, from reference saves or copies
- [ ] #2 It says whether a game exit can be told from a periodic save, with which fields and how reliably
- [ ] #3 It ends with a recommendation the user validates: automatic count, proposed count to confirm, or manual count only
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | read-only study: fields of a .d2s that change between two writes and between two games (d2r-save parser, reference saves), what the scan already knows of a write; findings and recommendation written into the notes of the task, no feature code | none (notes only) | not needed | in progress |
| 2 | 2 | orchestrator | conclusion put to the user by the question dialog | | | to do |
<!-- SECTION:PLAN:END -->
