---
id: TASK-261
title: >-
  Favourites sub-tab: the lists of an item announced in the window of the lists,
  and one back button everywhere
status: Done
assignee: []
created_date: '2026-12-29T23:25:12Z'
updated_date: '2026-12-29T23:56:04Z'
labels:
  - frontend
milestone: m-15
dependencies: []
references:
  - backlog/assets/favourite-lists-of-an-item.png
priority: medium
type: enhancement
ordinal: 269000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-30, with a screenshot. When the Favourites sub-tab of Transfer shows only the lists of one item, the box that says so is at the far right of the strip under the header. It is far from the lists it filters, which are in the window on the left. The user wants it at the top of that window.

![The window of the lists, with the button and the box chosen by the user](/assets/favourite-lists-of-an-item.png)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The button Show every list and the box Lists of the item are at the top of the window of the favourite lists, no longer in the strip under the header
- [x] #2 The button is above the box, at its natural width, with an arrow with two right angles that points back to the left
- [x] #3 An item that is in no list any more still shows the button and the box, with a sentence that says so
- [x] #4 A long name of item stays inside the box, and the button and the box stay in place while the lists scroll
- [x] #5 Without the lists of an item, the window of the lists is as today
- [x] #6 The result is compared with the mockup on a screenshot shown to the user
- [x] #7 The four back buttons (Show every list, All backups, Summary of the quests, Summary of the skills) have the same arrow with two right angles, from one shared component
- [x] #8 The buttons that reset, undo, close, move a character or change page keep their own sign
- [x] #9 The box holds the picture of the item without a frame, its name and the sentence that counts the lists that hold it, and nothing else
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | The button and the box in the window of the lists, removed from the strip. Documents | f2c71d5d5 / 4b8bc20a7 | 4783 tests, 100 %, build OK | done |
| 1 | 2 | frontend-developer | One shared back button, used by the favourites, the backups, the quests and the skills | f2c71d5d5 / 4b8bc20a7 | same run | done |
| 2 | 3 | doc-reviewer, orchestrator | Wording of the documents, text of the user guide | 599da78fb, 94d966208 / 4b8bc20a7 | doc_links: 0 problem | done |
| 2 | 4 | guide pictures agent | Pictures of the quests, the skills and the backups | 9c1f1ac2a / 4b8bc20a7 | looked at | done |
| 3 | 5 | orchestrator | PDF, merge with TASK-262 | 4b8bc20a7 | front end 4794 tests, Rust 4148 | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The box joins the sentence that counts the lists (variant B) | user |
| 2026-12-30 | The button leaves the box and goes above it, with a sign of going back | user |
| 2026-12-30 | The sign is an arrow with two right angles (variant 1c) | user |
| 2026-12-30 | Release 1.10, at once | user |
| 2026-12-30 | An item in no list any more keeps the button and the box | orchestrator, told to the user |

| 2026-12-30 | The same arrow replaces the sign ← of the three other back buttons (All backups, Summary of the quests, Summary of the skills), in this task | user |
| 2026-12-30 | The signs of reset (↺), Undo, Close, the pages of the histories and the return of an archived character do not change | user |

| 2026-12-30 | The picture of the item is on the left of the two lines of the box, without a frame. The picture of this task shows two boxes only to compare a long item and a square one | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Favourites sub-tab names the item whose lists are shown in a box at the top of the window of the lists, with its picture, under the button Show every list. One back button, with an arrow with two right angles, serves the favourites, the backups, the quests and the skills. Merge commit 4b8bc20a7, with TASK-262. Ships in 1.10. Runners green on the merge 4b8bc20a7: front end 4794 tests (675 unit, 2982 component, 1137 integration), 224 files, 100 % of lines and branches, build OK; Rust GATES OK, 4148 passed, 2 ignored. Groma: 32 findings, all accepted, BackButton put with the shared interface parts (user).
<!-- SECTION:FINAL_SUMMARY:END -->
