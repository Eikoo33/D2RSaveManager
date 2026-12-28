---
id: TASK-223
title: >-
  Poison of an item with two poison sources in its sockets: the lengths are
  summed instead of averaged
status: Done
assignee: []
created_date: '2026-12-27T20:53:50Z'
updated_date: '2026-12-27T21:23:19Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 231000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the game check of TASK-31 (2026-12-27, Urdyl). A Trident with 2 sockets holds a Tal rune and a Perfect Emerald. The game shows on its card '+176 poison damage over 6 seconds'. The application shows '+353 poison damage over 12 seconds'. The mercenary Durga (level 90, act 2) deals 191-215 without weapon and 391-430 with this Trident in the game. The application gives physical 215-254, which is right (391 - 176 and 430 - 176), and poison 352 over 12 seconds, which is wrong. The rule already written for several items holds inside one item too: the damages per frame add up and the length is the mean of the lengths.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The card of the Trident socketed with Tal and a Perfect Emerald shows +176 poison damage over 6 seconds
- [x] #2 The mercenary's damage with this Trident counts a poison of 176, total 391-430 as in the game
- [x] #3 business-rules.md and rules-implementation.md give the rule for the sockets of one item, with this check in the game
- [x] #4 The golden files that change are reviewed: only poison lines of items with several poison sources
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | Mean of the poison lengths of the sources of one item, on the card and in the damage; three tests; documents | d9aca2f1, 5718dcfc / 350cb713 | Rust GATES OK, 3680 passed, 2 ignored (with TASK-32 merged) | Done |
| 1 | 2 | doc-reviewer, orchestrator | Wording of business-rules.md and rules-implementation.md | 7cc4833b / 350cb713 | - | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | Inside one item, the damages per frame add up and the length is the mean of the lengths, as between items | user's captures of the Trident (176 over 6 seconds) |
| 2026-12-27 | Each length counts once in the mean when an item with two poisons is worn with another poison item (261 for the Trident with Wormskull; 274 if the mean of the Trident came first): deduced, to check in the game | developer |
| 2026-12-27 | The cold length is left as it is: summed, never shown nor used | developer |

| Check | Result |
|---|---|
| Red seen | card +353 over 12 s, mercenary poison 352, Trident of Blight with Tal 139 over 8 s |
| Arithmetic | Tal 154 per frame over 125 frames, Perfect Emerald 143 over 179; 297 x 152 / 256 = 176 |
| Rust runner on the branch with main merged | GATES OK, 3680 passed, 0 failed, 2 ignored, openapi copies identical, no golden file changed |
| groma scan and lint after the merge | 30 findings, 30 accepted, 0 new, 0 stale |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by 350cb713. Ships in release 1.9. The card of an item and the damage of its wearer now take the mean of the poison lengths of the sources of the item. The Trident with Tal and a Perfect Emerald shows +176 poison damage over 6 seconds, and the mercenary deals 391-430, as in the game. No golden file changed. Documents: business-rules.md, rules-implementation.md, architecture.md, testing.md.
<!-- SECTION:FINAL_SUMMARY:END -->
