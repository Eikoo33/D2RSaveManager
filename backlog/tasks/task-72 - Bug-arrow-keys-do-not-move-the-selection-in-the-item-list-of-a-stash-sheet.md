---
id: TASK-72
title: 'Bug: arrow keys do not move the selection in the item list of a stash sheet'
status: Done
assignee: []
created_date: '2026-12-18T10:43:24Z'
updated_date: '2026-12-18T11:06:06Z'
labels:
  - frontend
milestone: m-9
dependencies: []
modified_files:
  - frontend/src/listKeys.ts
  - frontend/src/listKeys.test.ts
  - frontend/src/components/StashDetail.vue
  - frontend/src/components/StashDetail.test.ts
  - frontend/src/components/CharacterDetail.vue
  - frontend/src/components/ItemsView.vue
  - doc/functional/functional-specification.md
  - doc/technical/frontend.md
  - doc/technical/frontend-character-sheet.md
  - doc/technical/architecture.md
  - doc/development/testing.md
type: bug
ordinal: 80000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User report of 2026-12-18. On the sheet of a shared stash, the up and down arrow keys do not change the selected item of the list, while they do on the Items tab of a character sheet (EF-PERS-06) and in the Items view (EF-RECH-06). Cause read in the code: StashDetail.vue has no keyboard handler; CharacterDetail.vue has one (onKey, navigable). The user guide says that the selection works with the keyboard everywhere.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 On a stash sheet, the down and up arrows select the next and the previous item of the list, in the displayed order, through the expanded groups and sub-groups only; they stop at the first and at the last item
- [x] #2 The list scrolls so that the selected item stays visible, and the item card and the layout follow the selection
- [x] #3 The keyboard navigation of the character sheet and of the Items view is unchanged
- [x] #4 The functional specification and frontend.md describe the navigation of the stash sheet
- [x] #5 The arrows keep their own behaviour in a drop-down list, and typing in the filter field still works; with no item shown nothing happens
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
- [ ] #6 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #7 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #8 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #9 groma scan and groma lint run after the merge and reported
- [ ] #10 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | New composable useListKeys (listKeys.ts) holding the arrow-key logic that CharacterDetail and ItemsView each had; StashDetail gets navigable (items of the expanded groups, stacks left out), listEl and the keydown handler on the whole sheet; 9 tests added, 7 red before the fix; no existing expectation changed | bd50a365 / not merged | frontend-test-runner: 83 files, 1467 tests, coverage gate without gap (93 files), build without error | done |
| 1 | 2 | orchestrator | Documents: functional-specification.md (EF-COF-05), frontend.md, frontend-character-sheet.md, architecture.md, testing.md | 8e68ba58 / not merged | links: 30 files, 0 broken | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The stacks of the Runes, Gems and Materials tabs are not walked through by the arrows: a click does not select them either | developer |
| 2026-12-18 | The sub-groups of the special tabs do not collapse, so the criterion only applies to the groups | developer |
| 2026-12-18 | The arrow-key logic is shared by the two sheets and the Items view in one module | developer |
| 2026-12-18 | New requirement EF-COF-05 for the stash sheet, EF-PERS-06 unchanged | orchestrator |

| 2026-12-18 | Groma: listKeys.ts goes into the component Sheet list helpers; the accepted finding on the two onKey is removed from tools/groma-accepted.txt | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
On the sheet of a shared stash, the up and down arrow keys now move the selection through the item list (new requirement EF-COF-05).

- Cause: StashDetail.vue had no keyboard handler.
- New composable useListKeys (frontend/src/listKeys.ts), shared by CharacterDetail, StashDetail and ItemsView, which each held or lacked the same logic; the behaviour of the character sheet and of the Items view is unchanged (no existing expectation modified).
- The stash sheet walks through the items of the expanded groups in the displayed order; the stacks of the Runes, Gems and Materials tabs are left out, since a click does not select them either.
- 9 tests added (7 red before the fix).
- Documents: functional-specification.md (EF-COF-05), frontend.md, frontend-character-sheet.md, architecture.md, testing.md. The user guide already says that the selection works with the keyboard; no screenshot shows it.

Merge commit: 03420018 on main. Ships in release 1.6.

Checks: frontend-test-runner on the branch tip, whose tree is the merged one (83 files, 1467 tests, coverage gate without gap, build without error); rust-test-runner on main 03420018 (GATES OK, 2460 passed, 1 ignored); groma scan (the new file put into Sheet list helpers on the user's choice) and lint (29 findings, 29 accepted, 0 new, 0 stale line).

Not checked: the behaviour in a real browser.
<!-- SECTION:FINAL_SUMMARY:END -->
