---
id: TASK-171
title: 'Items tab: the arrows go on from a group whose banner was clicked'
status: Done
assignee: []
created_date: '2026-12-23T18:27:25Z'
updated_date: '2026-12-23T18:48:08Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 179000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of the front end (2026-12-23). In ItemsView.vue, toggleGroup no longer selects a copy (opening selects nothing, closing clears the selection) and resumeFrom only knows the row left by the cross of the card, so useListKeys starts from index -1: after a click on a banner, ArrowDown selects the first row of the list and the list scrolls back to the top. In 1.7 the click selected the first copy of the group, so the arrows went on from the group.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After a click that opens or closes a group, with nothing selected, an arrow goes on from that group, not from the top of the list
- [x] #2 The rules of TASK-169 still hold (a group opened by a click stays open; a group opened by an arrow closes on leaving)
- [x] #3 functional-specification.md and frontend.md say where the arrows start after a click on a banner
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
| 1 | 1 | frontend-developer | `toggleGroup` of `ItemsView.vue` keeps the clicked group; new `startOf(step)`; `resume` of `listKeys.ts` receives the direction of the arrow; documents | 658499b3 | 9 reds seen (8 in ItemsView.test.ts, 1 in listKeys.test.ts); PASS on 658499b3: 3996 tests in 162 files, 100% lines (4858) and branches (3718), ledger empty, build OK | Done |
| 2 | review | doc-reviewer | Wording of functional-specification.md, frontend.md, ui-design.md | aa914f6f | documents only | Done |
| 2 | facts | frontend-developer | Six edge cases found by the reviewers written in EF-RECH-06 and under the table of `startOf` | d53afc50 / merge 6c0c97e7 | PASS on 327ac89a (main merged into the branch): 4001 tests in 162 files, 100% lines (4869) and branches (3726), build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Fix the defect (answer "Oui, les trois" to the proposed fixes) | user |
| 2026-12-23 | The start from the group does not depend on the focus (it holds from the search field too), as in 1.7 | developer, shown to the user |
| 2026-12-23 | A new search or scan closes the group; the arrows still start from it when the first page of the new results holds it, otherwise from the top | developer, shown to the user |
| 2026-12-23 | At an end of the loaded rows the arrow stays on the group (down on a closed last group opens it on its last copy; up on a first group goes to its first copy) | developer, shown to the user |
| 2026-12-23 | The cross of a card, or a new search that removes the chosen item, makes the arrows forget the group | developer, shown to the user |
| 2026-12-23 | An existing test of TASK-169 expected the start from the top, that is the defect: corrected to start from the group | developer |
| 2026-12-23 | The same rule for the titles of the places in the Items tab of a sheet: own task TASK-176 in 1.8 | user |

| Check | Result |
|---|---|
| Final runner | PASS on 327ac89a: 4001 tests in 162 files, 100% lines and branches, ledger empty, build OK |
| Lists concerned | only the general Items tab groups copies with useListKeys; SheetItems shares listKeys.ts and its tests pass unchanged |
| Facts found by the reviewers | six incomplete edge cases, all fixed in d53afc50 |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge, result in the report of the orchestrator |

Not proved: no try in a real browser. Left open, older than the task: when new results remove the clicked row or banner that has the focus, the page loses the focus and the arrows answer no more until the next click.

Documents modified: functional-specification.md (EF-RECH-05, EF-RECH-06), frontend.md, ui-design.md, testing.md. Definition of Done item 3: nothing to change in the user guide.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In the general Items tab, after a click that opens or closes a group of copies with no item chosen, the arrows go on from that group instead of the top of the list. Merge commit 6c0c97e7 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
