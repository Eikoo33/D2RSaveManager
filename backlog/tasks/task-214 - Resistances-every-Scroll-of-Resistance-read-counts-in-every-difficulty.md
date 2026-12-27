---
id: TASK-214
title: 'Resistances: every Scroll of Resistance read counts in every difficulty'
status: Done
assignee: []
created_date: '2026-12-27T13:53:43Z'
updated_date: '2026-12-27T16:56:34Z'
labels:
  - backend
  - docs
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 222000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The character sheet gives resistances that are too low in Normal and in Nightmare for a character that read the Scroll of Resistance of Anya in a later difficulty. The application counts +10 per scroll read in the difficulty shown or in the earlier ones. The game counts every scroll read, in every difficulty. In Hell both rules give the same value, so the defect was never seen there. It exists in the published versions.

Seen in game on 2026-12-27:
- Baltazar (three scrolls read, items of the reference save): Nightmare fire 5, lightning 5, cold -10, poison -10 (application: -5, -5, -20, -20); Normal fire 45, lightning 45, cold 30, poison 30 (application: 25, 25, 10, 10).
- Clood: Nightmare lightning 1, cold -10, poison -10 (application: -9, -20, -20); Normal cold 30, poison 30.

Decision of the user (2026-12-27): fixed in 1.9, right away, on the branch of TASK-27 (feature/skills-in-statistics), by the Rust developer of the auras.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The resistances of a character count +10 for each Scroll of Resistance read, in the three difficulties
- [x] #2 The resistances of Baltazar are those of the game: Normal 45 / 30 / 45 / 30, Nightmare 5 / -10 / 5 / -10, Hell unchanged (fire, cold, lightning, poison)
- [x] #3 The detail of a resistance shows the scrolls that count
- [x] #4 The rule is corrected in business-rules.md, functional-specification.md and rules-implementation.md, with the game captures as its source
- [x] #5 The golden files that change are reviewed line by line
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fix c1f04a6b: every Scroll of Resistance read counts +10 in every difficulty (read_quests -> Character.anya_scrolls, anya_resistance in statistics.rs). Baltazar matches the game in Normal, Nightmare and Hell; 28 golden files changed and reviewed. Rule corrected in business-rules.md, functional-specification.md and rules-implementation.md. No user-guide change. Verification: rust-test-runner GATES OK (cargo xtask verify --without-mutants, 3667 passed, 2 ignored) on the merged tree; frontend-test-runner green (4284 tests in 166 files, coverage gate 196 files, build without warning); doc_links 0 problem; both openapi.yaml identical. groma scan and lint run after the merge and reported to the user (6 new findings, 2 stale accepted lines: the user's decisions pending). Merge commit e2ddf847 on main (not pushed), ships in release 1.9. Still unchecked in game: a character with only one or two scrolls.
<!-- SECTION:FINAL_SUMMARY:END -->
