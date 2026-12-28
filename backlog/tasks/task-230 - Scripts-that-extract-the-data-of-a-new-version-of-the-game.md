---
id: TASK-230
title: Scripts that extract the data of a new version of the game
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-28T12:17:06Z'
updated_date: '2026-12-28T12:28:57Z'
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
- [ ] #1 One command extracts the tables of Reign of the Warlock and of the Expansion, and the texts, into a folder named after the version of the game
- [ ] #2 The game folder is only read; the copy goes under C:\dev and is deleted at the end, never another folder
- [ ] #3 One command lists what the game changed against every embedded table and text
- [ ] #4 On build 3.4.95032, the scripts run to the end and every reported difference is explained
- [ ] #5 game-data-update.md describes the commands, step by step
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
Branch feature/game-data-scripts, commits dcbeaea7 and 0b15aaee. Two full runs on build 3.4.95032: 182 tables, 21 text files, copy deleted, 7 files of 56 different, each one explained in the procedure. Wording reviewed. Waits for the merge into main, on the answer of the user.
<!-- SECTION:NOTES:END -->
