---
id: TASK-94
title: 'Documentation: errors of substance found by the wording review'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-20T12:08:49Z'
updated_date: '2026-12-20T17:18:46Z'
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
- [x] #2 Each document is corrected where the check shows an error, without a date nor history, following documentation.md
- [x] #3 The points found by the later waves of the wording review are added to the table and handled the same way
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

Wave 2 of the wording review (13 documents, merged into main by 3533faf5). Points of substance reported by the reviewers, to check in the code then correct:

| # | Document | Point to check |
|---|---|---|
| 1 | api.md 'Game modes', rules-implementation.md 'Game modes' (API codes of the refusals) | CHARACTER_NOT_FOUND does not exist in the backend: ItemMoveError::CharacterNotFound and BufferError::CharacterNotFound answer NOT_FOUND (404) |
| 2 | api.md | 'copies folder' and 'backup folder' name the same folder: one word to choose (openapi.yaml and storage.md too) |
| 3 | api.md | preview-series, errors: unclear whether 'destination.cell' is about the single preview or the series; Collection 'Start': 'then every entry the items of the last scan hold' only for takeOver? |
| 4 | data-model.md 'Where they live in the Rust code' | views.rs declares 5 modules (archive, history, of_snapshot, saves, state), the text names 2; 17 DTOs have no file in the table |
| 5 | data-model.md Status.version | the example '1.2.0' is outdated |
| 6 | data-model.md | unclear: mercenaryStats 'Null without a mercenary of known type and experience'; ScanRun.details 'truncated to ~3,900 characters'; RestoreRequest.folder 'its top' |
| 7 | functional-specification.md EF-REG-01 | 'The window has two tabs': three (Data); the Settings tab list omits 'Lock the game mode'; the row of section 5 does not name the Data tab |
| 8 | functional-specification.md RG-OBJ-03 / RG-OBJ-04 | the same rule written twice, with different labels ('Requirements ±x%' / 'requirements −x %') |
| 9 | functional-specification.md header | 'established from the code and the documentation of version 0.17 and updated for the Rust backend': history |
| 10 | functional-specification.md | 'copy', 'backup', 'dated copy', 'dated backup' name one thing: a term to choose, the user's decision; RG-MOD-05 'as before' |
| 11 | functional-specification.md EF-JRN-01 | row without a verb: 'a collection that cannot be written; after a scan, only the first failure...' |
| 12 | ui-design.md 7.7 'Restore sub-tab', Header | 'the Logs tab': the tab is 'Log', a tab of the Settings window |
| 13 | ui-design.md 7.8, 7.9 | inner gap of a list line (8 px) not documented; FavouriteListMenu said to look like ExportMenu, whose description has no border |
| 14 | frontend.md 'Content of the cards' | 'the HC, Ladder, RotW and Mule badges': the HC pill was replaced by HardcoreBanner; Dead, partial and homonym badges missing |
| 15 | frontend.md 'Content of the cards' (Shared stash) | the width of the column with a sheet open contradicts the bullet above and the CSS of CharactersView.vue |
| 16 | frontend.md 'Git block' | the 'Known limit' quotes a text of backup.gitSshKeyHint about a Windows service that en.ts no longer has |
| 17 | frontend.md 'Game mode', GameModePicker | 'with api.saveSettings': the component calls saveSettings of config.ts |
| 18 | development.md 'Commands' and 'With --writes' | 'the 91 GET' and 'The 94 GET again': the code compares 113 GET |
| 19 | testing.md 'Hand-written fakes' | 9 fakes listed, 7 more exist in d2r-app/src/testing (backup_target, collection_store, data_folder, folder_opener, log_files, log_levels, trash) |
| 20 | testing.md 'Decisions' | 'The full mutation run in four CI shards, for a release only' contradicts the next bullet and the table |
| 21 | testing.md / development.md | '91 real saves', '89 real characters', '99 saves': to reconcile |
| 22 | new-language.md B1 | the test named no longer exists: it is the_fingerprint_of_an_empty_folder_comes_from_its_path_languages_misc_items_and_mode |
| 23 | business-rules.md 'Favourite lists', List names | 'Unlike an archive folder, backup is accepted': an archive folder named backup is accepted too |
| 24 | business-rules.md 'Restore from a backup' | the dated folder is written YYYYMMDD, the code restores from YYYYMMDD-<suffix of the mode>; the comment of restore_error.rs too |
| 25 | business-rules.md | unclear: 'While it is locked', 'its own included', 'category facet' |
| 26 | architecture.md 'Hexagonal architecture' | 'three zones', the table has four |
| 27 | architecture.md | unclear: 'as for the copies' (AppFacade), 'the 404 of the API' (Cache-Control), 'charstats.txt rates in quarters' (StatValues) |
| 28 | rules-implementation.md 'Active items' | the heading 'Which items are active' is empty |
| 29 | configuration.md | the detail of gameKind does not say that a change of hardcore alone scans again |

