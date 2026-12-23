---
id: TASK-158
title: >-
  Favourites panel of the Move sub-tab: larger tiles with a background, the
  image inside its frame
status: To Do
assignee: []
created_date: '2026-12-23T13:12:12Z'
updated_date: '2026-12-23T13:12:58Z'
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
- [ ] #1 The image of an item never goes out of its frame in a tile of the panel, whatever the size of the item (1x1 to 2x4)
- [ ] #2 The tiles of the panel are slightly larger than before and have a background that sets them off from the window
- [ ] #3 The texts of a tile (name, owner, place, x2 mark) stay readable and cut with an ellipsis when too long
- [ ] #4 The look is described in ui-design.md and a test guards the frame of the image
- [ ] #5 The tiles of the buffer panel of the Move sub-tab get the same three changes (image inside its frame, slightly larger, a background)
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
2026-12-23, user: the same for the buffer panel.
<!-- SECTION:NOTES:END -->
