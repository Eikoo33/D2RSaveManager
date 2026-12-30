---
id: TASK-201
title: 'Overlay: side window for a chosen copy of an item'
status: In Progress
assignee: []
created_date: '2026-12-26T17:13:54Z'
updated_date: '2026-12-30T19:16:04Z'
labels:
  - frontend
  - backend
milestone: m-13
dependencies: []
type: feature
ordinal: 209000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-26, first asked during wave 2 of the overlay, confirmed in the questions of TASK-181): from the list of the copies of the overlay card, the user chooses a copy, and a second small window beside the card shows it, to compare the two. Open points, to ask when the task is launched: what the side window shows (the full description or only the differences), how it closes, where it goes when the card is at the edge of the screen, whether it can be pinned.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A click on a copy of the card opens a second window beside the card with that copy
- [ ] #2 The side window never takes the keyboard from the game
- [ ] #3 frontend.md, ui-design.md and functional-specification.md describe the side window
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Worktree branches from feature/overlay, merged back into it.

| Wave | # | Agent | Content | Waits for | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|---|
| 0 | study | Plan | how a card lives, where the number of copies shows, designs of the list, increments, questions | | | | done |
| 1 | R1a | rust-developer | a card for one copy: the copy in the opening message, in the address and in the identity of a card | | 9060fbe7, ce37fba0 / 3406e94d | GATES OK on the merged result, 3987 passed, 3 ignored | merged |
| 1 | R1b | rust-developer | the window of the list of the copies: opened and closed by the panel, beside it, never takes the keyboard; its closing told to the panel; log of a failed creation | R1a | aafa9f45, 303d7717, f7abaa0a, 3447beae, f4929fcb / 3406e94d | GATES OK on the merged result, 3987 passed, 3 ignored | merged |
| 1 | F1 | frontend-developer | grammar of the pages: messages, order, views, fake shell | | in wt/t201-f1 with F2 and F3 / a823dfd6 | with F3 | merged |
| 1 | F2 | frontend-developer | the card describes the chosen copy; a copy that is gone is said so | F1 | in wt/t201-f1 with F1 and F3, wording 43ddd7e4 / a823dfd6 | with F3 | merged |
| 2 | F3 | frontend-developer | the number of copies of a row opens the list; page of the list; Escape closes the list first | R1b, F1, the copies column fix of TASK-181 | b9545c40, 8b116513, 77e8f34e, d8f623f9, 01f9adb0, 2a1c2dde, 497f414a, ef095387 / a823dfd6 | green on the merged result: 4977 tests in 185 files, 100 %, gate 238 files, build without warning | merged |
| 2 | F4 | frontend-developer | the list of the copies shows only the copies found by the search | F3, TASK-198 #7 | 16ca1d2f (last) / 08af3998 | GREEN, 5052 tests in 187 files, gate 240 files, build ok | merged |
| 3 | F5 | frontend-developer, rust-developer | a row with several found copies opens the list (click, Enter); arrows and Enter in the list; Escape closes the list first; shell of the overlay adapted | F4 | 51decb96, a7bbec4d and the Rust shell / a5d0ea9c | green on the merged result | merged |
| 3 | F6 | frontend-developer, rust-developer | remarks of the user after a trial with the real windows: the list follows the clicks, reference card for the rows without a copy, card of an item only socketed | F5 | last 47146022 (front), 219e9d59 (Rust) / 6790daf0 | front GREEN, 5106 tests in 187 files, gate 240 files, build ok; GATES OK, 4105 passed, 3 ignored | merged |
| 3 | F7 | frontend-developer, rust-developer, doc-reviewer | head of the card (name as title, owner, badges and location, gold line); list and card on one side, mirrored to the left without room at the right; a pinned card on the place of the list moves beside it; the panel makes room by the shorter way and comes back when the list closes; a card that is not pinned follows the panel when its place changes | F6 | f72c93f1, 40690477, 6d8bf749, ba6c39f4, 481f3724, 957c49e9, d51a8e96, f566d4e9, 1382b5ec, 15d88196 / c2a7b880 | front GREEN on 40690477, 5111 tests in 187 files, gate 240 files, build ok; GATES OK on f566d4e9, 4121 passed, 3 ignored | merged |
| 3 | 4 | developers, doc-reviewer | functional documents, user guide at the end of the feature; trial with the real windows by the user | F3 | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | Launched with TASK-198, after wave 3 | user |
| 2026-12-27 | The side window only serves to choose a copy: it holds the list of the copies. A click on a copy opens a new card for that copy, beside; the first card stays | user |
| 2026-12-27 | The card of the chosen copy is a card like the others: it is pinned, moved and closed alone, and counts in the limit of 10 cards | user |

| 2026-12-27 | It works like a menu: a click on the number of copies (when there is more than one) opens the list of the copies, and a click on a line opens the card of that copy | user |

| 2026-12-27 | The list of the copies opens in a real small window beside the panel, not under the row | user |
| 2026-12-27 | A click elsewhere on a row with several copies opens the card of the group, as before | user |
| 2026-12-27 | The card of a chosen copy replaces the last card that is not pinned, like any result | user |
| 2026-12-27 | The list stays open after a choice; Escape closes the list first, then folds the panel | user |
| 2026-12-27 | No list on an answer line that has no row; the copies of a card are not clickable in this task | orchestrator, to show the user |
| 2026-12-27 | The card always opens against the panel, even after a list and a card were open | user |
| 2026-12-27 | The list opens at the right of the panel and the card at the right of the list | user |
| 2026-12-27 | Head of the card: the name of the item as title in place of the red line, then the owner, the badges and the location, then a horizontal gold line, then the rest; the name stays under the image too | user |
| 2026-12-27 | A pinned card on the place of the list moves beside the list; a card that is not pinned comes back against the panel when the list closes | user |
| 2026-12-27 | The list and the card open towards the left when there is no room at the right | user |
| 2026-12-27 | When two columns fit on neither side, the panel slides to make room, by the smallest move | user |
| 2026-12-27 | A card that is not pinned nor dragged follows the panel when the setting of its place changes | user |
| 2026-12-27 | When the list and a card already fit on one side, the list stays on that side; the panel only goes further away for one more pinned card | developer, to show the user |
| 2026-12-27 | Not seen on a real screen yet: the panel slides under the mouse, a dragged card may split the list and the card, the panel comes back without checking that the remaining cards fit | orchestrator, to show the user |

**Merge into `main` (2026-12-30).** The user asked for it before the waves 5 to 8. `feature/overlay` is merged into `main` by `7db080dce`, version 2.0.0-beta.

| Check | Result |
|---|---|
| Rust, at `4b9e57358` (the backend did not change after it), without mutations | GATES OK, 4856 passed, 3 ignored |
| Front end, at `7d165359a` (the code did not change after it) | green, 6298 tests, 223 files |
| groma scan and lint, at `7db080dce` | map unchanged, 35 findings, 35 accepted, 0 new |

The task stays open until the second trial in the game.
<!-- SECTION:NOTES:END -->
