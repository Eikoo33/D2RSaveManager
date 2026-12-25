---
id: TASK-190
title: Crossed answers and failed readings show outdated or mixed data
status: Done
assignee: []
created_date: '2026-12-25T20:40:04Z'
updated_date: '2026-12-25T23:36:44Z'
labels:
  - frontend
milestone: m-14
dependencies: []
type: bug
ordinal: 198000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while fixing TASK-187 (views read again in place), by reading the code of the 1.8.x branch; none was reproduced in a test yet, and all existed in 1.8. A view reads its data again at each scan and when the user changes what is shown. When two readings cross, or when one fails, some views keep or show the wrong answer until the next scan. Nothing is written nor lost: only the display is wrong for a while. Five places: (1) SetPanel.vue: two readings of the same set cross, the older answer arriving last is shown and cached; (2) CharacterDetail.vue: load() has no request number, so going quickly from character A to B, a late answer of A replaces that of B; (3) CharacterDetail.vue: when the reading of another character fails, the sheet keeps the data of the previous character under the name of the new one (CharactersView mounts it without a key); (4) ItemsView.vue: after a new search that failed, the old rows stay and Show more adds rows of the new filters under them; (5) CharactersView.vue: the calls of loadSpaces share spaceLoading, so the end of an older reading (another folder) can clear it too early and show the no-room text for a moment. TASK-187 already fixed the same crossing for the copies under a card (useCopiesLoading: only the last reading started counts). Fixed on the patch branch 1.8.x (user decision, 2026-12-25).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Pieces of a set: only the answer of the last reading started is shown and cached, even when two readings of the same set cross
- [x] #2 Character sheet: a late answer of a character that is no longer shown never replaces the data of the character shown
- [x] #3 Character sheet: when the reading of another character fails, the sheet does not show the data of the previous character under the new name
- [x] #4 Items tab: after a new search that failed, Show more never adds rows of the new search under the rows of the old one
- [x] #5 Room search on the mules: the end of an older reading never shows the no-room text while a newer reading is still running
- [x] #6 Each of the five cases is first reproduced by a test seen red, or reported as not existing with a guard test
- [x] #7 frontend.md and frontend-character-sheet.md say what each view does when readings cross or fail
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
2026-12-25: work branch wt/t190 from 1.8.x (7c3ba1de), frontend-developer at work. For the failed reading of another character and for Show more after a failed new search, the developer takes the simplest behaviour and lists it as a choice to confirm with the user.

Decisions (2026-12-25 and 2026-12-26):

| Date | Decision | By |
|---|---|---|
| 2026-12-25 | The neighbouring defects found by the reviewers are fixed in this task: pieces of a former set under another item, sheet not emptied while another character is read, "Show more" just after a keystroke, free spots read before a scan, lists of the Characters tab | user |
| 2026-12-26 | Items tab, after a search that failed: the rows and the counts are emptied, the error message shows with a button "Retry". It replaces "Show more runs the search again" | user |
| 2026-12-26 | The chosen owner stays in the list of the owners, without a number, when the results do not offer it | developer, accepted by the orchestrator |
| 2026-12-26 | "No character matches." instead of "No mule has room…" when the filter by name hides the mules with room | developer, accepted by the orchestrator |

Left out, known: with a class filter, the no-room sentence only speaks of the mules of that class.

Checks:

| Check | Result |
|---|---|
| frontend-test-runner on `66177238` (branch holding all of `1.8.x`) | 4103 tests in 162 files, 100 % lines and branches, ledger empty, build green |
| rust-test-runner on `265a0c74` (front and documents only changed afterwards) | GATES OK, 3403 passed, 2 ignored |
| groma scan and lint on `1.8.x` after the merge | no change; 25 findings, 25 accepted, 0 new |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into `1.8.x` as `bf5177d2`; ships in release 1.8.1. A late or failed reading no longer shows outdated or mixed data: pieces of a set, sheet of a character, results and "Show more" of the Items tab, free spots of the mules, lists of the Characters tab. After a search that failed, the Items tab empties its results and offers "Retry". Documents: functional-specification.md (EF-SCAN-07, EF-RECH-03, EF-RECH-04, EF-MULE-04), frontend.md, frontend-character-sheet.md, ui-design.md, ui-design-character-sheet.md, testing.md. Front end: 4103 tests, 100 % lines and branches. The user guide does not describe these cases; no screenshot changed.
<!-- SECTION:FINAL_SUMMARY:END -->
