---
id: TASK-94
title: 'Documentation: errors of substance found by the wording review'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-20T12:08:49Z'
updated_date: '2026-12-20T14:49:41Z'
labels:
  - docs
milestone: m-10
dependencies: []
type: docs
ordinal: 102000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review of the wording by the agent doc-reviewer (2026-12-20) only rewrites sentences. Its reports list errors of substance it noticed and left as they were. Each must be checked in the code, then corrected in its document.

| Document | Point to check |
|---|---|
| ui-design-character-sheet.md | 'Skills tab' says the list of skills from items stays outside the block of the trees, 'Skills from items' says it is inside |
| ui-design-character-sheet.md | 'Skills from items', Rows: 'rows of 10, 6 or 3: the width of one, two or three rows of trees' seems reversed (widths 686 / 452 / 218 px) |
| ui-design-character-sheet.md | 'A skill in a tree': the level is given at 13 px, then the figure in the small square at 11 px |
| new-class-or-skills.md | Pitfalls, 'One order everywhere': 'five front-end arrays', the section names three (CLASS_COLOR, CLASS_FILES, CLASSES of SkillsSummary.vue; CLASS_IMAGE is derived) |
| new-item-type.md | Checklist: 'the hard-coded category="char"' is not found in frontend/src |
| new-item-type.md | Pitfalls: the title 'Two ItemTypes readers' contradicts the sentence that follows ('is the only tree') |
| new-item-type.md | table of d2r-app, Sheet::of: the sentence reads as if charms went to the materials sheet (the code sends them to Sheet::Charms); 'the compiler lists them' is unclear |
| new-item-type.md | 'Found by reading the code (2026-12-17)': a date, excluded by documentation.md |
| game-data-update.md | 'The eight kinds of game change': the table has nine rows, and the sub-sections 1 to 8 do not cover the ninth (new kind of game) |
| game-data-update.md | 'The comparison of 2026-12-12: ...': dated history, excluded by documentation.md |
| windows-installer.md | 'The setups up to 1.2 installed MinGit...': history, kept because it explains the current [InstallDelete]; to reword without history |
| frontend-item-move.md | 'Layout preview' says 'only an arriving item can be dragged', 'Rearrangements' says 'Every item drawn in the preview is draggable' (drop() of ItemMoveDialog.vue agrees with the second) |
| frontend-item-move.md | 'Rearrangements' does not say that a rearrangement is cancelled when the item is dropped back on its original place |
| frontend-item-move.md | the link labelled 'ui-design.md, Carry-limit warnings' points to ui-design-character-sheet.md |
| frontend-item-move.md | unclear sentences: 'The dragged item leaves its own cells', 'the first copy of the last hovered entry of the chosen list that has a copy', 'It keeps nothing.' |
| frontend-character-sheet.md | unclear: '10 px under it' (div.character-xp), '(only inventory charms can be in it)', 'none without damage' |
| new-item-location.md | case D, front-end table: the meaning of 'follow' for hasSwap and the label of CharacterDetail.vue |
| new-item-quality-or-field.md | '(12, 0, Quality::Unknown(12)) stays valid for value 10', 'REMOVED_FLAGS (written with +)', the golden exchange of B3: unclear |
| release.md | 'Rust toolchain of rust-toolchain.toml': the file is backend/rust-toolchain.toml |

The points of the documents reviewed later are added to this table.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each point of the table is checked in the code and its result written in the notes of the task
- [ ] #2 Each document is corrected where the check shows an error, without a date nor history, following documentation.md
- [ ] #3 The points found by the later waves of the wording review are added to the table and handled the same way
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
| Wave | # | Agent | Content | Commit | Check | State |
|---|---|---|---|---|---|---|
| 1 | 1 | general-purpose (Opus) | ui-design-character-sheet.md: three points | 3a85a3a9 | checked in the code | done |
| 1 | 2 | general-purpose (Opus) | new-item-type.md: four points | 54b953de | checked in the code | done |
| 1 | 3 | general-purpose (Opus) | game-data-update.md: two points | 846c73b6 | checked in the code | done |
| 1 | 4 | general-purpose (Opus) | frontend-item-move.md: four points | 630bcdd5 | checked in the code | done |
| 1 | 5 | general-purpose (Opus) | frontend-character-sheet.md: unclear sentences | 0f0a946c | checked in the code | done |
| 1 | 6 | general-purpose (Opus) | new-item-location.md, new-item-quality-or-field.md, new-class-or-skills.md | 1edde792 | checked in the code | done |
| 1 | 7 | general-purpose (Opus) | release.md, windows-installer.md | 51fea8aa | checked in the code | done |
| 2 | 8 | doc-reviewer x10, then orchestrator | wording review of the 13 remaining documents (branch wt/doc-review); their points of substance added to the table and handled | | | in progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Checks:

| Document | Point | Result of the check in the code | Commit |
|---|---|---|---|
| release.md | toolchain file | backend/rust-toolchain.toml, its channel read by ci.yml and release.yml: corrected | 51fea8aa |
| windows-installer.md | MinGit, AppId, environment | [InstallDelete] deletes {app}\git, AppId separate from the Java setup, ChangesEnvironment: reworded without history | 51fea8aa |
| frontend-character-sheet.md | three unclear sentences | values shared with .merc-card, the unusable list in the grids, the damage row not drawn: made explicit | 0f0a946c |
| ui-design-character-sheet.md | skills from items, cells per row, level size, alignment | four errors confirmed in SkillTreesPanel.vue and MercenaryCard.vue, a fifth found (level of the skills from items in the dashed square): corrected | 3a85a3a9 |
| new-item-type.md | category char, ItemTypes readers, Sheet::of, compiler | corrected; UniqueFamily::of added to the matches with a wildcard | 54b953de |
| new-item-type.md | date 'Found by reading the code (2026-12-17)' | kept: documentation.md keeps the date of a check on purpose | - |
| frontend-item-move.md | drag in the preview, cancelled rearrangement, link label, unclear sentences | two errors confirmed in ItemMoveDialog.vue and its tests, the rest made explicit | 630bcdd5 |
| game-data-update.md | eight kinds | nine: count corrected, sub-section 9 added | 846c73b6 |
| game-data-update.md | comparison of 2026-12-12 | kept (date of a check), laid out as a table | 846c73b6 |
| new-class-or-skills.md | five front-end arrays | three (CLASS_COLOR, CLASS_FILES, CLASSES): corrected | see log |
| new-item-location.md | 'follow' | hasSwap tests slots 11 and 12 by hand, the label comes from the backend: made explicit | see log |
| new-item-quality-or-field.md | Unknown example, REMOVED_FLAGS, golden exchange | corrected and detailed in steps | see log |

Open points:

| Point | Detail | For |
|---|---|---|
| Comparison with d2data | A new comparison at d2data commit 85b25c06 (2026-12-20) contradicts 'none touching strength or dexterity': Dimoak's Hew (*ID 48) has dex 15 embedded and str 20 in d2data; lvl req of The Battlebranch and The Atlantian differ; 13 unmarked rows (*ID 359, 426 to 437) differ on columns the application does not read; sets has no season mark in d2data. The same claim is in business-rules.md, 'Source of gems.txt and properties.txt' | user decision |
| Points of the later waves of the wording review | new-game-mode.md: the pitfall on the renamed key tells that the key went from warlock to rotw (history kept as a fact) | to check |
<!-- SECTION:NOTES:END -->
