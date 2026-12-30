---
id: TASK-271
title: >-
  New version of an item: tell that a found copy has the properties changed by a
  patch, and keep both versions
status: To Do
assignee: []
created_date: '2026-12-30T19:56:55Z'
labels:
  - backend
  - frontend
  - game-data
dependencies:
  - TASK-259
type: feature
ordinal: 279000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-30. When an item was just found, say that it is a **new version** of an item already owned. A new version is a copy whose properties were changed by one of the last patches of the game, so that it is worth keeping. **The old version is always kept too.** The design and the place of the interface and of the backend are to be studied.

**Example.** A patch changes the range or the properties of a unique. The copy found before the patch keeps its old properties. A copy found after it has the new ones. The player wants both, and wants to know it at the moment of the find.

**What exists already** (read in the code and in the documents on 2026-12-30).

| Fact | Where |
|---|---|
| A patch does not change the items already made. This is deduced from the game, to check | `business-rules.md`, "Properties that are rolls" |
| An item can so have a value outside its range, or miss a statistic that its row now gives. The card already says "out of range" | same place, and `describe/rolls.rs` (`RolledValue.in_range`, `value` absent) |
| `describe/rolls.rs` also lists what an item holds and no roll explains (`UnrolledStat`) | same file |
| The rule of the copies that are not as good never compares a copy whose roll is missing or out of its range: "the item was made with other tables" | `spare_copies.rs`, RG-OBJ-08 |
| The application embeds the present tables only, for each kind of game. No older table is kept | `donnees/excel/` |
| An item holds no date. A complete item has a 32-bit identifier, and the first scan that sees it can date the find | TASK-232 |

**Idea of the detection.** Compare each copy with the present tables.

| Result | Verdict |
|---|---|
| a roll missing, a value out of its range, or a statistic that the tables no longer give | old version, sure |
| everything fits the present tables, and the item changed in a patch | new version, or an old copy whose values also fit the new range: it cannot always be told |
| the item never changed | no version to show |

So the application needs to know which items changed. Two sources are possible: the older tables of the game compared with the present ones, or a list made at each update of the game data.

**Links with other tasks.** TASK-232 (last finds) shows what was just found: the natural place for the mark. TASK-185 has an alert of a new find in the overlay. TASK-259 moves the tables of the game into `d2r-game-data`: this task comes after it.

**Open points, to ask the user when the task is launched** (proposals of the orchestrator).

| # | Question | Proposal |
|---|---|---|
| 1 | Which items: uniques, set items, runewords, or also the magic and rare ones | uniques, set items and runewords: they have a row to compare with |
| 2 | Which patches count as "the last ones" | every change known between two sets of tables, with the version of the patch |
| 3 | Where the older tables come from, and with which licence | study it first: history of d2data, or the tables taken from the game at each patch by `tools/game-data/extract.sh`, kept from now on |
| 4 | A copy that fits both the old and the new tables | say "cannot be told", never a guess |
| 5 | Is every change worth keeping both copies, even a weaker one | yes, both are kept: the player decides. The card shows what changed |
| 6 | "Not as good" and the two versions | one copy of each version is always kept, the best one of each. The comparison only runs between copies of the same version |
| 7 | Where it is shown in the application | a mark on the item everywhere ("new version", "old version"), the detail of what changed on its card, and a filter in the Items tab |
| 8 | Where it is shown at the moment of the find | the list of the last finds (TASK-232), and the alert of the overlay (TASK-185) |
| 9 | The Collection tab: one entry, or one per version | one entry, which says which versions are owned |
| 10 | Release | not set |

**Place in the backend, to confirm by the study.** The list of the changes in the crate of the tables (`d2r-game-data`). The verdict on a copy beside the rolls (`describe` of `d2r-core`). The rule of the copies to keep in `spare_copies`. The API gives the verdict and the changed lines on the item.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The open points of the description are asked to the user through the question dialog before any code
- [ ] #2 A study says which sources give the older tables, with their licences, and how surely a copy can be told old or new. It is shown to the user with a mockup of each place of the interface
- [ ] #3 A copy of an item changed by a patch is marked new version, old version or cannot be told, never by a guess
- [ ] #4 The card of the item shows what the patch changed
- [ ] #5 A copy found since the last scan and of a version not owned yet is announced as such
- [ ] #6 The copies that are not as good never hold the only copy, nor the best one, of a version
- [ ] #7 The procedure of the update of the game data says how the changes of a patch are recorded
- [ ] #8 The rules are in business-rules.md with their sources, the visible behaviour in functional-specification.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
