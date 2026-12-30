---
id: TASK-181
title: 'Overlay wave 3: judge a find (already owned, reference card, rolls, try-on)'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:41Z'
updated_date: '2026-12-30T19:16:01Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-13
dependencies:
  - TASK-180
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 189000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Third wave: the rules that tell whether a found item is worth keeping. They are shown in the overlay and in the ordinary application. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Searching a unique or set item answers in one line: how many copies are owned, or never found
- [ ] #2 The ranges of the variable values of a unique or set item are served from the game tables, with their source in business-rules.md
- [ ] #3 An item never found has a reference card built from the game tables alone, with its ranges
- [ ] #4 The score of the rolls of an item is defined with the user, documented and shown in the Rolls tab of the card
- [ ] #5 The try-on compares the statistics of a character with the item in place of the worn one, and says whether the character can wear it
- [ ] #6 The pieces of a set and their owners are shown in the card
- [ ] #7 Each rule is also shown in the matching screen of the ordinary application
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
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 1 | R1 | rust-developer | properties of the unique and set items read from the tables, with their ranges | 807d8819, 7eadb19f / 5f625c87 | Rust GATES OK at 36c01c32 (3787 counted, 3 ignored) | merged |
| 1 | R2 | rust-developer | which property is a roll, and where the item saves it (properties/ranges.rs) | d48d0289, 9e49a35c / 36c01c32 | same run | merged |
| 1 | R3 | rust-developer | search of the collection catalogue by name | 8ee0432c, 276c2847 / b6a36d0e | same run | merged |
| 1 | F1, F2 | frontend-developer | tab bar of the overlay card, tab Set, setInfo.ts shared with SetPanel | 6436e757 … 122f4467 / 277bb625 | front green at 73bb45dd: 4642 tests, 179 files, 100 %, build ok | merged |
| 2 | R4 | rust-developer | rolls of a described item (describe/rolls.rs, DescribedItem.rolls), contract, 107 golden files; skill name found whatever its case; 20 document facts | e0f77465, 7774ef8e, 28d145eb / 24aecce3; e0042d73, 8b3b6dae / ed6cdb04 | Rust GATES OK at 28d145eb (3803 counted, 3 ignored) | merged |
| 3 | R6 | rust-developer | GET /api/catalogue: entries by name with the copies owned and the Collection state | c020044a, aa7d68b4 / 0acc5b38 | Rust GATES OK at aa7d68b4 (3818 counted, 3 ignored) | merged |
| 3 | F3 | frontend-developer | rolls on the cards (tab Rolls of the overlay card, panel of the application, EF-OBJ-07); 16 document facts | 80c01c2f, b97dc341, 5d9e8e8d / ef5c8ce4 | front green at 5d9e8e8d: 4672 tests, 181 files, 100 %, build ok | merged |
| 4 | R8 | rust-developer | socketed copies counted and served apart; range of the sockets limited to the base; rolls of an unidentified item; rolls of the runewords; 22 document facts | 5c009c3c … 063a3dcd / 55f1e22e | Rust GATES OK at 063a3dcd (3828 real, 3 ignored) | merged |
| 4 | F4 | frontend-developer | answers "Do I own it?" of the overlay search (EF-OVL-08); Mule badge in the tab Set and in SetPanel; tooltip of a value out of range; tabs Copies / Rolls / Set of the application card; chosen tab kept; document facts of five reviews | 42370b43 … 766c6487 / e72049d2 | front green: 4719 tests, 181 files, 100 %, build ok; Rust GATES OK at 766c6487 | merged |
| 5 | R9 | rust-developer | a value per level is not a roll (Fortitude); layer of a skill tab in Properties::stats | 15eb2af4, 5d83b4d3, cd4abb0d / afe0b38f | Rust GATES OK at cd4abb0d (3828 real, 3 ignored) | merged |
| 5 | F5 | frontend-developer | rows "Not owned" removed from the overlay search; a tall card of the Transfer tab stays inside the window and scrolls | 765df7f7 … 4ae4b292 / bb6e09ea, 3bd03fc8 | front green: 4725 tests, 181 files, 100 %, build ok | merged |
| 6 | F6 | frontend-developer | one merged row for an item owned once in the results (name, owners, copies, Collection state) | 2fdf04cc, ce01a4ce / 6218e780 | front green: 4734 tests, 181 files, 100 %, build ok | merged |
| 6 | B1 | rust-developer | key of the catalogue entry on each group of the item search (ItemGroup.catalogueKey) | ec38319f, 5bd6536b, f697022b / 6c3cf081 | Rust GATES OK at f697022b (3834, 3 ignored) | merged |
| 6 | F7 | frontend-developer | owned rows first in the overlay search; rows linked to the catalogue by catalogueKey (runewords in every item language) | 6ff832c7, 8617d80e, f6edd5f5, 140ff8f1 / 96c6fad7 | front green: 4743 tests, 181 files, 100 %, build ok | merged |
| 7 | M | rust-developer, frontend-developer | main (release 1.9 work: TASK-193 to 195, 202 to 204, 207, 208) merged into feature/overlay | ed77746e, 30ba5076, 13babab2 | Rust GATES OK (3940, 3 ignored); front green: 4843 tests, 183 files, 100 %, build ok, no chunk warning | merged |
| 8 | D | developers | minor document facts left by the reviewers; user guide, its screenshots and its PDF at the end of the feature | | | to do |
| out | R5, R7, R10 to R14 | | try-on (TASK-199), reference card (TASK-198), score of the rolls (TASK-200), side window of a copy (TASK-201): out of this task by the user's decisions | | | moved |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Wave 3 is launched; the questions are asked later. The increments that need no decision are built first. | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | A skill name of a table is found whatever its case (Cerebus writes feral rage) | orchestrator, to show the user |
| 2026-12-26 | A roll is paired with its line of the card by the index of the line, like a badge | developer, accepted by the orchestrator |
| 2026-12-26 | A value out of its range is served and flagged, a value the item does not hold is served as missing | orchestrator (plan), developer |
| 2026-12-26 | Tab labels in the interface language; the tabs are hidden while the panel is folded; a click on a piece or an owner does nothing | developer, to show the user |
| 2026-12-26 | After a failed read of a set, the card keeps the pieces already read, like the panel of the application | orchestrator, to show the user |

