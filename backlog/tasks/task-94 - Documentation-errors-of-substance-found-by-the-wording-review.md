---
id: TASK-94
title: 'Documentation: errors of substance found by the wording review'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-20T12:08:49Z'
updated_date: '2026-12-20T12:09:14Z'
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
- [ ] #1 Each point of the table is checked in the code and its result written in the notes of the task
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
| 1 | 1 | general-purpose (Opus) | ui-design-character-sheet.md: three points | | | in progress |
| 1 | 2 | general-purpose (Opus) | new-item-type.md: four points | | | in progress |
| 1 | 3 | general-purpose (Opus) | game-data-update.md: two points | | | in progress |
| 1 | 4 | general-purpose (Opus) | frontend-item-move.md: four points | | | in progress |
| 1 | 5 | general-purpose (Opus) | frontend-character-sheet.md: unclear sentences | | | in progress |
| 1 | 6 | general-purpose (Opus) | new-item-location.md, new-item-quality-or-field.md, new-class-or-skills.md | | | in progress |
| 1 | 7 | general-purpose (Opus) | release.md, windows-installer.md | | | in progress |
| 2 | 8 | orchestrator | points of the later waves of the wording review | | | to do |
<!-- SECTION:PLAN:END -->
