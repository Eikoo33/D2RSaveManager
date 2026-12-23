---
id: TASK-161
title: >-
  Favourites sub-tab: rows with a background, sized so that the image stays
  inside
status: To Do
assignee: []
created_date: '2026-12-23T13:36:23Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 169000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23, follow-up of TASK-158: the rows of the items of the Favourites sub-tab of the Transfer tab (open list, FavouriteEntries) get the same treatment as the tiles of the buffer and of the favourites panel: an opaque background (not the texture of the window seen through) and a size that follows the image, so that the image of a tall item stays inside its row. The result rows of the window Add items (ItemSearchPicker) are checked and treated the same way if they have the same defects.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A row of the open list of the Favourites sub-tab has an opaque background that sets it off from the window; hover, shown, asked and not-found states stay distinguishable
- [ ] #2 The image of an item never goes out of its row, whatever the size of the item (1x1 to 2x4), and the row is sized for it
- [ ] #3 The result rows of Add items are consistent with the rows of the open list
- [ ] #4 The look is described in ui-design.md and tests guard the background and the frame of the image
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
