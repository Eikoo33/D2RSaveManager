---
id: TASK-162
title: Escape closes the open character sheet and goes back to the list
status: Done
assignee: []
created_date: '2026-12-23T14:15:51Z'
updated_date: '2026-12-23T16:10:58Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 170000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23: in the sheet of a character (Characters tab), the Escape key closes the sheet and shows the list of the characters again, like the close cross of the sheet. Escape already closes a floating card (the one focused last), a dialog and a menu: these keep the key first. Orchestrator's reading, to confirm with the user at the end: the sheet closes only when nothing else is open to close, and not while the focus is in a text field with content to clear; the sheet of the shared stash has no close cross (TASK-153) and is not concerned.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With the sheet of a character open and no floating card, dialog nor menu open, Escape closes the sheet and the list of the characters shows again, with the focus back on the row of the character
- [x] #2 With a floating card, a dialog or a menu open, Escape closes that one first and the sheet stays; a second Escape then closes the sheet
- [x] #3 The key is described in functional-specification.md and in ui-design.md, and tests cover the order of the closings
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
| 1 | 1 | frontend-developer | `CharactersView.vue` listens to Escape on the page and closes the open character sheet; `PopWindow`, `SizeSelect` and `floatingCards.ts` tell the page that they used the key | 1fb1b61f, 2c379d17, 91e0ae4f, 7ecddf5b | PASS on 465aa5fa: 3734 tests in 155 files | Done |
| 2 | 2 | frontend-developer | Defect of the review: a menu or a list open without the focus let the sheet close; `dropdown.ts` hears the key on the document while a list is open | 7fc8fced, 6c6cf2aa | PASS on 903ec72c: 3758 tests in 155 files, 100% | Done |
| 3 | 3 | frontend-developer | Defect of the review: a floating card closed under a window without the focus | 4b43baff | PASS on c0236e22: 3812 tests in 156 files, 100% | Done |
| 4 | 4 | frontend-developer | Defects of the review: the focus in a toast let the sheet close before a list or a card; a list closed under a window. New module `escape.ts` (`openWindows`, `floatingAround`) shared by `dropdown.ts`, `floatingCards.ts` and `CharactersView.vue` | 347d70b5 | developer: 3817 tests in 156 files | Done |
| 5 | 5 | frontend-developer | Merge of main with TASK-153 (conflict in `CharactersView.vue`); Escape on the stash sheet added then reverted on the user decision; a test states that the stash sheet stays; last fact of the review | 2cac342d, 454814e0, e4eb8500, 846cb6cf, b93c0329 / merge of main 1918a445, merge 09b97b16 | PASS on 1918a445: 3884 tests in 159 files, 100% lines (4737) and branches (3628), ledger empty, build OK | Done |
| each | review | doc-reviewer | Wording of the documents after each increment | 8f49ad9c, f1000468, 54e3f541, b93c0329 | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The focus after the close does as the cross does (criterion 1 said "back on the row of the character": the cross does not do it either, both behave the same) | user |
| 2026-12-23 | A docked card or a chosen detail does not keep the sheet open: Escape closes the sheet | user |
| 2026-12-23 | A filter field that holds a text keeps the sheet: Escape first belongs to the field | user |
| 2026-12-23 | Escape does nothing on the sheet of the shared stash, which has no cross and is left by the column of the locations; what is open over it still closes | user |
| 2026-12-23 | Nothing under an open window closes, and a toast is not a reason to let the key pass (`.floats:not(.toast)`) | developer, accepted by the orchestrator |

| Check | Result |
|---|---|
| Final runner | PASS on 1918a445 (the commit after it holds documents only; same front end as the merge 09b97b16): 3884 tests in 159 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Shared modules touched | `dropdown.ts` (size list, export menu, favourite star, selection bar, chart of the Collection), `floatingCards.ts` (sheet, wall of the Collection, Transfer, Favourites), `PopWindow.vue`: their tests are green |
| Not checked | nothing was tried in a real browser (all under happy-dom); the toast tests use an element with the same classes, not the toast of `App.vue`; a native select with Escape |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 28 findings, 28 accepted, 0 new, 0 stale |

Documents modified: functional-specification.md (EF-PERS-05, EF-PERS-12, EF-COF-01, RG-PERS-05), frontend.md, frontend-item-move.md, frontend-character-sheet.md, ui-design.md, ui-design-character-sheet.md, architecture.md, testing.md.

Definition of Done item 3 left unchecked: the user guide follows in TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Escape closes the open sheet of a character and shows the list again, after what is open over the sheet: a window, a menu, a list, a pinned detail, the floating card in front. Nothing under an open window closes. The sheet of the shared stash is not concerned. Merge commit 09b97b16 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
