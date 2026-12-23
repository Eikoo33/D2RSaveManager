---
id: TASK-176
title: >-
  Character sheet, Items tab: the arrows go on from the place whose title was
  clicked
status: Done
assignee: []
created_date: '2026-12-23T18:45:47Z'
updated_date: '2026-12-23T19:08:47Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 184000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of TASK-171 (user decision 2026-12-23). In the Items tab of a sheet (SheetItems), a click on the title of a place (Equipment, Inventory...) with no item chosen makes the arrows start again from the top of the list. Same rule as the general Items tab: the arrows go on from that place.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After a click that opens or closes a place, with nothing selected, an arrow goes on from that place, not from the top of the list (down: its first item when open, the row after it when closed; up: the row before it)
- [x] #2 The sheets of a character and of a stash both follow the rule
- [x] #3 functional-specification.md and frontend.md describe it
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
| 1 | 1 | frontend-developer | `listKeys.ts`: `resume(step)` gives a position (-1 for none, possibly just after the last item); `startOf` of `ItemsView.vue` adapted, behaviour unchanged | 488e40ad | 3 reds seen in listKeys.test.ts | Done |
| 1 | 2 | frontend-developer | `SheetItems.vue`: `toggled`, `toggle`, `startOf`, `shownItems`, `focusedRow`; tests of the sheets of a character and of a stash; documents | 25040b6b, 25b3fc18 | reds seen (5 of the 9 cases of the table, the cross, the vanished item, the stash); developer pass: 4019 tests, 100% | Done |
| 2 | review | doc-reviewer | Wording of the specification and of the four technical documents | 0b39f0a2 | documents only | Done |
| 2 | 3 | frontend-developer | User decision: the arrows go on from the folded place that holds the chosen item; `resume` also asked when the chosen item is not in the list; six facts of the reviewers written | 14778560, 75095b70 | 7 reds seen; developer pass: 4028 tests, 100% | Done |
| 3 | review | doc-reviewer | Second review of the new block of EF-PERS-06 and of the technical documents | commit before 7b0b4fb6 | PASS on 7b0b4fb6 (main merged into the branch): 4035 tests in 162 files, 100% lines (4890) and branches (3738), ledger empty, build OK | Done |
| 3 | facts | frontend-developer | Two edge cases written in EF-PERS-06 | ba43ef36 / merge 9a033e7a | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Same rule as the general Items tab for the titles of the places of a sheet, in release 1.8 | user |
| 2026-12-23 | When the place that holds the chosen item is folded (the card stays open), the arrows go on from that place: down to the row after it, up to the row before it | user |
| 2026-12-23 | A folded place never opens under an arrow (decision of TASK-169 kept): down on a closed last place goes to the last shown item, up on a closed first place goes to the first shown item | developer, shown to the user |
| 2026-12-23 | A row that has the focus comes before the clicked place (in the general tab the clicked group comes first) | developer, shown to the user |
| 2026-12-23 | The cross of a card whose row is shown makes the arrows forget the place; when the row is not shown (folded place or filter) they go on from the last title clicked | developer, shown to the user |
| 2026-12-23 | An item chosen in a folded place, then another title clicked: the arrows go on from the place of the chosen item; after the cross, from the last title clicked | developer, shown to the user |
| 2026-12-23 | A change of tab or of sheet forgets the clicked place | developer, shown to the user |

| Check | Result |
|---|---|
| Final runner | PASS on 7b0b4fb6: 4035 tests in 162 files, 100% lines and branches, ledger empty, build OK; the commit after it holds one document only |
| General Items tab | ItemsView.test.ts passes unchanged after the change of the contract of resume |
| Facts found by the reviewers | six in the first review, two edge cases in the second, all written |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge, result in the report of the orchestrator |

Not proved: no try in a real browser (the tests put the focus on the title themselves). Two edge cases of EF-PERS-06 (no title clicked since the choice; the filter hides the chosen item) are deduced from the code, without a test of their own.

Documents modified: functional-specification.md (EF-PERS-06, EF-COF-05), frontend.md, frontend-character-sheet.md, ui-design.md, architecture.md, testing.md. Definition of Done item 3: nothing to change in the user guide.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In the Items tab of a sheet (character or stash), after a click on the title of a place the arrows go on from that place instead of the top of the list, also when the folded place holds the chosen item. Merge commit 9a033e7a on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
