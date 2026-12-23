---
id: TASK-161
title: >-
  Favourites sub-tab: rows with a background, sized so that the image stays
  inside
status: Done
assignee: []
created_date: '2026-12-23T13:36:23Z'
updated_date: '2026-12-23T14:03:56Z'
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
- [x] #1 A row of the open list of the Favourites sub-tab has an opaque background that sets it off from the window; hover, shown, asked and not-found states stay distinguishable
- [x] #2 The image of an item never goes out of its row, whatever the size of the item (1x1 to 2x4), and the row is sized for it
- [x] #3 The result rows of Add items are consistent with the rows of the open list
- [x] #4 The look is described in ui-design.md and tests guard the background and the frame of the image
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Rows of the open list: background `--panel-2` (`--panel-3` on hover), 72 px at least, frame of the image 40 px wide and 40, 48 or 60 px high (the height of the item is now passed to `ItemTypeIcon`); results of Add items: background on the line; size rule of the image shared with the tiles | 8aea8f5b | PASS on 8aea8f5b: 3671 tests in 154 files, 100% lines (4577) and branches (3500), build OK | Done |
| 2 | review | doc-reviewer | Wording of ui-design, frontend-item-move, frontend, README of the favourites mockup | 8e2ff387 | documents only | Done |
| 3 | 2 | frontend-developer | Approved dead code removed (prop `hints` of `ItemTypeIcon`), four facts of the review corrected, test names of `ItemTypeIcon.test.ts` translated | d7489774 / merge of main 405de418, merge 52e721da | PASS on 405de418: 3708 tests in 155 files, 100% lines (4598) and branches (3534), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Same choices as the tiles of TASK-158: opaque background `--panel-2`, row sized so that the image stays inside | user |
| 2026-12-23 | The results of Add items keep their dense lines and their picture of 26 px; they only get the background | user |
| 2026-12-23 | Dead code approved and removed: the prop `hints` of `ItemTypeIcon.vue`, its comment, its fallback, its test and its mention in ui-design.md | user |
| 2026-12-23 | A result already in the list no longer changes its background on hover; the background of a result is on its line, so the gold mark stays visible on hover | developer |

| Changed behaviour | Before | After |
|---|---|---|
| Row of the open list | height of its content, no background, frame 32 x 32 | 72 px at least, background, frame 40 px wide and up to 60 px high |
| Result of Add items | no background | background `--panel-2`, `--panel-3` on hover of its button |

| Check | Result |
|---|---|
| Final runner | PASS on 405de418 (same tree as the merge 52e721da): 3708 tests in 155 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Screenshot on a test server (build of 405de418), 1440 x 900 | Favourites sub-tab, list of four helms: rows with their background, picture inside its frame |
| Contrast computed by the developer on `--panel-2` / `--panel-3` | `--warn` 11.6 / 10.6, `--duplicate` 8.2 / 7.5, `--buffer` 8.4 / 7.6, `--gold` 7.4 / 6.7; quality colours not computed |
| Not checked | a tall item (2 x 4), a row with three copies, the hover, shown, asked and not-found states and the results of Add items on screen |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale |

Documents modified: ui-design.md, frontend-item-move.md, frontend.md, README of the favourites mockup, testing.md.

Definition of Done item 3 left unchecked: the user guide, its screenshots and its PDF follow in TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The rows of the open list of the Favourites sub-tab have an opaque background and a frame that holds the picture of a tall item; the results of Add items get the same background and keep their dense lines. The unused prop hints of ItemTypeIcon is removed. Merge commit 52e721da on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
