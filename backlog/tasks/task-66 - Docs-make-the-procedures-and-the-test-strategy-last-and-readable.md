---
id: TASK-66
title: 'Docs: make the procedures and the test strategy last and readable'
status: To Do
assignee: []
created_date: '2026-12-17T18:23:43Z'
labels:
  - docs
milestone: m-4
dependencies: []
references:
  - doc/procedures/game-data-update.md
  - doc/development/testing.md
  - doc/technical/frontend.md
priority: medium
type: docs
ordinal: 74000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the review of the TASK-52 documentation on 2026-12-17. (1) The comparison script of game-data-update.md uses the row position as the key of a row without key, which collides with real identifiers: 6 rows of uniqueitems.txt and 1 of setitems.txt are lost; it is also case-sensitive, while the document writes `name` for magicprefix.txt and magicsuffix.txt whose column is `Name`, so a change there goes unseen. (2) The procedures cite about 200 distinct file:line references: 24 % do not match the 1.4 code (2 days older) and 51 % the 1.3 code (3 days older). (3) About 38,000 of the 41,000 words of testing.md are the dated journal under "Current state", naming tests and types that no longer exist. (4) The procedures are meant for a human but tell the reader to go through the runners, and the golden files command is copied in all seven. (5) frontend.md has 28 lines over 1,500 characters, one of 11,200.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The comparison script of game-data-update.md reports every added, removed and changed row of the embedded tables, rows without key included, and refuses a column name absent from the header
- [ ] #2 The procedures name functions, types and tests instead of line numbers
- [ ] #3 testing.md describes the current state only, its dated journal left to git, and the rule of CLAUDE.md about this section matches
- [ ] #4 The procedures give a human the commands to run directly, and the shared steps (golden files, checks) are written once in game-data-update.md and linked
- [ ] #5 frontend.md holds the same facts with no line over 1,500 characters
- [ ] #6 Every relative link and anchor of doc/, README.md, CLAUDE.md and llm.md resolves
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
