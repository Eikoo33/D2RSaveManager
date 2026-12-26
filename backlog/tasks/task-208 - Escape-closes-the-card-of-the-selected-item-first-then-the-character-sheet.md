---
id: TASK-208
title: Escape closes the card of the selected item first, then the character sheet
status: Done
assignee: []
created_date: '2026-12-26T18:52:13Z'
updated_date: '2026-12-26T22:10:36Z'
labels:
  - frontend
  - docs
milestone: m-12
dependencies: []
type: enhancement
ordinal: 216000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user asked on 2026-12-26 for two behaviours of the Escape key. In the Items tab, when an item is selected, Escape closes its card. In the sheet of a character, sub-tab Items, when an item is selected, Escape closes the card of the item. Escape closes the sheet of the character only when no item card is open. Open points to ask when the task is launched: what Escape does today in each place; whether the same rule holds for the other sub-tabs of the sheet (floating cards of the Overview and Character sub-tabs, pinned detail of a value), for the sheet of a shared stash and for the sheet of a backup; whether closing the card also clears the selection of the row.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the Items tab, Escape closes the card of the selected item
- [x] #2 In the sub-tab Items of a character sheet, Escape closes the card of the selected item and leaves the sheet open
- [x] #3 In a character sheet, Escape closes the sheet only when no item card is open
- [x] #4 The behaviour is written in functional-specification.md and in the front-end documents
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions of 2026-12-26 (dialog with the user)

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | The rule holds in every sub-tab of a character sheet, floating item cards included | user |
| 2026-12-26 | One press on Escape closes everything that is open in the sheet: every item card, pinned ones included, and the detail of a value. A second press closes the sheet | user |
| 2026-12-26 | The sheet of a shared stash and the sheet of a backup follow the same rule | user |
| 2026-12-26 | Closing the card of an item with Escape also clears its selection | user |
| 2026-12-26 | Branch feature/escape-closes-card, from main after the merge of TASK-203 | orchestrator |

| 2026-12-26 | Shared stash sheet: the first Escape closes its cards, the second does nothing (no list behind it) | user |
| 2026-12-26 | Skills and Quests sub-tabs show no card: Escape closes the sheet at once there | user |
| 2026-12-26 | Search field holding a text: the field takes Escape first everywhere, the next Escape closes the cards | user |
| 2026-12-26 | Merge into main approved after these are applied and the runners are green | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by f58ed717, ships in release 1.9. Escape closes the item cards first, then what is open in a sheet, then the sheet, in every tab. A search field that holds a text and has the focus is emptied first, by the application itself (emptiesSearch of escape.ts), also in the Collection and Transfer tabs. A menu closed by Escape leaves the text of the field. Checks: front end 4174 tests in 164 files at 100 % lines and branches, gate 193 files without gap, build ok; no backend change since the green of main (GATES OK, 3508 tests); doc_links 0 problem, openapi files identical. Documents: functional-specification.md, user-guide.md and its PDF, frontend.md, ui-design.md, architecture.md, testing.md. Not checked in a real browser. Not done: groma scan and lint (DoD 4), run on the user's request.
<!-- SECTION:FINAL_SUMMARY:END -->
