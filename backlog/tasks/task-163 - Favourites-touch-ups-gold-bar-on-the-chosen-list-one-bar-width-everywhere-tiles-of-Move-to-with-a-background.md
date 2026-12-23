---
id: TASK-163
title: >-
  Favourites touch-ups: gold bar on the chosen list, one bar width everywhere,
  tiles of Move to with a background
status: Done
assignee: []
created_date: '2026-12-23T14:26:38Z'
updated_date: '2026-12-23T15:36:57Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: low
type: enhancement
ordinal: 171000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Three small visual points left open by TASK-157 and TASK-158, taken by the user on 2026-12-23. 1) In the Favourites sub-tab, the chosen favourite list has no vertical gold bar, unlike the chosen location of the Characters tab (TASK-157). 2) The gold bar of a selection is 3 px wide on the rows of items and in the star menu, and 2 px elsewhere. 3) The tiles of the window Move to… kept their 64 px and no background, while the tiles of the buffer and of the favourites panel got 72 px and a background (TASK-158). Orchestrator's choices, to confirm with the user on the screenshots: the bar is 2 px everywhere; the tiles of Move to… take the look of the tiles of TASK-158.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The chosen list of the Favourites sub-tab carries the same vertical gold bar as the chosen location of the Characters tab
- [x] #2 Every vertical gold bar of a selection has the same width, written once (a variable), and a guard test fails on another width
- [x] #3 The tiles of the window Move to… have the background and the size of the tiles of the buffer, and the picture of a tall item stays inside
- [x] #4 ui-design.md describes the bar and the tiles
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
| 1 | 1 | frontend-developer | Variable `--selection-bar` (2 px) in `style.css` for every vertical gold bar of a selection, with a guard test; gold bar on the chosen list of `FavouriteLists.vue`; class `.item-frame` for the tiles of "Move to…", with the background and the size of the tiles of the buffer | 5074ed9d, a42e590b, 13a58c46, c5db5abd / merge of main 8ca28531, 913205a6 | PASS on 913205a6: 3758 tests in 155 files, 100% lines and branches, build OK | Done |
| 2 | review | doc-reviewer | Wording of the documents changed by the task | 66aede73 | documents only | Done |
| 3 | 2 | frontend-developer | Defect found by the review: the item shown in the open list had 3 px of gold (border of 1 px, then band of 2 px). `background-origin: border-box` in the shared rule; the guard now refuses a bar drawn by a background that starts after a gold border. Four facts of the review corrected | 0f7003e5, e5294e27, c800e034 | PASS on c800e034: 3759 tests in 155 files, 100% | Done |
| 4 | review | doc-reviewer | Wording of the lines about the bar | 3e283a70 / merge of main 798df41a, merge 2b422ed7 | PASS on 798df41a: 3762 tests in 155 files, 100% lines (4624) and branches (3548), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | One width of 2 px for every vertical gold bar of a selection (the mockups had 3 px on item rows); on a line with a border, the left border draws the first pixel | developer, to confirm by the user |
| 2026-12-23 | Kept as exceptions: the gold-deep line of the copies and the green bar of 3 px of a set | developer, to confirm by the user |
| 2026-12-23 | The chosen list keeps its frame, the bar is added to it | developer, to confirm by the user |

| Changed behaviour | Before | After |
|---|---|---|
| Chosen list of the Favourites sub-tab | frame only | frame and gold bar of 2 px at the left |
| Item shown in the open list | 3 px of gold at the left | 2 px |
| Rows of the character and stash sheets | bar of 2 px after the transparent border | bar of 2 px from the edge of the row (1 px more to the left) |
| Tiles of "Move to…" | own look | background and size of the tiles of the buffer |

| Check | Result |
|---|---|
| Final runner | PASS on 798df41a (same tree as the merge 2b422ed7): 3762 tests in 155 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Screenshot on a test server (build of 798df41a), 1440 x 900 | Favourites sub-tab: the chosen list carries its gold bar; rows of the open list as before |
| Not checked on screen | the item shown in the open list (rounded left edge), the tiles of "Move to…", the rows of the sheets |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale |

Remarks of the reviewer left as they are: the rows of the Favourites carry `--badge-color` but show no status icon; the tiles of the buffer and of the favourites panel are not cited in one table of ui-design.md (older than the task); two code comments still say "mark" for the bar.

Documents modified: ui-design.md, frontend-item-move.md, frontend.md, testing.md.

Definition of Done item 3 left unchecked: the user guide, its screenshots and its PDF follow in TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every vertical gold bar of a selection has one width of 2 px, written once in --selection-bar and kept by a guard test. The chosen list of the Favourites sub-tab carries the bar, the item shown in the open list no longer has 3 px of gold, and the tiles of Move to… look like the tiles of the buffer. Merge commit 2b422ed7 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