Questions kept for the user: D1 to D8 of the plan; runes in the catalogue search; oe / œ; tall item in the tab Set; colour of a missing piece; gold strip while folded; Mule badge in the tab Set; rolls without a game text left out; sockets above the base; a jewel that splits All Resistances; rolls of an unidentified item; latent defect of the skill tab layer in Properties::stats.

Decisions of the user (dialogs of 2026-12-26):

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Answer of the search: a line above the results, with the copies and the state in the Collection, which is named | user |
| 2026-12-26 | The score of the rolls leaves this task (TASK-200); the try-on leaves it (TASK-199); the reference card leaves it (TASK-198); the choice of a copy opens a side window (TASK-201) | user |
| 2026-12-26 | Runewords: their rolls and ranges are shown; no reference card for a runeword | user |
| 2026-12-26 | Tab Set on a tall item left as is; a missing piece stays muted "Not owned"; the gold strip stays while folded; the height of the tabs on a tall item is accepted | user |
| 2026-12-26 | The Mule badge is shown everywhere (tab Set of the card and SetPanel of the application) | user |
| 2026-12-26 | Runes are found by the catalogue search; their count is the stacks, without the socketed runes | user |
| 2026-12-26 | A copy held in a socket counts, and the answer says it ("2 exemplaires, dont 1 serti") | user |
| 2026-12-26 | A roll the game does not write (durability) is left out; an unidentified item shows its rolls | user |
| 2026-12-26 | Range of the sockets limited to the base, rule marked to check | user |
| 2026-12-26 | A tall floating card with many rolls is accepted; the tooltip of a value out of range gives the fact alone | user |
| 2026-12-26 | The value per level of Fortitude is hidden, its other rolls stay | user |
| 2026-12-26 | The dimmed rows "Not owned" of the overlay search are removed: only the answer lines stay | user |
| 2026-12-26 | In the Transfer tab, a tall item card scrolls inside the window | user |
| 2026-12-26 | A single copy of a unique keeps the tab Copies in the application | user |
| 2026-12-26 | The layer of a skill tab is fixed now | user |
| 2026-12-26 | In the application, the item card gets tabs (Copies, Rolls, Set) like the overlay | user |
| 2026-12-26 | Overlay search "harle": one merged row instead of a catalogue row and a copies row; owned rows first; the total line stays when an entry has several rows; the runeword link is fixed by a key served by the backend | user |
| 2026-12-26 | main is merged into feature/overlay as soon as a task of 1.9 lands in main | user |

Kept for the user: two separate Vite builds kept after the merge of main; "×3 exemplaires" wraps on a plain row; dead-code candidate: the parameter character_level of rolls / rolled_value / roll_text.

| 2026-12-27 | The parameter character_level of rolls / rolled_value / roll_text is removed (dead code approved); "×3 exemplaires" is kept on one line in the overlay search | user |

**Merge into `main` (2026-12-30).** The user asked for it before the waves 5 to 8. `feature/overlay` is merged into `main` by `7db080dce`, version 2.0.0-beta.

| Check | Result |
|---|---|
| Rust, at `4b9e57358` (the backend did not change after it), without mutations | GATES OK, 4856 passed, 3 ignored |
| Front end, at `7d165359a` (the code did not change after it) | green, 6298 tests, 223 files |
| groma scan and lint, at `7db080dce` | map unchanged, 35 findings, 35 accepted, 0 new |

The task stays open until the second trial in the game.
<!-- SECTION:NOTES:END -->
