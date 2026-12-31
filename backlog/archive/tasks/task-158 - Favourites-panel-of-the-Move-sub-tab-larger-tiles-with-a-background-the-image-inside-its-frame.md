---
id: TASK-158
title: >-
  Favourites panel of the Move sub-tab: larger tiles with a background, the
  image inside its frame
status: Done
assignee: []
created_date: '2026-12-23T13:12:12Z'
updated_date: '2026-12-23T13:29:29Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 166000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23, with a screenshot of the Favourites panel of the Move sub-tab (FavouritesPanel, list Mercenaires, French interface, wide screen). Three points: 1. the image of a tall item (a polearm: Infinity, Pride) goes out of its frame, above and below the tile; 2. the tiles are to be slightly larger; 3. the tiles are to have a background (today they only have a thin outline over the texture of the window). Default taken by the orchestrator, to show to the user on a screenshot: the background is the one the other item rows of the application already use, and the tile grows by a few pixels in height so that a tall image fits scaled inside its frame.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The image of an item never goes out of its frame in a tile of the panel, whatever the size of the item (1x1 to 2x4)
- [x] #2 The tiles of the panel are slightly larger than before and have a background that sets them off from the window
- [x] #3 The texts of a tile (name, owner, place, x2 mark) stay readable and cut with an ellipsis when too long
- [x] #4 The look is described in ui-design.md and a test guards the frame of the image
- [x] #5 The tiles of the buffer panel of the Move sub-tab get the same three changes (image inside its frame, slightly larger, a background)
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
| Wave | # | Agent | Content | Commits | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Tiles of the buffer and of the favourites panel: 72 px high, padding 5 x 8, background `--panel-2`, frame of the image 40 px wide and at most 60 px high, written once in `.tile-grid` of `style.css` | 9e2c4f46 | PASS on edbe13c8 (main merged): 3666 tests in 154 files, 100% lines (4577) and branches (3500), build OK | Done |
| 1 | review | doc-reviewer, frontend-developer | Wording of two documents, three facts corrected | 61554384, cbdfec8e | doc_links: 0 problems | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23, user: the same for the buffer panel.

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The image must stay inside, the tiles slightly larger, with a background; the same for the buffer panel | user |
| 2026-12-23 | Background `--panel-2` (already used by hovered rows, contrast of the texts guarded at 7:1), `--panel-3` on hover | developer, accepted by the orchestrator, shown to the user on a screenshot |
| 2026-12-23 | Tiles of the favourites panel 12 px wider (212 to 262 px) so that the text keeps its room; in the buffer, whose width does not change, the text loses 12 px | developer, accepted by the orchestrator, to show to the user |
| 2026-12-23 | The tiles of the dialog Move to use the same component and are left as they were (64 px, no background) | developer, accepted by the orchestrator, to show to the user |

Cause of the overflow: the frame of a four-row item was 64 px high in a tile that offered 54 px.

Checks: screenshot at 1440 x 900 of the favourites panel with four tall items (images inside, background visible); the buffer tiles not seen on screen (same rule, empty buffer on the test server); backend not touched; Definition of Done 3 left unchecked: screenshots of the user guide redone by TASK-147. Groma after the merge: 29 findings, 29 accepted, 0 new, 0 stale lines.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The tiles of the buffer and of the favourites panel of the Move sub-tab are larger, have a background, and keep the image of a tall item inside. Merge commit 8b43473e on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
