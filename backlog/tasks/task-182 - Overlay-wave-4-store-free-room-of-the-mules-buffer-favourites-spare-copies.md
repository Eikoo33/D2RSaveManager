---
id: TASK-182
title: >-
  Overlay wave 4: store (free room of the mules, buffer, favourites, spare
  copies)
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:46Z'
updated_date: '2026-12-30T19:16:02Z'
labels:
  - backend
  - frontend
milestone: m-13
dependencies:
  - TASK-181
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 190000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Fourth wave: where to put an item and what can be given away. Shown in the overlay and in the ordinary application. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 For a chosen size, the mules are listed by free room, with the number of items of that size that still fit and the free spots on their grids
- [x] #2 The rule of a spare copy and of an item better than the worn one is defined with the user, documented and shown
- [x] #3 Each rule is also shown in the matching screen of the ordinary application
- [x] #4 The Lists view of the overlay shows the favourite lists and the move buffer (the buttons of the card come with TASK-180)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 1 | R1 | rust-developer | rule of the spare copies and of "better than what is worn", route GET /api/spare, contract, golden files, business-rules.md | 5d3b4907, 871ae269, 0b18cfbe, d23ce915 / 46eb5f9f | Rust GATES OK at d23ce915 (4373, 3 ignored); front green: 5358 tests, build ok | merged |
| 1 | F1 | frontend-developer | overlay: tab bar Search / Lists, view Lists (favourites and buffer, see and remove), commands /buffer and /fav | 77988a79 … 10bc70fd / c0376572 | front green: 5302 tests, 192 files, 100 %, gate 253 files, build ok | merged |
| 2 | F2 | frontend-developer | overlay: tab Mules, free room for a size over every folder, command /room with a size; fix: an older reading no longer brings back a removed item | de562951, c2ba426c, 88c310bc / fa20846c | front green: 5358 tests, 193 files, 100 %, gate 259 files, build ok | merged |
| 3 | F3 | frontend-developer | spare copies: part of the tab Mules with /spare, sub-tab of the Transfer tab with "Put all in the buffer" | 9ef40de3 … 8df0233a / e1bc6762 | front green: 5431 tests, 196 files, 100 %, gate 267 files, build ok | merged |
| 4 | R2 | rust-developer | an item seen twice (same game identifier, same content) counts once, the active one first | 5e8ebe37, fa4a8f1f / 4c33d45a | Rust GATES OK at fa4a8f1f (4378 passed, 3 ignored) | merged |
| 4 | F4 | frontend-developer | tab Mules of the overlay in three parts: free room, spare copies, better than worn | e3e1317f, e1b21893 / f56706c1 | front green: 5446 tests, 196 files, 100 %, gate 269 files, build ok | merged |
| 5 | D | frontend-developer, doc-reviewer, orchestrator | wording and facts of 10 documents reviewed, user guide with one new screenshot and three retaken, PDF | 9a17ec85 … 41e08db1 / ecdb4583 | front green on the final result at 41e08db1: 5446 tests, 100 %, build ok; doc_links 0 problem | merged |
| 6 | R3 | rust-developer | what a mule or its mercenary wears is stored, and takes no cell | 581b89e4 / a4f36612, 1eed6db6 | Rust GATES OK at 581b89e4 (unit 3582, integration 747, golden 52, measure 2; 3 ignored) | merged |
| 6 | F5 | frontend-developer | no number for a copy without a cell, title without a number when there is no cell to free | d59c2522 / 1eed6db6 | front green at a4f36612: 5453 tests, 196 files, 100 %, gate 269 files, build ok | merged |
| 7 | R4 | rust-developer | route GET /api/items/ids: the ids of the items that a text finds, same search as the Items tab | 17b3a851 / 38e23744 | Rust GATES OK at 17b3a851 (unit 3584, integration 748, golden 52, measure 2; 3 ignored) | merged |
| 7 | F6 | frontend-developer | the field of the overlay filters the tab and the part shown; search field in the sub-tab Spare copies; the buffer button takes the rows shown; fix: a size button no longer flickers under the mouse, with a guard on every hover rule | e9835c9b, 1489107a, guide bffa4140 / 38e23744 | front green at 297b3fab: 5496 tests, 197 files, 100 %, gate 270 files, build ok | merged |

