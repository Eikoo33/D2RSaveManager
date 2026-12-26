---
id: TASK-181
title: 'Overlay wave 3: judge a find (already owned, reference card, rolls, try-on)'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:41Z'
updated_date: '2026-12-26T16:35:40Z'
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
| 1 | F1, F2 | frontend-developer | tab bar of the overlay card, tab Set, setInfo.ts shared with SetPanel | 6436e757, 9c5a919c, f3eac519, 228fba26, 73bb45dd, 122f4467 / 277bb625 | front green at 73bb45dd: 4642 tests, 179 files, 100 %, gate no gap, build ok | merged |
| 2 | R4 | rust-developer | rolls of a described item (describe/rolls.rs, DescribedItem.rolls), contract, 107 golden files; skill name found whatever its case | e0f77465, 7774ef8e, 28d145eb / 24aecce3; facts e0042d73, 8b3b6dae / ed6cdb04 | Rust GATES OK at 28d145eb (3803 counted, 3 ignored); facts not yet run | merged |
| 3 | R6 | rust-developer | GET /api/catalogue: entries by name with copies owned and Collection state | | | in progress |
| 3 | F3 | frontend-developer | rolls on the cards (tab Rolls of the overlay card, panel of the application); 16 document facts | | | in progress |
| 2 | R5 | rust-developer | try-on (placement/try_on.rs) | | | waits for the user's answers |
| 3 | R7 | rust-developer | table to statistics for the other property functions | | | to do |
| 4-5 | R8-R12, F4-F6 | | one-line answer, reference card, global score, try-on route and front, runewords | | | wait for the user's answers |
| later | R13, R14 | | range of the base defense, try-on with the advanced lines | | | after TASK-194 is merged |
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
<!-- SECTION:NOTES:END -->
