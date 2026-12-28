---
id: TASK-227
title: 'Two-handed sword of a Barbarian: an item of unknown base in the other hand'
status: Done
assignee: []
created_date: '2026-12-28T08:05:09Z'
updated_date: '2026-12-28T08:17:24Z'
labels:
  - backend
  - docs
milestone: m-12
dependencies: []
type: task
ordinal: 235000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of TASK-225 (2026-12-28). After the check in the game (Picsou, Shadowfang and a Monarch he cannot use: 92-198), the two-hand damage of a 1or2handed sword is taken only when the other hand of the weapon set holds nothing. The code counts any worn item there, even one whose base the application does not know (an item of a later version of the game). No test nor document states this case. User decision (2026-12-28): the behaviour is validated; a test pins it and business-rules.md says it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test shows that an item of unknown base worn in the other hand keeps the one-hand damage of the sword of a Barbarian
- [x] #2 business-rules.md and rules-implementation.md state the case, as a choice of the application that no capture shows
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | test of the item of unknown base in the other hand, sentence in business-rules.md and rules-implementation.md, three precisions of the reviewers | fded443b, 1f337400 | GATES OK, 3699 passed, 2 ignored | done |
| 1 | 2 | doc-reviewer | wording of the documents changed | f3cac200 | - | done |
| 1 | 3 | frontend-developer | PDF of the user guide regenerated | 8220ae60 | 67 pages, version unchanged | done |
| 2 | 4 | orchestrator | merge into main with the late wording review of TASK-224, TASK-225 and TASK-197 (6dc76562), groma scan and lint | 45dea3e6 | no code change after the Rust green; the front end only gets the PDF since its green run (4298 tests, build); groma: 31 findings, all accepted, 0 new | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-28 | An item of unknown base worn in the other hand keeps the one-hand damage of the sword; a test pins it and business-rules.md says it | user |
| 2026-12-28 | The production code is unchanged: the test is a characterization test, seen failing on a broken condition | developer, accepted by the orchestrator |
| 2026-12-28 | The branch also carries the wording review that four commits of documents of TASK-224, TASK-225 and TASK-197 had missed before their merge | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A test now pins the case the user validated: a Barbarian who holds a two-handed sword keeps its one-hand damage when his other hand holds an item whose base the application does not know. business-rules.md and rules-implementation.md state it as a choice of the application that no capture of the game shows. The production code did not change.

The same branch carries the wording review of the documents that TASK-224, TASK-225 and TASK-197 had merged without it, three precisions found by the reviewers (rounding line, statistics that vary with the time of day, auras under the physical damage) and the PDF of the user guide.

Merge commit: 45dea3e6 on main. Ships in release 1.9.

Checks: cargo xtask verify --without-mutants GATES OK, 3699 tests passed, 2 ignored; front end unchanged but for the PDF; doc_links 0 problems; the two openapi.yaml identical; groma scan and lint: nothing new.

Documents modified: business-rules.md, functional-specification.md, rules-implementation.md, api.md, data-model.md, game-data-update.md, testing.md, user-guide.md and its PDF.
<!-- SECTION:FINAL_SUMMARY:END -->