| Route | Answer |
|---|---|
| GET /api/spare | better: pairs worn / stored; spare: copy, the kept copy that makes it spare, cells; cells: total |
| GET /api/items/ids?q= | the ids of every copy that the text finds, in the order of the scan |
| 8 | F7 | frontend-developer | application: the two cards of a row side by side, aligned, with bands, highlighted lines and gaps | 7e76991c / 6ea8524b | front green at 7e76991c: 5563 tests, 200 files, 100 %, gate 276 files, build ok | merged |
| 8 | R5 | rust-developer | window of the overlay two cards wide, field `with`, place beside the panel, the panel makes room | 1bb16bd1, 91c00471, fd3b1805 / 6ea8524b | Rust GATES OK at 6ea8524b (unit 3615, integration 748, golden 52, measure 2; 3 ignored). Mutations of the diff at 91c00471: 214, 152 caught, 61 unviable, 1 missed, which has its test since fd3b1805 | merged |
| 8 | F9 | frontend-developer | new names: Sort out, Upgrades, Not as good or the same; band "not as good" / "the same" | d914f3b5 / 6ea8524b | front green at d914f3b5: 5564 tests, 200 files, build ok | merged |
| 9 | F8 | frontend-developer | overlay: the page shows the two cards in one window, colours of the rows | 0fcc0804 / 6ea8524b | front green at 59fcbf40: 5635 tests, 201 files, 100 %, gate 277 files, build ok | merged |
| 9 | F10 | frontend-developer | no text speaks of giving, selling nor trading an item | 59fcbf40 / 6ea8524b | same run as F8 | merged |
| 10 | F11 | frontend-developer | fix: the long lists of spare copies draw their rows little by little | 16338400 (same content as 5b2dde22) / cf6bb178 | front green at cf6bb178: 5653 tests, 202 files, 100 %, gate 279 files, build ok | merged |
| 10 | D2 | frontend-developer, doc-reviewer, orchestrator | user guide, six screenshots, PDF; wording and facts of 6 documents reviewed | da88db69 … 0d5cf0f6 / dc97adbc | doc_links 0 problem | merged |
| 11 | F12 | frontend-developer | fix: the favourites and the buffer of the overlay draw their rows little by little; English placeholder "Filter these copies…" | a2f62353, 31a42ef3, ae6d310c / da3c9329 | front green at ae6d310c: 5667 tests, 202 files, 100 %, gate 279 files, build ok | merged |
| 12 | F13 | frontend-developer | fix: application, the Favourites sub-tab, the buffer and the favourites strip of Move draw their rows little by little; another list opens from its top | 1afbe6e5 / 2b5548b3 | front green at 1afbe6e5: 5683 tests, 202 files, 100 %, gate 279 files, build ok | merged |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-28 | Wave 4 is launched while TASK-181, TASK-198 and TASK-201 are still open | user |
| 2026-12-28 | Spare copy: a double that a kept copy equals or beats on every roll. No score (TASK-200 is not needed) | user |
| 2026-12-28 | A worn copy, or a charm in the inventory of a character that is not a mule, is never spare. It counts as a kept copy | user |
| 2026-12-28 | Only alike copies are compared: same base, same ethereal state, same number of sockets. A filled copy and an empty one are never compared | user |
| 2026-12-28 | Better than what is worn: same item only, better on at least one roll and worse on none. No try-on (TASK-199 is not needed) | user |
| 2026-12-28 | Free room and spare copies: every folder, archives included, for the game mode shown | user |
| 2026-12-28 | Overlay: tab bar Search / Mules / Lists, plus the commands /room, /spare, /buffer and /fav | user |
| 2026-12-28 | Application: spare copies in a new view of the Transfer tab | user |
| 2026-12-28 | View Lists of the overlay: see and remove. Lists are created, renamed and deleted in the application | user |
| 2026-12-28 | A roll without value or out of its range is not compared. Random skills or class that differ make two copies unlike | orchestrator, to show the user |
| 2026-12-28 | A filled copy is never spare and makes no copy spare, even beside another filled copy | orchestrator, to show the user |
| 2026-12-28 | Better than what is worn ignores the sockets and their content, since a worn item is nearly always filled | orchestrator, to show the user |
| 2026-12-28 | Overlay: any change of the text goes back to the tab Search. Removing an item asks a question only when the item is no longer in the saves | developer, told to the user |
| 2026-12-28 | An item that has left the buffer is announced once, by the first of the overlay and the application that reads it | developer, told to the user |
| 2026-12-28 | The defence of an item counts as a roll, the higher the better: a Harlequin Crest has no other variable value | developer, from the example given to the user |
| 2026-12-28 | The charges left are ignored, since a vendor recharges them. The skill, its level and its maximum of charges must be the same | orchestrator, to show the user |
| 2026-12-28 | A stored copy better than a worn one is never spare | orchestrator, to show the user |
| 2026-12-28 | What a mule or its mercenary wears is stored: it can be spare, nothing is shown as better than it (replaces the first choice, "worn") | user; the mercenary and "nothing better" deduced by the orchestrator, told to the user |
| 2026-12-28 | A copy worn by a mule takes 0 cell | orchestrator, told to the user |
| 2026-12-28 | The search field filters the tab and the part shown, with the search of the Items tab (replaces "any change of the text goes back to the tab Search") | user, after a trial on a test server |
| 2026-12-28 | With a filter, the buffer button takes the rows shown only | user |
| 2026-12-28 | Free room: the text filters the mules by their name. A text that starts with "/" is still a command | orchestrator, told to the user |
| 2026-12-28 | Trial above the game: later, with the waves 1 to 3 | user |
| 2026-12-28 | Groma: the 32 elements of the wave described, none moved nor grouped (af0e9aac) | user |
| 2026-12-28 | Belt, cursor, corpse and iron golem are left out, and so are the quest uniques | developer, to show the user |
| 2026-12-28 | The stored items of an archived character of the same name as an active one are spare behind the active ones | developer, to show the user |
| 2026-12-28 | Free room: equal mules are sorted by name then by folder. The last size is kept until the overlay restarts. The mules without room come last, muted | developer, told to the user |
| 2026-12-28 | While the panel is folded on the tab Mules, the mules are read again at each change of the saves: the cost is low (61 mules, 0.04 s for the server) | orchestrator, told to the user |
| 2026-12-28 | Groma finding readFavourites / readBuffer accepted (48d62a17) | user |
| 2026-12-28 | The same item seen twice (same game identifier, same content), as in an old copy of a character in an archive folder, is ignored. The real doubles of the archives stay listed | user |
| 2026-12-28 | Overlay: the tab Mules has three parts, free room, spare copies and better than worn. /spare shows the spare copies at once | user |
| 2026-12-28 | The name "Exemplaires en trop" / "Spare copies" is kept, with its sentence always visible | user |

