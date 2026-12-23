---
id: TASK-168
title: >-
  Character sheet, Items tab: a horizontal line between the rows, as in the
  general Items tab
status: Done
assignee: []
created_date: '2026-12-23T17:20:32Z'
updated_date: '2026-12-23T17:45:16Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 176000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Request of the user (2026-12-23): in the Items tab of the character sheet the rows of the list follow each other without a separation. The general Items tab draws a horizontal line between its rows. The list of the sheet takes the same line.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each row of the list of the Items tab of the character sheet is separated from the next by the same horizontal line as a row of the general Items tab (same colour and thickness, one shared rule)
- [x] #2 The line does not change the selected row, its gold bar nor the hover of a row
- [x] #3 The Items tab of the stash sheet takes the same line if it uses the same list
- [x] #4 ui-design-character-sheet.md describes the line
- [x] #5 The rows of the list of the Items tab of the sheet show the words of their status badges when the room allows, as the rows of the general Items tab do (request of the user, 2026-12-23)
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
| 1 | 1 | frontend-developer | The line between the rows becomes one shared rule `#app .item-line` of `style.css` (taken out of `itemRow.css`), carried by `ItemsView.vue` (banner of a group), `ItemResultRow.vue` and `SheetItems.vue`; documents | b49fac75 | with increment 2 | Done |
| 1 | 2 | frontend-developer | `SheetItems.vue` declares the container `badge-words`: from 632 px of row width the badges have their own column and the name keeps at least 180 px; thresholds of `ItemBadges.vue` unchanged; documents | f5c848cd / merge of main 280ef92f | PASS on 280ef92f: 3964 tests in 162 files, 100% lines (4827) and branches (3693), ledger empty, build OK | Done |
| 2 | review | doc-reviewer | Wording of ui-design-character-sheet.md, frontend-character-sheet.md, frontend.md, ui-design.md; three facts sent back to the developer (one in a test) | 74e2089f, 4e9dd627 / merge b6bcf034 | PASS on 4e9dd627: 3964 tests in 162 files, 100% lines and branches, ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The rows of the list of the sheet also show the words of their badges, as the general Items tab (second request, added to this task) | user |
| 2026-12-23 | When the room lacks (item card open at 1440 px, narrow window), the icons stay alone with their number; the words do not go under the name | user |
| 2026-12-23 | The line has the colour of the general Items tab (`--border`), not the darker `#221e19` of the mockup; it also stands under the last row of each group | developer, shown to the user |
| 2026-12-23 | In a wide list the badges line up on the left of their column, as in the general tab; in a narrow list they stay on the right | developer |

| Changed behaviour | Before | After |
|---|---|---|
| Rows of the Items tab of the character and stash sheets | no separation | one horizontal line under each row, the one of the general Items tab |
| Badges of these rows | icons only | words when the row is wide enough: window of about 1210 px for one or two badges and 1400 px for three or more, card closed; about 1560 and 1750 px with a card open |

| Check | Result |
|---|---|
| Final runner | PASS on 4e9dd627, head of the branch merged: 3964 tests in 162 files, 100% lines and branches, ledger empty, build OK |
| On screen | measured by the developer in headless Edge with the real application on a copy of the reference saves (character sheet and stash sheet, 1100, 1440, 1920 px); screenshots shown to the user |
| Facts found by the reviewer | three, all right and fixed: the icons that give no number or no words (EF-OBJ-04), the window widths (first measures 10 px off because of a frozen animation), a stale width in a comment and an assertion of `style.test.ts` |
| Backend | not touched by the task |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge, result in the report of the orchestrator |

Not proved: the sheet of a backup and the real hover were not seen on screen. Just under 1208 px the words of one or two badges also show around 1200 px (smaller margins of the sheet); the document does not say it. At 1440 px a few long names take two lines.

Documents modified: ui-design-character-sheet.md, ui-design.md, frontend.md, frontend-character-sheet.md, functional-specification.md (EF-OBJ-04), new-item-quality-or-field.md, testing.md, character-sheet-mockup/README.md. Definition of Done item 3: the user guide is updated by TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The rows of the Items tab of the character and stash sheets are separated by the horizontal line of the general Items tab, through one shared rule. They also show the words of their status badges when the row is wide enough, and the icons alone otherwise. Merge commit b6bcf034 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
