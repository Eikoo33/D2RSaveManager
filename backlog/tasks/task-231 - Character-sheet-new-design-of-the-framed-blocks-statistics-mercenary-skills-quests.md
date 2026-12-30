---
id: TASK-231
title: >-
  Character sheet: new design of the framed blocks (statistics, mercenary,
  skills, quests)
status: Done
assignee: []
created_date: '2026-12-28T16:35:36Z'
updated_date: '2026-12-28T22:03:33Z'
labels:
  - frontend
  - docs
milestone: m-15
dependencies:
  - TASK-220
  - TASK-219
references:
  - frontend/src/style.css
  - frontend/src/textures.css
documentation:
  - doc/technical/ui-design.md
  - doc/technical/ui-design-character-sheet.md
type: enhancement
ordinal: 239000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-28), with a capture of the Statistics block of a mercenary: rework the design of this type of framed block. It holds for the statistics of the character, the mercenary, the skills, the quests, and so on.

Today the block is the class `panel`: a flat dark background, a thin border, a title `panel-title` in gold capitals, then the content. The capture shows a table of values (Base, With items, With skills) and a list of boxes (Other auras).

Blocks concerned, found on 2026-12-28:

| Tab of the sheet | Blocks |
| --- | --- |
| Character | Statistics, Resistances, Advanced statistics, and the Skills block that TASK-220 adds |
| Mercenary | Statistics, Resistances, Advanced statistics, Auras, and the Skills block of TASK-220 |
| Skills | Points, Bonuses, detail of the chosen skill |
| Quests | acts, chosen quest, rewards, unfinished quests, legend |

TASK-220 is done first: it adds a block of this type.

Open points, to ask the user through the question dialog when the task starts:

| Point | Proposal |
| --- | --- |
| What bothers the user today: the frame, the title, the background, the density of the table, or the whole | ask first, before any mockup |
| Way to choose the design | three mockups on the real sheet, for one block of values and one block of quests, as for TASK-220 |
| Scope | every block of the character sheet; ask whether the blocks of the other screens (backup settings, collection, transfer) follow |
| Inside of the blocks | ask whether the tables (rows, column headings, colours of the values) change too, or the frame and the title only |
| Textures | stay within the textures already in the application (CC0), no file of the game |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open points of the description are asked to the user through the question dialog before any mockup
- [x] #2 The user chose the design among mockups, kept in doc/design/
- [x] #3 Every framed block of the Character, Mercenary, Skills and Quests tabs follows the chosen design, through shared styles and without a copy per tab
- [x] #4 The blocks stay readable: the contrasts of the texts respect the table of ui-design.md, and no value is cut at the widths the sheet supports
- [x] #5 ui-design.md and ui-design-character-sheet.md describe the new block, and the screenshots of the user guide that show it are taken again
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | orchestrator | Three mockups, variant C chosen | `85a54fcd` | | done |
| 1 | 1 | frontend-developer | Shared style of the blocks of the four tabs, documents, headless screenshots | `e08ce283`, `c89da324` | 4434 tests (unit 644, component 2769, integration 1021), coverage 100 %, build green | done |
| 2 | 2 | frontend-developer | Nine pictures and PDF of the guide | `95f91ec4` | no code changed | done |
| 2 | 3 | orchestrator | Groma, merge | `3aafaeaf` | Groma 31 findings, 31 accepted | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | What bothers the user: the frame and the background. The titles, the tables and the layout of the page were not chosen | user |
| 2026-12-28 | Scope: the character sheet only for now. The other screens are discussed again after it | user |
| 2026-12-28 | Three mockups, the user chooses before any code | user |
| 2026-12-28 | The task starts once TASK-219 is done | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The mockups are made before TASK-219 ends, the code waits for it | user |
| 2026-12-28 | Variant C: a gold strip on the top edge, no border, a background that fades into the window. Variants A (stone plate) and B (metal frame) are refused | user |
| 2026-12-28 | A block inside a block keeps a thin border, without a strip | orchestrator, shown on the mockup |

The mockup is committed on the local branch `feature/sheet-blocks` (`doc/design/sheet-blocks-mockup/`). To correct in the code: the flat background of the skill names on two lines, in the Skills tab.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The code starts with TASK-235 as soon as TASK-219 is merged | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The result is accepted on the screenshots of the four tabs | user |
| 2026-12-28 | The veil of the mockup stays. The red of a lowered value has a contrast of 4.14 at the lightest point, at the very bottom of a block (4.70 before). It is accepted | user |
| 2026-12-28 | The three skill trees and the block Skills from items follow the design too, as on the mockup | frontend-developer, accepted by the orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The framed blocks of the Character, Mercenary, Skills and Quests tabs have a gold strip on their top edge, no visible border and a veil that fades towards the bottom. A block inside a block keeps a thin border. One shared rule draws them (.panel); a test refuses a copy or a use on another screen.

Merge commit 3aafaeaf, ships in 1.10. Checks: 4434 front-end tests, coverage 100 %, build green; the merge adds no Rust change, so the Rust check of TASK-219 holds. No block changed width between 900 and 1920 px. The contrast of the red at the lightest point (4.14) is accepted by the user.
<!-- SECTION:FINAL_SUMMARY:END -->
