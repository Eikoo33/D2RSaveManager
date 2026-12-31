---
id: TASK-211
title: 'Rare items: a name part shown by its raw key (GhoulRI, Wraithra, Fiendra)'
status: Done
assignee: []
created_date: '2026-12-27T08:34:15Z'
updated_date: '2026-12-27T17:34:56Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 219000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen on 2026-12-27 while merging main into the branch of TASK-27: the rare amulet of the reference save Clood is named « Œil GhoulRI » in French and « GhoulRI Eye » in English. GhoulRI is a raw key of rareprefix.txt, shown instead of its text (« Ghoul » / « Goule »). The developer of the reference saves of TASK-27 saw the same for the keys Wraithra, Fiendra, crusher and scarab. Their texts exist in the game strings, but only in monsters.json, which the application does not load for the names of rare items. The golden files of the branch feature/skills-in-statistics hold the wrong name, and a test of the ligatures (the_french_names_with_a_ligature_are_found_by_its_two_letters_or_by_itself) pins « Œil GhoulRI ». Open points, to ask when the task is launched: on which branch it is fixed (main, or the branch of TASK-27 that holds the save of Clood), and whether monsters.json is embedded whole or only the keys the rare names use.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The rare amulet of the reference save Clood is named with the text of its prefix in English and in French, never with the key GhoulRI
- [x] #2 No name part of rareprefix.txt nor raresuffix.txt of the game is left without a text in English and in French (checked by a test over the tables)
- [x] #3 business-rules.md gives where the text of a rare name part comes from, with its source, and game-data-update.md the file to refresh
- [x] #4 The golden files and the test of the ligatures show the corrected names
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
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | a word of a rare name without a text in the item files is read in the string table of chronicle_sources.rs (monsters.json, npcs.json, objects.json); test over rareprefix.txt and raresuffix.txt; 25 golden files | 1c7e224e, b3e2af55 / 81e55b98 | GATES OK, 3672 passed, 2 ignored on b3e2af55 | merged |
| 1 | 2 | doc-reviewer, rust-developer | wording of four documents; three facts made exact (order of the files, list of the files to refresh, monsters.json embedded) | fc8a685f, f66b59e3, 89ab2ed7 / 81e55b98 | GATES OK, 3674 passed, 2 ignored on 9ec0f5c1 (with TASK-216) | merged |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | Fixed on main, in a worktree branch, after the merge of TASK-27 (the save of Clood is on main) | orchestrator |
| 2026-12-27 | monsters.json, npcs.json and objects.json were already embedded for the chronicle: the name reads the same table, nothing more is embedded | developer |
| 2026-12-27 | The text is searched in the item files first, then in these three files; in each group the exact key wins over the key without its case | developer |

| Changed behaviour | Before | After |
|---|---|---|
| Rare names of 25 golden files (name lines only) | GhoulRI, Wraithra, scarab | Ghoul / Goule, Wraith / Spectre, Scarab / Scarabée |

| Check | Result |
|---|---|
| cargo xtask verify --without-mutants on 9ec0f5c1 | GATES OK, 3674 passed, 2 ignored |
| Front end | not touched by the branch |
| openapi.yaml (cmp), doc_links.py | identical, 0 problems |
| groma scan / lint after the merge | created 0, refreshed 135; 30 findings, 30 accepted, 0 new, 0 stale |
| User guide | not concerned: no screen changes, only names |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A word of a rare name that has no text in the item files is now read in monsters.json, npcs.json and objects.json: Ghoul, Wraith, Scarab instead of the raw keys. A test over rareprefix.txt and raresuffix.txt keeps every word with a text in English and in French. Documents: business-rules.md, rules-implementation.md, architecture.md, game-data-update.md, testing.md. Merge commit 81e55b98 on main, ships in 1.9.
<!-- SECTION:FINAL_SUMMARY:END -->