| Reference saves | Rows |
|---|---|
| better than what is worn | 6 |
| spare copies | 36, 102 cells (43 and 129 before increment R2) |

| Check on the final result (feature/overlay, 38e23744) | Result |
|---|---|
| Rust, at 17b3a851 (the backend did not change after it) | GATES OK, mutations not run |
| Front end, at 297b3fab | green |
| groma scan | run after each merge |
| groma lint | 33 findings, 33 accepted, 0 new |
| Overlay window above the game | not tried yet, postponed by the user: the page was only seen in a headless browser |

| Documents modified |
|---|
| README.md; doc/index.md; user-guide.md and its PDF; functional-specification.md; business-rules.md |
| api.md; openapi.yaml; data-model.md; rules-implementation.md; architecture.md; frontend.md; frontend-character-sheet.md; frontend-item-move.md; ui-design.md |
| development.md; testing.md; overlay-study.md; overlay-v1-mockup/README.md; new-item-location.md; new-item-quality-or-field.md; new-language.md; new-save-format.md |

| Date | Decision (two cards, names, wording) | By |
|---|---|---|
| 2026-12-28 | two cards side by side (mockup A), in the application and in the overlay, for both lists, with the numeric gap | user |
| 2026-12-28 | the two cards are perfectly aligned, line by line | user |
| 2026-12-28 | the bands use the words of the row ("This one", "Kept", "Worn"), the row the colours of the cards | user |
| 2026-12-28 | names: "Faire le tri" / "Sort out", "Améliorations" / "Upgrades", "Moins bons ou pareils" / "Not as good or the same"; application and overlay; order of the windows and command /spare unchanged | user |
| 2026-12-28 | band of the spare card: "moins bon" / "not as good" | user |
| 2026-12-28 | the same band says "pareil" / "the same" when the values are equal | orchestrator, told to the user |
| 2026-12-28 | no text speaks of giving, selling nor trading an item: the user plays offline (.claude/rules/offline-wording.md) | user |
| 2026-12-28 | overlay: one wide window for the pair, not two windows; stacked on a screen under 1274 logical pixels | orchestrator, told to the user |
| 2026-12-28 | overlay: the buttons of the buffer and of the favourites are only on the card of the copy of the row; when the comparison is no longer true, this card stays alone | developer, told to the user |

| Freeze at the click, 585 rows, headless Edge | Before | After |
|---|---|---|
| overlay | 265 to 540 ms | 8 to 31 ms |
| application | 80 to 130 ms | 11 to 18 ms |

| Check on the final result (feature/overlay, dc97adbc) | Result |
|---|---|
| Rust, at 6ea8524b (the backend did not change after it) | GATES OK |
| Front end, at cf6bb178 (the code did not change after it) | green |
| Alignment of the two cards, headless Edge | 0.00 px on 25 to 28 parts per pair |
| groma scan | aa53b81a |
| groma lint, at 1f24c5c3 | 34 findings, 34 accepted by the user, 0 new; the 8 new elements are described |
| Buffer and favourite lists of the overlay, 585 rows | freeze at the opening: 100 to 140 ms before F12, 8 to 21 ms after |
| Window of the pair above the game | not tried yet |

| Transfer tab of the application, 585 items, freeze at the opening | Before F13 | After |
|---|---|---|
| Favourites sub-tab | 150 to 210 ms | 10 to 13 ms |
| Move, buffer alone | 70 to 100 ms | 8 to 10 ms |
| Move, two full owners | 100 to 140 ms | 70 to 145 ms: the grids of the owners, not treated |

**Merge into `main` (2026-12-30).** The user asked for it before the waves 5 to 8. `feature/overlay` is merged into `main` by `7db080dce`, version 2.0.0-beta.

| Check | Result |
|---|---|
| Rust, at `4b9e57358` (the backend did not change after it), without mutations | GATES OK, 4856 passed, 3 ignored |
| Front end, at `7d165359a` (the code did not change after it) | green, 6298 tests, 223 files |
| groma scan and lint, at `7db080dce` | map unchanged, 35 findings, 35 accepted, 0 new |

The task stays open until the second trial in the game.
<!-- SECTION:NOTES:END -->
