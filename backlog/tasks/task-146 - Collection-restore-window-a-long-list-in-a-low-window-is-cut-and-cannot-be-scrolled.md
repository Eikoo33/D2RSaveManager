---
id: TASK-146
title: >-
  Collection restore window: a long list in a low window is cut and cannot be
  scrolled
status: Done
assignee: []
created_date: '2026-12-22T08:12:20Z'
updated_date: '2026-12-23T15:31:39Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 154000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen during TASK-104 (graphic base) by a developer who rendered the window, and present before that task: in the window that restores a collection (CollectionRestoreDialog), a long list of collections in a window of small height is clipped and cannot be scrolled, because the block of the copies (.copies) has overflow hidden. The user decided on 2026-12-22 to treat it as a bug of its own, after TASK-104. To confirm first by a test and on a screenshot at 1440 x 600: which lists are cut, and whether the buttons of the window stay reachable.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test reproduces the defect first: with more collections than the window can show, the last one cannot be reached
- [x] #2 Every collection of the list can be reached by scrolling, with the pointer and with the keyboard, in a window 600 px high
- [x] #3 The title and the buttons of the window stay visible while the list scrolls
- [x] #4 The window is checked on a screenshot at 1440 x 600 and at 1100 x 600: no text cut, no control out of reach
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
| 1 | 1 | frontend-developer | `CollectionRestoreDialog.vue`: `overflow: hidden` removed from the list of copies, the list gets `tabindex="0"`, an `aria-label` and a gold focus outline; tests of the window translated to English | 8fa1e8ac, fb21e15c, 72f13dba / merge of main e14615fc | PASS on e14615fc: 3743 tests in 155 files, 100% lines and branches, ledger empty, build OK | Done |
| 2 | review | doc-reviewer | Wording of the documents changed by the task | e0a4312c / merge 76f666b5 | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The defect was corrected as a side effect of TASK-104 (branch feature/graphic-base, increment 18: the content of a window scrolls inside its frame), checked by its developer at 500 px of height. This task is kept, reduced: once TASK-104 is merged, write the regression test and take the screenshots of its criteria | user |

Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The cut of the list was already corrected on main by TASK-104. What remained was the keyboard: the list could not take the focus, so the arrow keys could not scroll it. The list is now a stop of the Tab key | developer, accepted by the orchestrator |

| Check | Result |
|---|---|
| Final runner | PASS on e14615fc (the commit after it holds documents only): 3743 tests in 155 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Screenshots on a test server (16 backup folders, 3 of them unreadable), 1440 x 600 and 1100 x 600 | the list scrolls inside the window, the title and the Close button stay visible, the focused list shows its gold outline, no text cut |
| Not checked | the message of a restore in progress or refused, shown under a long list |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale |

Definition of Done item 3 left unchecked: the user guide, its screenshots and its PDF follow in TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The list of the collection restore window takes the keyboard focus, so every backup is reached with the keyboard as with the pointer in a low window; the title and the Close button stay visible. Merge commit 76f666b5 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
