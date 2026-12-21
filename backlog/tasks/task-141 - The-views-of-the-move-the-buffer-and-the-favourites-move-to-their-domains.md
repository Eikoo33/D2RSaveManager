---
id: TASK-141
title: The views of the move, the buffer and the favourites move to their domains
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:41Z'
updated_date: '2026-12-21T18:49:33Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
type: refactor
ordinal: 149000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T9 (links models -> item_move, models -> favourites): models/buffer.rs (397 lines) and models/item_move.rs (683) go to item_move/, models/favourites.rs (175) goes to favourites/. Public paths change in d2r-http (BufferView, MoveAnswer, SeriesAnswer, SeriesItemAnswer, FavouritesView, BufferedFavourites, FavouritesBufferResult). Once this task and the other eight cuts are merged, the ledger of the layers gate is empty and the cycle is gone.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The three files are in item_move and favourites, and models cites neither
- [ ] #2 The lines of this cut are removed from the ledger of the layers gate
- [ ] #3 data-model.md names the moved DTOs at their new place
- [ ] #4 The golden files and openapi.yaml are unchanged, and the test names of d2r-app are the same as before, apart from their module path
- [ ] #5 architecture.md (tree, tables, diagrams), the procedures and llm.md name the moved items at their new place (checked with grep on the names touched)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
