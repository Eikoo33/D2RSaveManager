---
id: TASK-126
title: Readability and journey review of the Favourites sub-tab
status: Done
assignee: []
created_date: '2026-12-21T17:14:54Z'
updated_date: '2026-12-21T17:57:04Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
type: enhancement
ordinal: 134000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Same review as for the tabs (TASK-106 to TASK-110), asked by the user on 2026-12-21 for the screens outside the tabs: a static mockup of the Favourites sub-tab in the graphic base of mockup E (doc/design/characters-tab-mockup/), numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. Started in parallel with the others, before TASK-104 is done. It is the Favourites sub-tab of the Transfer tab, which the review of the Transfer tab did not draw.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A static mockup in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
- [x] #2 The findings on the readability and the journeys are numbered, each with what the screen shows today and a proposal
- [x] #3 The user decided each finding, and each decision is in the notes of this task
- [x] #4 The decisions kept are Backlog tasks of their own, with their acceptance criteria
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Findings and decisions (user, 2026-12-21, through the question dialog):

| # | Today | Decision |
| --- | --- | --- |
| 4, 6 | The whole tab scrolls as one page; the card of another item stays up | Three windows that fill the height and scroll alone, floating card |
| 1, 12, 13 | Nothing follows Put in the buffer; only the whole list goes to the buffer; a duplicated item does not say what will happen | The outcome kept in the foot with Open Move, In the buffer on each row, a buffer button per found row, a note on a duplicated item. The tab does not switch to Move by itself |
| 2, 3, 5 | A place is plain text; a not-found row is dimmed whole; the counts hide the not-found items | Owner as a link, readable not-found row with its causes and a Remove button, counts with the items not found. The not-found items are not grouped at the bottom |
| 7 | Adding from the search is silent and unlabelled | The title names the list and each result has a visible Add button; the row stays clickable; the specification is updated |
| 8 | Creating a list: placeholder as label, button misnamed | Label above the field, button Create, in the fixed foot |
| 9 | Renaming has no visible way out | Rename button, cancel button, help line, a click elsewhere cancels |
| 10 | Lists of this item does not name the item; a list created under this filter does not show (read in the code, not run) | The filter names the item, Show every list as a text button, creating a list clears the filter; the defect is first confirmed by a test |
| 11 | Removing an entry asks nothing and cannot be undone | A message with Undo for a found item, a confirmation for a not-found entry only |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The decisions become one task, as chosen for the Items tab | orchestrator, after the user's choice for TASK-106 |
| 2026-12-21 | The mockup is kept in the repository under doc/design/, fonts shared with characters-tab-mockup | user |

Definition of Done: items 1 to 4 do not apply to the review itself (no code changed).

The mockup is kept in the repository: doc/design/favourites-mockup (README, pages, screenshots, build scripts, fonts shared with characters-tab-mockup). The folder of the Windows temporary directory named above is no longer the reference.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review of the Favourites sub-tab done: a static mockup in the graphic base of mockup E and 13 findings, decided by the user. The decisions kept are the task Favourites sub-tab laid out as in its mockup. No code changed, so there is no merge commit; the follow-up task is planned for release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
