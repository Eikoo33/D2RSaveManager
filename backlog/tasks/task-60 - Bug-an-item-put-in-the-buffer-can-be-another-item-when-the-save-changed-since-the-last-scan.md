---
id: TASK-60
title: >-
  Bug: an item put in the buffer can be another item when the save changed since
  the last scan
status: In Progress
assignee: []
created_date: '2026-12-17T18:23:24Z'
updated_date: '2026-12-17T18:24:36Z'
labels:
  - backend
milestone: m-4
dependencies: []
references:
  - backend/crates/d2r-app/src/item_move/buffer.rs
  - backend/crates/d2r-app/src/facade.rs
priority: high
type: bug
ordinal: 68000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of 1.4..main on 2026-12-17 (read in the code, not reproduced in the application). The API names an item by its game identifier, but the facade turns it into an order number from the snapshot of the last scan, and `BufferService::reference` (`item_move/buffer.rs`, around line 255) takes the item at that number in the file read again, without checking its identifier. If the game saved in between, another item enters the buffer, and can be moved later; a favourite list reports it under the name of the favourite. Both the single add and the favourite list go through this path.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Rust test where the file changed since the scan (the item at that number has another identifier) puts the wrong item in the buffer before the fix
- [ ] #2 An item put in the buffer, alone or through a favourite list, always carries the game identifier requested; otherwise it is refused and the buffer is unchanged for it
- [ ] #3 business-rules.md states the rule, and api.md and openapi.yaml are updated if an error code changes
- [ ] #4 cargo xtask verify --without-mutants is green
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
| 1 | R1 | rust-developer | BufferService: the item read in the file must carry the identifier seen by the scan | | | In progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | An item whose identifier differs is refused with the existing code ITEM_CHANGED and its text, like the move; no search elsewhere in the file | orchestrator |
<!-- SECTION:NOTES:END -->
