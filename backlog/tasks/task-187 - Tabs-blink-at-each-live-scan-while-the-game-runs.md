---
id: TASK-187
title: Tabs blink at each live scan while the game runs
status: In Progress
assignee: []
created_date: '2026-12-23T23:28:30Z'
updated_date: '2026-12-25T20:13:26Z'
labels:
  - frontend
milestone: m-14
dependencies: []
type: bug
ordinal: 195000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While D2R runs, the live scan rereads a changed save every few seconds, and the page reads its data again at each new revision. The user sees the screen blink regularly, mainly on the Items tab and on the Collection tab (user report, 2026-12-24, application installed, game running). Rereading the data is wanted; the blink is not: the list must update in place. Open points to check at the start: what exactly disappears (the whole list, the card, the counters), whether a loading state replaces the content at each reread, whether the scroll position and the selection are kept, and whether the other tabs (Characters, character sheet, Stashes) do the same.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On the Items tab, a reread after a new revision keeps the list shown until the new data arrive: no empty or loading state in between
- [ ] #2 On the Collection tab, a reread after a new revision keeps the content shown until the new data arrive
- [ ] #3 The scroll position, the selection and the open card are kept after a reread when their item still exists
- [ ] #4 The other views that reread on a new revision are checked, and those that blink are fixed or listed in the notes
- [ ] #5 A test of each fixed view fails when a reread empties the content first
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
User report of 2026-12-24: every tab blinks a little, mainly Items and Collection.

2026-12-25: fixed on the patch branch 1.8.x (user decision), work branch wt/t187 created from it; frontend-developer at work.
<!-- SECTION:NOTES:END -->
