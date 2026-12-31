---
id: TASK-187
title: Tabs blink at each live scan while the game runs
status: Done
assignee: []
created_date: '2026-12-23T23:28:30Z'
updated_date: '2026-12-25T23:36:56Z'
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
- [x] #1 On the Items tab, a reread after a new revision keeps the list shown until the new data arrive: no empty or loading state in between
- [x] #2 On the Collection tab, a reread after a new revision keeps the content shown until the new data arrive
- [x] #3 The scroll position, the selection and the open card are kept after a reread when their item still exists
- [x] #4 The other views that reread on a new revision are checked, and those that blink are fixed or listed in the notes
- [x] #5 A test of each fixed view fails when a reread empties the content first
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
User report of 2026-12-24: every tab blinks a little, mainly Items and Collection.

2026-12-25: fixed on the patch branch 1.8.x (user decision), work branch wt/t187 created from it; frontend-developer at work.

Views checked (2026-12-25):

| View | Before | After |
|---|---|---|
| Items tab, results | emptied, then "Loading…" at each new revision | read again in place; scroll, open groups, chosen item and card kept |
| Sheet of a character | redrawn from empty | stays drawn while it is read again |
| Copies of an item | "Loading…" at each revision | stay shown |
| Mules with room | "Loading…" over the mules | stay shown |
| Collection tab | already kept its view while it consults again (existing test) | unchanged |

Checks: frontend-test-runner on the merged `1.8.x`: 4103 tests in 162 files, 100 % lines and branches, build green; groma scan and lint after the merge: no change, 0 new finding. The crossed answers found on the way went to TASK-190.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into `1.8.x` as `7c3ba1de`; ships in release 1.8.1. While the game runs, a scan no longer makes the tabs blink: the results of the Items tab, the sheet of a character, the copies of an item and the mules with room stay on screen until the new data arrive, with the scroll position, the open groups, the chosen item and its card. Documents: functional-specification.md (EF-SCAN-07), frontend.md, frontend-character-sheet.md, testing.md. No screenshot of the user guide changed.
<!-- SECTION:FINAL_SUMMARY:END -->
