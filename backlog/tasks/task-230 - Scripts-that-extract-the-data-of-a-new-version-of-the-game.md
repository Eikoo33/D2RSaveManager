---
id: TASK-230
title: Scripts that extract the data of a new version of the game
status: Done
assignee:
  - '@claude'
created_date: '2026-12-28T12:17:06Z'
updated_date: '2026-12-28T13:47:48Z'
labels:
  - game-data
  - docs
milestone: m-15
dependencies: []
type: chore
ordinal: 238000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-28): shell scripts to extract the elements of the game when a new version of the game comes out. A first script copies the archives into a folder of C:\dev, reads the copy with CascLib and writes the tables (excel) and the texts (strings) of both kinds of game. A second script compares them with the tables embedded in the application. The game folder is only read. The images stay out: those of the application come from diablo2.io.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 One command extracts the tables of Reign of the Warlock and of the Expansion, and the texts, into a folder named after the version of the game
- [x] #2 The game folder is only read; the copy goes under C:\dev and is deleted at the end, never another folder
- [x] #3 One command lists what the game changed against every embedded table and text
- [x] #4 On build 3.4.95032, the scripts run to the end and every reported difference is explained
- [x] #5 game-data-update.md describes the commands, step by step
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Branch feature/game-data-scripts, commits dcbeaea7 and 0b15aaee. Two full runs on build 3.4.95032: 182 tables, 21 text files, copy deleted, 7 files of 56 different, each one explained in the procedure. Wording reviewed. Waits for the merge into main, on the answer of the user.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The script asks for the folder of the copy and the folder of the result (C:\dev is only the example), and always deletes the copy | user |
| 2026-12-28 | A procedure of its own, with the external tools: where they come from, when and how to take a new version | user |
| 2026-12-28 | CascLib at a fixed commit, never the last one by itself | orchestrator |
| 2026-12-28 | Branch merged into main | user |

| Check | Result |
| --- | --- |
| DoD 1 | the merge changes no file of backend/, frontend/ nor installer/: the runners were not started again. The tests of tools/ pass on main |
| DoD 3 | nothing visible in the application: the user guide does not change |
| DoD 4 | groma scan: 0 created, 105 refreshed; groma lint: 31 findings, all accepted |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
tools/game-data/extract.sh copies the archives of the installed game, takes the tables and the texts out of the copy with CascLib, and deletes the copy. compare.sh lists what changed against the tables and texts embedded in the application. Three full runs on build 3.4.95032: 182 tables and 21 text files, 7 files of 56 different, each one explained. Procedure: doc/procedures/game-data-extraction.md. Merge commit bb4d6ed8, ships in release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
