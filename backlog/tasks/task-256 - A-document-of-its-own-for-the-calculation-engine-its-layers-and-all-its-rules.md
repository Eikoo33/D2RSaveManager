---
id: TASK-256
title: 'A document of its own for the calculation engine: its layers and all its rules'
status: In Progress
assignee: []
created_date: '2026-12-29T20:51:04Z'
updated_date: '2026-12-29T22:24:04Z'
labels:
  - docs
milestone: m-15
dependencies:
  - TASK-254
  - TASK-226
type: docs
ordinal: 264000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-29. One document explains in detail the engine that computes the statistics of the sheet: its layers, step by step, and every rule it applies.

The rules of calculation are today in `business-rules.md`, a document of more than 6000 lines, beside the rules on the items. They move to the new document. Nothing is written twice.

The work starts when the corrections of the two weapons and the results of the game checks are merged, so that it moves rules that are up to date.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The document opens with a view of the whole engine: a diagram of the layers, from the bytes of the save to the value shown, and what each layer receives and gives
- [ ] #2 Each layer has its section: reading of the save, tables of the game, formulas, sources, skills and auras, percents, rounding, values shown
- [ ] #3 Each value of the sheet (life, mana, stamina, defense, resistances, attack rating, damage, skills, advanced statistics) has its ordered steps and a worked example with real numbers
- [ ] #4 Every rule of calculation of business-rules.md is in the new document with its source and its degree of proof; none is lost and none is written twice, checked by a comparison of the two versions
- [ ] #5 business-rules.md keeps the rules on the items and links to the new document; every link and anchor of the repository works (doc_links.py: 0 problem)
- [ ] #6 The names of the code stay in rules-implementation.md, linked from the new document
- [ ] #7 llm.md, doc/index.md, documentation.md and CLAUDE.md say which rule goes into which document
- [ ] #8 business-rules.md links to the new document wherever it held or uses a rule of calculation, at the place where a reader looks for it
- [ ] #9 Diagrams (Mermaid) make the engine easy to follow: the layers, the order of the damage of a hit, the attack rating, the defense, the resistances with their maximum, the two weapons in hand, and where the auras and the active skills enter
- [ ] #10 The document also explains what helps to understand the engine: a glossary of the words and columns of the game, the units (256ths, frames), the roundings, the two kinds of game, what the engine does not compute, the known limits, and how a rule is proven and corrected with a capture
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Check | State |
|---|---|---|---|---|---|---|
| 1 | 1 | orchestrator | The sections of calculation leave `business-rules.md`, text unchanged | first commit of `docs/calculation-engine` | comparison of the two versions line by line: 0 line lost, 0 line twice | done |
| 1 | 2 | orchestrator | Links of the repository to the moved titles | second commit | 172 links changed, `doc_links.py`: 0 problem | done |
| 1 | 3 | orchestrator | Overview, layers, each value step by step, glossary, units, roundings, limits, how a rule is proven. Indexes, writing rules, procedures, CLAUDE.md | third and fourth commits | the diagrams drawn with Mermaid, all valid | done |
| 2 | 4 | doc-reviewer | Wording of the new parts | | | in progress |
| 2 | 5 | orchestrator | PDF of the user guide (one link added), merge | | | to do |

| What | Moves | Stays in business-rules.md |
|---|---|---|
| Items | Active items, own and whole set bonuses, runes and gems, from a property code to stats | bases, types, places, hands, requirements |
| Statistics | all the section, defense and attack rating included | experience of a character |
| Mercenary | base values at level L, level of the variant skill, defense, attack rating | type, level, what each kind wears, identity |
| Skills | from the level of a skill to the skills with a duration | trees, order in the save, names, icons, element |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-29 | Every rule of calculation moves to the new document, instead of a shorter guide with links | user |
| 2026-12-29 | Release 1.10, after TASK-254 and the documents of TASK-226 | user |

| 2026-12-29 | Links from business-rules.md to the new document; diagrams wherever they make a calculation easier to follow; every useful detail to understand the engine, chosen by the orchestrator | user |
<!-- SECTION:NOTES:END -->
