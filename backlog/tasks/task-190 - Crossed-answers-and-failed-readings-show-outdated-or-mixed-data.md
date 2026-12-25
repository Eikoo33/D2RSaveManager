---
id: TASK-190
title: Crossed answers and failed readings show outdated or mixed data
status: In Progress
assignee: []
created_date: '2026-12-25T20:40:04Z'
updated_date: '2026-12-25T21:07:47Z'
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
- [ ] #1 Pieces of a set: only the answer of the last reading started is shown and cached, even when two readings of the same set cross
- [ ] #2 Character sheet: a late answer of a character that is no longer shown never replaces the data of the character shown
- [ ] #3 Character sheet: when the reading of another character fails, the sheet does not show the data of the previous character under the new name
- [ ] #4 Items tab: after a new search that failed, Show more never adds rows of the new search under the rows of the old one
- [ ] #5 Room search on the mules: the end of an older reading never shows the no-room text while a newer reading is still running
- [ ] #6 Each of the five cases is first reproduced by a test seen red, or reported as not existing with a guard test
- [ ] #7 frontend.md and frontend-character-sheet.md say what each view does when readings cross or fail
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
2026-12-25: work branch wt/t190 from 1.8.x (7c3ba1de), frontend-developer at work. For the failed reading of another character and for Show more after a failed new search, the developer takes the simplest behaviour and lists it as a choice to confirm with the user.
<!-- SECTION:NOTES:END -->
