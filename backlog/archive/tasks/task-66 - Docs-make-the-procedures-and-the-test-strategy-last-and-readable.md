---
id: TASK-66
title: 'Docs: make the procedures and the test strategy last and readable'
status: Done
assignee: []
created_date: '2026-12-17T18:23:43Z'
updated_date: '2026-12-17T20:31:30Z'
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
- [x] #1 The comparison script of game-data-update.md reports every added, removed and changed row of the embedded tables, rows without key included, and refuses a column name absent from the header
- [x] #2 The procedures name functions, types and tests instead of line numbers
- [x] #3 testing.md describes the current state only, its dated journal left to git, and the rule of CLAUDE.md about this section matches
- [x] #4 The procedures give a human the commands to run directly, and the shared steps (golden files, checks) are written once in game-data-update.md and linked
- [x] #5 frontend.md holds the same facts with no line over 1,500 characters
- [x] #6 Every relative link and anchor of doc/, README.md, CLAUDE.md and llm.md resolves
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | D1 | orchestrator | line references of the procedures replaced by names | 0d64fc93 / ef20ebc8 | covered by the final check | Done |
| 1 | D2 | orchestrator | comparison script, shared steps of the procedures, testing.md, frontend.md, CLAUDE.md, agent files | bea7781e / ef20ebc8 | GATES OK, 2451 passed, 1 ignored; front 1455 tests, 100%, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | The comparison script also numbers a repeated key and compares every column by default; column names are read regardless of case, as the application does | orchestrator |
| 2026-12-17 | frontend.md is split by a script into sections and bullets, its words unchanged; a later edit can shorten it | orchestrator |
| 2026-12-17 | testing.md keeps only the last validated figures; the journal stays in git and in the Backlog notes | orchestrator, from the task |

| Check | Result |
|---|---|
| Script on the 22 embedded tables | no row lost, uniqueitems (6 rows without *ID) and setitems included |
| Script on altered copies | removed, added and changed rows reported; unknown column refused |
| frontend.md before / after | same words, only headings added; longest line under 1,500 characters |
| Links and anchors of 45 Markdown files | 504 checked, 0 broken |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The seven procedures name functions, types and tests instead of line numbers, give the commands a human runs, and share their common steps in game-data-update.md, whose comparison script loses no row. testing.md describes the current state only. frontend.md has one section per screen and one bullet per fact, its text unchanged. CLAUDE.md and the two Rust agent files match. No visible change, so the user guide is untouched. Groma: 32 findings, unchanged. Merge commit ef20ebc8, ships in 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
