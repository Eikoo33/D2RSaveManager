---
id: TASK-91
title: 'Favourites: lists of Reign of the Warlock softcore in their own folder'
status: To Do
assignee: []
created_date: '2026-12-19T22:55:58Z'
updated_date: '2026-12-19T22:57:12Z'
labels:
  - backend
  - docs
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
- [ ] #1 A list created, renamed or saved for Reign of the Warlock softcore is written in favourites/rotw/, and nothing is written at the root of favourites/ any more
- [ ] #2 The lists found at the root of favourites/ are moved to favourites/rotw/ and are shown as before: names, order and content unchanged
- [ ] #3 A list of the root is never lost nor overwritten: when it cannot be moved or its name already exists in rotw/, it stays at the root and a warning is logged
- [ ] #4 The folders of the other game modes and their lists are unchanged
- [ ] #5 The migration is logged at INFO in the favourites category and checked by a test with log_capture
- [ ] #6 storage.md, business-rules.md, rules-implementation.md, functional-specification.md and configuration.md (table of the logs) describe the folder and the migration
- [ ] #7 The proposals of the description (folder, moment of the migration, name already taken, file that cannot be moved, logs) and the milestone are asked to the user through the question dialog and recorded in the notes before any development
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
| --- | --- | --- |
| 2026-12-19 | The open points of the description are not decided at the creation of the task: they are asked when the task is started | user |
<!-- SECTION:NOTES:END -->
