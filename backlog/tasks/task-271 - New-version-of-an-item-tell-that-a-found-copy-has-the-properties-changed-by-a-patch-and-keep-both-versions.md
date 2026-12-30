---
id: TASK-271
title: >-
  New version of an item: tell that a found copy has the properties changed by a
  patch, and keep both versions
status: To Do
assignee: []
created_date: '2026-12-30T19:56:55Z'
updated_date: '2026-12-30T20:04:00Z'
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

**Examples given by the user** (values read in the two sets of tables of the application).

| Item | Properties of both versions | Added in Reign of the Warlock |
|---|---|---|
| Veil of Steel | +50 all resistances, +60% defense, +15 strength, +15 vitality, -4 light, +140 defense, +20 durability | +2 to all skills, physical damage reduced by 15 to 25%, magic resist +20 to 40% |
| Silks of the Victor | 5% mana stolen, +1 to all skills, +2 light, +100 to 120% defense | +20% faster run/walk, +30% attack speed, +50 to 100% damage, +15% magic find |

A copy found before the patch keeps its old properties. A copy found after it has the new ones. The player wants both, and wants to know it at the moment of the find.

**What exists already** (read in the code and in the documents on 2026-12-30).

| Fact | Where |
|---|---|
| A patch does not change the items already made. This is deduced from the game, to check | `business-rules.md`, "Properties that are rolls" |
| An item can so have a value outside its range, or miss a statistic that its row now gives. The card already says "out of range" | same place, and `describe/rolls.rs` (`RolledValue.in_range`, `value` absent) |
| `describe/rolls.rs` also lists what an item holds and no roll explains (`UnrolledStat`) | same file |
| The rule of the copies that are not as good never compares a copy whose roll is missing or out of its range: "the item was made with other tables" | `spare_copies.rs`, RG-OBJ-08 |
| The application embeds two sets of tables: the Expansion, and Reign of the Warlock at the patch 3.4. The patches 3.3 and 3.4 never changed the Expansion: its tables hold the version of an item before the changes. The states between the two are not kept | `donnees/excel/expansion/`, `donnees/excel/reign-of-the-warlock/` |
| The rows whose properties differ between the two sets: 45 uniques (3 of them by a range only), 14 set items, 6 runewords. A few may be rows reused for another item: to check one by one | comparison of `uniqueitems.txt`, `setitems.txt`, `runes.txt` |
| An item holds no date. A complete item has a 32-bit identifier, and the first scan that sees it can date the find | TASK-232 |

**Idea of the detection.** Compare each copy with the present tables.

| Result | Verdict |
|---|---|
| a roll missing, a value out of its range, or a statistic that the tables no longer give | old version, sure |
| a property that only the present tables give | new version, sure: this is the case of the two examples |
| only a range changed, and the value fits both ranges | cannot be told |
| the item never changed | no version to show |

The comparison of the two sets of tables already gives the list of the items that changed. For the next patches, the tables replaced at each update must be kept, or the list of the changes recorded.

**Requirement of the user (2026-12-30): generic.** A patch of the game must not oblige the user to update the application by hand for the detection to work. The comparison with the embedded tables alone does not meet it: the tables are as old as the application.

| Way | How | Limits |
|---|---|---|
| A. The copies compared with each other (advice) | Each copy of a unique, set item or runeword has a signature: the list of its properties, and the values that are fixed. Two copies with different signatures are of two versions. The application remembers the signatures already seen, starting with those of the embedded tables. A find with a signature never seen is a new version | which one is the newer comes from the date of the first scan. A change of a range only is seen when a value leaves the range known so far. What a socket, a runeword or a personal choice adds must stay out of the signature |
| B. The tables read from the installed game | The application reads the tables of the game on the machine, when the version of the game changes | the archives of the game must be read by the application: a library to find, its licence, the time, a format that can change. The game folder is only read |
| C. The tables downloaded | A file of tables published for each patch | someone must publish it, and the application must go on the network |

A property that did not exist in the game before the patch (a new row of `itemstatcost.txt`) still needs an update: without the width of the property, the save itself cannot be read. The way B is the only one that could avoid it.

**Links with other tasks.** TASK-232 (last finds) shows what was just found: the natural place for the mark. TASK-185 has an alert of a new find in the overlay. TASK-259 moves the tables of the game into `d2r-game-data`: this task comes after it.

**Open points, to ask the user when the task is launched** (proposals of the orchestrator).

| # | Question | Proposal |
|---|---|---|
| 1 | Which items: uniques, set items, runewords, or also the magic and rare ones | uniques, set items and runewords: they have a row to compare with |
| 2 | Which patches count as "the last ones" | every change known between two sets of tables, with the version of the patch |
| 3 | The way to detect without an update of the application (table above) | A, with the embedded tables as the starting point. The study says if B is possible at a reasonable cost |
| 3 bis | Where the older tables come from, and with which licence | for the changes already made: the tables of the Expansion, already embedded. For the next patches: keep the tables taken from the game by `tools/game-data/extract.sh` |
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
- [ ] #9 A new version made by a patch later than the application is detected without an update of the application, as long as the save can be read: checked with a copy whose properties are not in the embedded tables
- [ ] #10 An item that cannot be read because the game is newer than the application is not ignored: a message says so and tells the user what to update
- [ ] #11 The reflection and the choices of this task are carried over to the documentation, each in the document of its level, and nothing of them stays only in the task (table below)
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
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The detection must work with an application that was not updated: an old version of the application, with old tables, still tells a new version of an item. The way A (the copies compared with each other, and with the signatures already seen) is therefore required. New tables only make the answer more precise | user |

Cases to test with tables older than the item:

| Copies owned | Expected |
|---|---|
| an old copy, then a find with properties that the tables do not give | new version |
| no copy, a find with properties that the tables do not give | new version: it differs from the embedded tables |
| an old copy, then a find with the same properties | no announcement |
| a copy with a socketed rune, a personalised or an ethereal copy | no announcement: these differences do not come from a patch |
| a value out of the range of the tables, same properties | new version, said as less sure: only the range changed |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | An unreadable item is announced, with a message that tells the user to update | user |

Wording to confirm at the start of the task. The user wrote "mettez votre jeu à jour". The orchestrator understands the application: the game is then newer than the application, and updating the game would not help. Proposal: "Objet illisible : le jeu est plus récent que l'application. Mettez D2R Save Manager à jour." / "Unreadable item: the game is newer than the application. Update D2R Save Manager."

**What goes to the documentation (request of the user, 2026-12-30).** Everything thought out and chosen here is written in `doc/` in the same task.

| Content | Document |
|---|---|
| Study: the three ways to detect (copies compared, installed game read, tables downloaded), what each can and cannot see, the way chosen and why | a study in `doc/design/`, indexed in `llm.md` and `doc/index.md` |
| Rules: what makes a version of an item, what stays out of the comparison (sockets, personalisation, ethereal), the sure and less sure cases, both versions kept | `business-rules.md`, with the sources and the two examples |
| What the user sees: marks, card, announcement of a find, message of an unreadable item | `functional-specification.md`, then `user-guide.md` |
| Look and place of the marks | `ui-design.md`, `frontend.md` |
| Code, fields and routes that realise the rules | `rules-implementation.md`, `api.md`, `data-model.md`, `openapi.yaml` |
| Signatures already seen, if they are written on the disk | `storage.md` |
| What still needs new tables after a patch, and what does not | `doc/procedures/game-data-update.md` |

The date and the author of each decision stay in this task, as `documentation.md` asks.
<!-- SECTION:NOTES:END -->
