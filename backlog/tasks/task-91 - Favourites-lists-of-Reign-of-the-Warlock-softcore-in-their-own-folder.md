---
id: TASK-91
title: 'Favourites: lists of Reign of the Warlock softcore in their own folder'
status: Done
assignee: []
created_date: '2026-12-19T22:55:58Z'
updated_date: '2026-12-20T06:56:41Z'
labels:
  - backend
  - docs
milestone: m-10
dependencies: []
type: enhancement
ordinal: 99000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The favourite lists of each game mode live in a subfolder of favourites/ named after the mode (expansion/, expansion-hardcore/, rotw-hardcore/), except those of Reign of the Warlock softcore, which are written in favourites/ itself (the place of the lists that existed before the game modes).

Asked by the user on 2026-12-19: the same behaviour for every mode. The lists of Reign of the Warlock softcore are created in favourites/rotw/, like those of the Expansion in their subfolder, and the lists found at the root of favourites/ are migrated to the right folder.

Proposals of the orchestrator for what the request does not say, to confirm before development:

| Point | Proposal |
|---|---|
| Folder of the lists found at the root | favourites/rotw/: they are the lists of Reign of the Warlock softcore today |
| When the migration runs | at the first use of the lists of Reign of the Warlock softcore after the update, like the renaming of warlock-hardcore/ |
| A list of the root whose name already exists in rotw/ | the file of the root is left where it is, untouched and not shown, and a warning is logged; nothing is overwritten |
| A file that cannot be moved | it stays at the root, a warning is logged, and the migration is tried again at the next use |
| What is moved | every .json file of the root, readable or not; the subfolders of the other modes are not touched |
| Logs | INFO with the number of lists moved, WARN for each list left at the root |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A list created, renamed or saved for Reign of the Warlock softcore is written in favourites/rotw/, and nothing is written at the root of favourites/ any more
- [x] #2 The lists found at the root of favourites/ are moved to favourites/rotw/ and are shown as before: names, order and content unchanged
- [x] #3 The folders of the other game modes and their lists are unchanged
- [x] #4 The migration is logged at INFO in the favourites category and checked by a test with log_capture
- [x] #5 storage.md, business-rules.md, rules-implementation.md, functional-specification.md and configuration.md (table of the logs) describe the folder and the migration
- [x] #6 The proposals of the description (folder, moment of the migration, name already taken, file that cannot be moved, logs) and the milestone are asked to the user through the question dialog and recorded in the notes before any development
- [x] #7 A list of the root is never lost nor overwritten: when its name already exists in rotw/ it is moved under another name; when it is unreadable or cannot be moved it stays at the root and a warning is logged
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
Branch `feature/favourites-rotw-folder`, created from `main`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | `folder_of` gives favourites/rotw/ for Reign of the Warlock softcore; migration `root_lists_moved` at each use (readable lists moved, taken name renamed "<name> (2)", unreadable or locked file left with one WARN per run); 10 tests; storage, configuration, architecture, rules, specification, openapi, procedures | e69adba9 / merge on the feature branch | GATES OK (exit 0), 2872 passed, 2 ignored, no golden nor ledger changed, openapi identical | Done |
| 2 | 2 | orchestrator | User guide (folder per mode, file left at the root), PDF, testing.md | 7b62c712 | merged result 7b62c712: GATES OK, 2872 passed, 2 ignored | Done |
| 3 | 3 | orchestrator | Merge into main (5c3579c9, not pushed on the user's request), groma scan and lint: 29 findings, 29 accepted, 0 new | 5c3579c9 | | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-19 | The open points of the description are not decided at the creation of the task: they are asked when the task is started | user |
| 2026-12-20 | Milestone 1.7 (set by the user in the board) | user |
| 2026-12-20 | The migration runs at the first use of the lists of Reign of the Warlock softcore after the update, and is tried again at each use while files remain at the root | user |
| 2026-12-20 | A list of the root whose file name already exists in rotw/ is moved under another name, so both lists are shown (replaces the proposal "left at the root") | user |
| 2026-12-20 | A file that cannot be moved stays at the root, a warning is logged, the others are moved, and the migration is tried again at the next use | user |
| 2026-12-20 | Only the readable lists are moved: an unreadable .json, or one that is not a list, stays at the root with a warning (replaces the proposal "every .json") | user |
| 2026-12-20 | Folder favourites/rotw/; logs INFO with the number of lists moved, WARN for each file left at the root | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | The file name of a list is its name and names are unique without case: a list of the root whose name is taken in rotw/ is moved and renamed "<name> (2)", "(3)"…, entries and order unchanged, logged at INFO | user |
| 2026-12-20 | The warning of a file left at the root is logged once per file per run of the application | user |
| 2026-12-20 | An unreadable file of the root stays a candidate at each use; a .json.renamed of the root is taken back first then moved; an unreadable list of the root does not reserve its name in the mode; .json.tmp leftovers are not touched | developer, accepted by the orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | A moved file takes the name of its list (runes.json holding "Runes" becomes rotw/Runes.json); a file already warned stays silent until the next start whatever the reason; the existing warning of an ignored .json.renamed is repeated at each use as in the folders of the other modes; a rotw/ that cannot be created counts as "cannot be moved" | developer, reported to the user |
| 2026-12-20 | Merged into main without push | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by 5c3579c9 (branch feature/favourites-rotw-folder), shipped in release 1.7. Not pushed yet (user's request).

- The favourite lists of Reign of the Warlock softcore are read and written in favourites/rotw/.
- The readable lists found at the root of favourites/ are moved there at their first use; a taken name becomes "<name> (2)"; an unreadable or locked file stays at the root, warned once per run.
- Checks on the merged result: Rust GATES OK, 2872 passed, 2 ignored; front end unchanged; groma scan and lint: 29 findings, 29 accepted, 0 new.
<!-- SECTION:FINAL_SUMMARY:END -->
