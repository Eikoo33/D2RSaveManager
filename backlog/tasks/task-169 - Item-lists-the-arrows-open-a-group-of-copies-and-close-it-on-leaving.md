---
id: TASK-169
title: 'Item lists: the arrows open a group of copies and close it on leaving'
status: Done
assignee: []
created_date: '2026-12-23T17:28:43Z'
updated_date: '2026-12-23T17:48:28Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 177000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Request of the user (2026-12-23). In the lists of items, the keyboard arrows select a group of copies (same unique, set item or runeword) without unfolding it. Decisions of the user (dialog): an arrow that arrives on a group opens it and selects its first copy (its last one when coming from below); the arrows walk through the copies; when the selection leaves the group by an arrow, the group closes; a group opened by a click stays open. Scope: every list that groups copies (the general Items tab, and any other list found in the code).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An arrow that arrives on a closed group of copies opens it and selects the first copy going down, the last one going up
- [x] #2 The arrows walk through the copies of the open group, then go on to the next row
- [x] #3 A group opened by an arrow closes when an arrow takes the selection out of it
- [x] #4 A group opened by a click stays open when the arrows cross it and leave it
- [x] #5 The behaviour is the same in every list that groups copies
- [x] #6 functional-specification.md, frontend.md and ui-design.md describe the arrows on a group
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
| 1 | 1 | frontend-developer | `ItemsView.vue` (script only): an arrow that reaches a closed group of copies opens it and chooses its first copy going down, its last one going up; a group opened by an arrow closes when an arrow leaves it; a group opened by a click stays; the list takes the focus when the row that had it leaves; documents | 62a201b6, d788dd98, 859984eb | with the merged head | Done |
| 2 | review | doc-reviewer | Wording of functional-specification.md (EF-RECH-05, EF-RECH-06), frontend.md, ui-design.md; three facts sent back to the developer, and the comment of `navigable` | 8db64af9, af1928a2 / merge of main d37a4441 / merge 50221a6a | PASS on d37a4441: 3978 tests in 162 files, 100% lines (4846) and branches (3708), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | An arrow opens the group, walks its copies and closes it on leaving; a group opened by a click stays open | user |
| 2026-12-23 | Copies only: the folded places of the Items tab of the sheets (equipment, inventory…) keep being skipped by the arrows | user |
| 2026-12-23 | Only the general Items tab is concerned: it is the only list with unfoldable groups of copies walked by `useListKeys`; no shared module, `listKeys.ts` unchanged | developer |
| 2026-12-23 | A click on another row does not close a group opened by an arrow; it closes the next time an arrow leaves it | developer, shown to the user |
| 2026-12-23 | At the end of the list the choice does not move and the group stays open | developer, shown to the user |
| 2026-12-23 | A group closed then opened again by a click counts as opened by a click; new results close every group, and the next arrow goes on from the chosen copy | developer |

| Check | Result |
|---|---|
| Final runner | PASS on d37a4441, head of the branch merged: 3978 tests in 162 files, 100% lines and branches, ledger empty, build OK |
| Facts found by the reviewer | three, all right and fixed: the arrows stop at the last loaded row (150 rows a page), the end of the list, the choice kept by a new search only when the first page holds the item |
| Backend | not touched by the task |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge, result in the report of the orchestrator |

Not proved: no check in a real browser by the developer; the tests prove that `scrollIntoView` is called once on the chosen row after an opening and a closing, not the absence of a visible jump of the list. The build is served on a test server for the user to try. For TASK-147: the user guide only says "Selection also works with the keyboard (↑ ↓)".

Documents modified: functional-specification.md (EF-RECH-05, EF-RECH-06), frontend.md, ui-design.md, testing.md. Definition of Done item 3: the user guide is updated by TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In the general Items tab, an arrow key that reaches a group of copies opens it and chooses its first copy (the last one going up). The arrows walk the copies, and the group closes when an arrow leaves it. A group opened by a click stays open. Merge commit 50221a6a on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
