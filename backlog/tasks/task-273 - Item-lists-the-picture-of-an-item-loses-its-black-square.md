---
id: TASK-273
title: 'Item lists: the picture of an item loses its black square'
status: To Do
assignee: []
created_date: '2026-12-31T14:12:22Z'
labels:
  - frontend
  - docs
dependencies: []
references:
  - frontend/src/components/common/item-list/ItemTypeIcon.vue
  - frontend/src/style.css
  - TASK-262
documentation:
  - doc/technical/ui-design.md
type: enhancement
ordinal: 281000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-31, with two screenshots: remove all the black backgrounds in the lists of items. The screenshots show the results of the Items tab and the Items tab of a character sheet. In both, the picture of each item sits in a dark framed square, over the stone of the window.

The square is drawn by ItemTypeIcon (.type-icon: 1 px --border line and a background of 55 % --bg). TASK-262 already removed it in the Transfer tab (buffer, favourites, Move to…), through a rule of style.css. The other lists still have it, so the same item does not look the same from one screen to another.

Where the square is still drawn:

| Place | Component |
|---|---|
| Items tab, rows and groups of copies | ItemResultRow, ItemsView |
| Items tab of a character sheet and shared stash sheet | SheetItems |
| "Add items" of the Favourites sub-tab | ItemSearchPicker |
| Overlay, results and lists | OverlayResult, OverlayListRow |
| Pieces of a set, in the item card | SetPanel |
| Filters of the Items tab | ItemFilters |

Points to ask the user before development, with a proposal for each:

1. Frame. The request names the background only. Proposal: remove the thin frame too, as in TASK-262.
2. Places beyond the two screenshots. Proposal: every list of the table, overlay and pieces of a set included. The filters are not a list of items: ask whether they follow.
3. Size of the picture. It fills 82 % of the square today. Proposal: keep the area, so that the names stay aligned and the rows keep their height, and let the picture fill it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The three points of the description are asked to the user before development, and the answers are written in the notes
- [ ] #2 In the results of the Items tab, single rows and groups of copies, no dark background is drawn behind the picture of an item
- [ ] #3 In the item list of a character sheet and of a shared stash sheet, no dark background is drawn behind the picture of an item
- [ ] #4 The other lists chosen by the user have the same look
- [ ] #5 The names of the items stay aligned in a list, whatever the size of the picture
- [ ] #6 A pictogram, shown when an item has no image, stays readable on the stone
- [ ] #7 The row under the pointer and the row of the item shown stay recognisable
- [ ] #8 The result is shown to the user on screenshots of the Items tab and of a character sheet
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