Moves made by the reviewers, checked by the orchestrator: architecture.md, the paragraph on where quests, Anya's scroll, waypoints and skills lie moved under 'What d2r-save reads'; ui-design.md, the filter by level moved under the Log tab; rules-implementation.md, a stray table row put back in its table.

Also proposed, not decided: a test that keeps ApiErrorCode of the front end in step with the backend.

Wave 2 handled on 2026-12-20: the 29 points checked in the code and corrected (merges 95ea7df7 and d7039d72). User decision: one word, 'backup', for a save backup of the application, in the documentation only (the interface keeps its texts).

Left open, each needing a decision or a change outside the documents:

| Point | Why it is open |
|---|---|
| Headings that still say 'copy' for a backup: functional-specification.md '4.9 Copying the saves (Backups tab)', frontend.md 'Dated copies', 'Delete a copy', 'Characters of a copy', 'Copies kept' | a heading is an anchor: links to update with it |
| The placeholder <copies folder> in functional-specification.md, api.md and openapi.yaml (13 times) | openapi.yaml is the contract, with its copy in backend/testdata |
| Comment of backend/crates/d2r-app/src/backup/restore_error.rs (BackupNotFound): says YYYYMMDD, the code needs YYYYMMDD-<suffix of the mode> | code |
| Backend key gameMode.kind.warlock against front-end key gameMode.kind.rotw | code, a naming choice |
| A test that keeps ApiErrorCode of the front end in step with the backend | proposed, not decided |
| The claims on the comparison with d2data | TASK-95 |

User decisions of 2026-12-20 on the open points:

| Point | Decision |
|---|---|
| Five headings that say copy for a backup | renamed, with their links |
| Placeholder <copies folder> | renamed <backup folder> everywhere, openapi.yaml and its copy included |
| Comment of restore_error.rs | corrected |
| Key gameMode.kind.warlock of the backend | renamed gameMode.kind.rotw, as in the front end |
| Test on ApiErrorCode | a task of its own |
| Message of a deletion refused during another deletion | a task of its own |

Open points handled on 2026-12-20 (branch wt/task-94-open-points, merge 57fb4253): headings and links (8be87040), placeholder <backup folder> in openapi.yaml and its copy, key gameMode.kind.rotw and comment of BackupNotFound (0b7a2c9e), two stale lines of tools/groma-accepted.txt removed (57ccba65). Rust runner on 57ccba65: GATES OK, 3008 passed, 2 ignored, openapi copies identical, golden unchanged. The front end is unchanged since its last runner (0efa0c0c: 1788 tests, 100 % lines and branches, build OK). groma scan and lint after the merge: nothing created, 34 findings, 28 accepted, 6 new (TASK-99), 0 stale line. The user guide needed no change, so its PDF is unchanged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The 15 documents reviewed by doc-reviewer had their points of substance checked in the code and corrected (merges 95ea7df7, d7039d72, 57fb4253 into main). One word, backup, now names a save backup of the application in the whole documentation, headings and the contract openapi.yaml included. Two small code changes came with it: the translation key gameMode.kind.rotw of the backend and the comment of BackupNotFound. Checks: Rust runner GATES OK on the merged code, front end unchanged. Follow-ups: TASK-97 (test on ApiErrorCode), TASK-98 (message of a deletion refused during another deletion), TASK-99 (six groma findings). Ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
