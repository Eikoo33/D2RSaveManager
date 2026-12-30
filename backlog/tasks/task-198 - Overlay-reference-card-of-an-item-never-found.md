---
id: TASK-198
title: 'Overlay: reference card of an item never found'
status: In Progress
assignee: []
created_date: '2026-12-26T17:13:27Z'
updated_date: '2026-12-30T19:16:04Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-13
dependencies: []
type: feature
ordinal: 206000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's decision (2026-12-26, questions of TASK-181): the reference card leaves TASK-181 and becomes this task. It shows an item of the catalogue that the user does not own, described from the game tables with the range of each variable value. It opens from the never-found line of the overlay and from a missing tile of the Collection tab of the application. Runewords have no reference card (user decision). Open points, to ask when the task is launched: the level used for the per-level values (99 or the level of a character), what is shown for a row whose property codes the tables do not know (known lines with a note, or no card), the application screen of each rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 From a never-found line of the overlay, a card shows the item with the range of each variable value
- [ ] #2 From a missing tile of the Collection tab, the same card opens in the application
- [ ] #3 A fixed value is shown as the game writes it, a variable value with its minimum and its maximum
- [ ] #4 business-rules.md gives the rule of the description from the tables, with its sources, and functional-specification.md the requirement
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
| 0 | study | Plan | what the tables give, the API, the front, increments, questions | | | | done |
| 1 | 1 | rust-developer | range and decimal arguments of the game string formatter | | 2e01219a, 6478fde7, 9e1d2b50 / be8860a8 | GATES OK on the merged result, 3948 passed, 3 ignored | merged |
| 1 | 2 | rust-developer | defense range, durability and throw damage of a base read from the tables | | add7599e, 5991c03e, 0ac98dda / 2c08a048 | GATES OK on the merged result, 3957 passed, 3 ignored | merged |
| 1 | 3 | rust-developer | properties that the tables give and that are not yet described from a row: charges, fixed sockets, indestructible, ethereal, reanimate, random skills; verdict "not described" | | bbf2fefd, c2d6da0b, e7abb187, 397c700b, c03892ed / 3e332123 | GATES OK on the merged result, 3976 passed, 3 ignored | merged |
| 1 | 4 | frontend-developer | type of the answer, client call, text component of a reference item, fixture, labels | | dc1e6894, 02d8e102, f38129fa, d159f3c0 / 66cf448d | green on the merged result: 4888 tests in 184 files, 100 %, gate 235 files, build without warning | merged |
| 2 | 5 | rust-developer | lines with ranges: groups, pairs, order of the game, rule per level | 1 | 183217fe, b556acd7, f7d525f2, aa7d44be, 87497f88, 2e2da220, cc346c45, ccb67f93 / 1ee5c2b8 | GATES OK on the merged result, 4045 passed, 3 ignored, no golden file changed | merged |
| 2 | 6 | rust-developer | base part: requirements, defense, damage, durability | 2 | 606c9f07, 7f7ff804, 3fd594f9, c1534280, 9d49b77b, 5c9d8b5f, 9fa8e26b / 6625cb6c | GATES OK on the merged result, 4062 passed, 3 ignored, no golden file changed | merged |
| 2 | 7 | frontend-developer | overlay: reference card, never-found lines opened by click and by the keyboard | 4, TASK-201 F1 | d81b5069, bb13d9e2, d65aed3a, 63a9b2dc, 87a250c4, 3babd629, 9fe09ebe, 422aeefb / eb547124 | GREEN, 5039 tests in 187 files, gate 240 files, build ok | merged |
| 2 | 8 | frontend-developer | Collection tab: a missing tile opens the card | 4 | 946256d2, 8b8a1837, 8aaa27e6, 4fe7ad53, 565f1508 / ac1335bb | green: 5007 tests in 186 files, 100 %, gate 239 files, build without warning | merged |
| 3 | 9 | rust-developer | description of a catalogue entry: lines, own, partial and full set bonuses, note; golden files | 3, 5, 6 | 7a9bd2e2, 1abb979b, 97faaace, 1d483ccc, 2fd85bc9, a1e24d72, 5754f951, 86ff0ffd, 19bd1fef, 92e3d125, 494d0ad7 / cdb3295b | GATES OK, 4084 passed, 3 ignored; golden files describe/reference added, no other changed | merged |
| 4 | 10 | rust-developer | use case, route GET /api/reference, contract, golden files of the API | 9 | 31a376ba (last) / 0a34c492 | GATES OK, 4091 passed, 3 ignored; 12 API goldens added, none modified | merged |
| 5 | 11 | frontend-developer, doc-reviewer | check on the real answer: fixture made of real answers of the route, type, refusals; technical and functional documents. User guide, screenshots and PDF wait for the end of the overlay feature | 7, 8, 10, 12 | 673a46e7, 14f7b797, 8e712886, 57323efb / b6fcfe0e | GREEN, 5061 tests in 187 files, 100 %, gate 240 files, build ok | merged |
| 5 | 12 | rust-developer | always-ethereal reference items (+50 % damage and defense, requirements, durability), required level counting the skills given; `ItemBase.no_durability` removed (approved by the user) | 9 | c0a943d7, 91482180, 657d6986 / b526f130 | GATES OK, 4096 passed, 3 ignored; only describe/reference goldens and openapi.yaml changed | merged |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | Launched with TASK-201, after wave 3 | user |
| 2026-12-27 | A value per level is written as its rule alone, without a level ("+1.25 to Life per level"): no level is chosen | user |
| 2026-12-27 | A row with a property code the tables do not know: the card shows the known lines, and a note says that a property could not be described | user |

| 2026-12-27 | Runes have no reference card: unique and set items only | user |
| 2026-12-27 | Defense: the range of the base, and the percent line apart; nothing computed | user |
| 2026-12-27 | Weapon: the damage of the base is shown (one hand, two hands), without the percents of the item | user |
| 2026-12-27 | Every kind of property the tables give is described in this task (charges, fixed sockets, indestructible, ethereal, reanimate, random skills) | user |
| 2026-12-27 | A never-found line opens the card by a click and by the keyboard; a code the tables do not know stays under the note until a check in the game | orchestrator, to show the user |

| 2026-12-27 | A positive range is written with a hyphen, like the game strings; a range that starts below zero is written "(-90 – -70)" without a plus sign | developer, to show the user |
| 2026-12-27 | The reference card shows the durability of a bow like the card of an owned bow; the damage only for a weapon; a line for the throw damage of a throwing weapon | orchestrator, to show the user |
| 2026-12-27 | A fixed "Requirements -x%" of the row is applied to the requirements; with a range, the requirement stays unreduced and the line gives the range | orchestrator, to show the user |

**Merge into `main` (2026-12-30).** The user asked for it before the waves 5 to 8. `feature/overlay` is merged into `main` by `7db080dce`, version 2.0.0-beta.

| Check | Result |
|---|---|
| Rust, at `4b9e57358` (the backend did not change after it), without mutations | GATES OK, 4856 passed, 3 ignored |
| Front end, at `7d165359a` (the code did not change after it) | green, 6298 tests, 223 files |
| groma scan and lint, at `7db080dce` | map unchanged, 35 findings, 35 accepted, 0 new |

The task stays open until the second trial in the game.
<!-- SECTION:NOTES:END -->
