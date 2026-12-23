---
id: TASK-129
title: Favourites sub-tab laid out as in its mockup
status: In Progress
assignee: []
created_date: '2026-12-21T17:28:22Z'
updated_date: '2026-12-23T10:07:42Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
  - TASK-119
type: enhancement
ordinal: 137000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the Favourites sub-tab of the Transfer tab (TASK-126): 13 findings, decided by the user on 2026-12-21. Today the whole sub-tab scrolls as one page; nothing follows Put in the buffer but a toast of 4.5 s; a place is plain text; a not-found row is dimmed whole and explains nothing; adding from the search is silent; renaming has no visible way out; removing an entry cannot be undone. This task applies the decisions kept, on the graphic base of TASK-104 and with the strip of the Transfer tab (TASK-119). Mockups (static pages and screenshots): doc/design/favourites-mockup (t126.html, t126-star.html, t126.png, t126-star.png, narrow/, t126-detail.png, src/). Decisions: notes of TASK-126. Open points to ask at the start: the new texts (the help lines, the counts of a list, the note of a duplicated item, the causes of a not-found item, the foot sentence, Open Move, the toast with Undo), in English and in French; where the floating card goes for a row near the bottom and at 1100 px, where it covers the Add items window. To confirm first by a test: a list created while the filter of an item is on does not show. The visible Add button changes what the functional specification says of the result row (the whole row is the control): the requirement is updated. No change of a business rule nor of the API.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sub-tab is three windows that fill the height and scroll alone: the lists, the open list, Add items; the actions stay in fixed feet
- [ ] #2 The item card floats next to the hovered row and closes when the row is left; a not-found row shows no card
- [ ] #3 The outcome of Put in the buffer stays in the foot of the list until closed, with a button that opens the Move sub-tab, and each row put shows that it is in the buffer
- [ ] #4 Each found row has the buffer button of the Items tab, hidden where the buffer does not take the item
- [ ] #5 A duplicated item says on its row that the first copy goes to the buffer
- [ ] #6 The owner of a place is a link that opens its sheet on the item
- [ ] #7 A not-found row keeps its text readable, gives the possible causes in one help line and has a visible button that removes it from the list
- [ ] #8 A list shows its count of items and of items not found, and a disabled Put in the buffer has its reason written
- [ ] #9 The Add items window names the list in its title and each result has a visible Add button; the row stays clickable
- [ ] #10 Creating a list has a label above its field and a button named Create, in the fixed foot of the lists window
- [ ] #11 Renaming a list has a Rename button, a cancel button and a help line, and a click elsewhere cancels
- [ ] #12 The filter set by the star of an item names the item and has a text button that shows every list; creating a list under the filter clears it, and the new list shows
- [ ] #13 Removing a found entry shows a message with Undo; removing a not-found entry asks a confirmation
- [ ] #14 The floating card has the rounded look, can be moved, and does not list the other places of the item
- [ ] #15 The feet of the list panels are aligned
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 groma scan and groma lint run after the merge and reported
- [ ] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions of 2026-12-22 on the mockups (doc/design/, shared base in doc/design/common/README.md):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The floating card of an item has the rounded look, is movable, and does not list the other places of the item | user |
| 2026-12-22 | The feet of the list panels are aligned | user |
| 2026-12-22 | In a narrow screen the lists of the card may take two lines (accepted) | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |
<!-- SECTION:NOTES:END -->
