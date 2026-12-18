---
id: TASK-70
title: 'Docs: make the documentation much more readable and airy'
status: In Progress
assignee: []
created_date: '2026-12-17T23:43:30Z'
updated_date: '2026-12-18T07:55:42Z'
labels:
  - docs
milestone: m-9
dependencies: []
priority: medium
type: docs
ordinal: 78000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User requests of 2026-12-18. The documentation packs many facts into single paragraphs and bullets: a reader cannot find one fact without reading the whole block. The goal is not a maximum length but a division that makes sense for the reader: each block is cut along its own structure, as a list (steps, cases, items of the same kind), a table (several items with the same attributes), or several sub-paragraphs or sub-sections with a title (distinct topics), with blank lines between blocks. A short paragraph that says one thing stays a paragraph. Most loaded documents, measured on 2026-12-18 by their lines over 600 characters, only as a hint of where to look: business-rules.md 57, functional-specification.md 51, ui-design.md 44, frontend.md 33, architecture.md 24, CLAUDE.md 13, api.md 12, game-data-update.md 12, new-save-format.md 10, development.md 8, then windows-installer.md, the other procedures, testing.md, storage.md, release.md, data-model.md, llm.md and README.md. The facts, the requirement identifiers (EF-, RG-, ENF-) and their sources stay. Not concerned: the user guide and its PDF (user decision), doc/archive/, the release notes and the version-history.md entries already published, the Backlog files. To decide with the user before starting: the documents to do first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No fact, requirement identifier or source is lost: the words of each document before and after are compared by a script, and every difference is explained
- [ ] #2 Every relative link and anchor still resolves, and the anchors cited by other documents, the code and release.sh are kept or updated
- [ ] #3 The procedures of doc/procedures/ can still be followed step by step
- [ ] #4 Each block of README.md, CLAUDE.md, llm.md and doc/ (outside the user guide, doc/archive/ and the published versions) that holds several facts is cut along its structure: a list for steps, cases or items of the same kind, a table for items that share attributes, titled sub-paragraphs or sub-sections for distinct topics
- [ ] #5 The form follows the content, not a length: a short paragraph that says one thing is kept, and no list or table is made of unrelated facts
- [ ] #6 A reader finds a fact by scanning the headings and the first words of the bullets, checked by the user on the first document before the others are done
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
- [ ] #6 frontend/public/user-guide.pdf regenerated if user-guide.md changes
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | orchestrator | Trial: first half of business-rules.md restructured, twelve sections split into business text + doc/technical/rules-implementation.md, RG-OBJ-01, RG-DEP-01, RG-DEP-02 across the three levels | e6b51fa1 to fbc78697 / not merged | not run (documents only) | done, to review |
| 1 | 2 | orchestrator | Review of the trial by the user: game codes explained, modules with their role in the technical document, no chained sentences, decision attributions removed | a3e3eb89 to dccc86ab / not merged | not run | done, to review |
| 1 | 3 | orchestrator | Rest of business-rules.md with the rules of the review; statistics and properties explained | 6958ff6c to d038a5bc / not merged | not run | done, to review |
| 2 | 4 | ten agents (general-purpose, Opus), one lot of files each | The whole documentation with the rules: first part of business-rules.md and rules-implementation.md (30f8e604); development, release, testing, installer, README, llm (59e0f859); procedures (1a6ec6e0, c4c5c78f, 0056731c); functional-specification.md (dcea0b1c); ui-design.md (1a67cdfc); api, data-model, configuration, storage (354d5139, fix 56248097); frontend.md (e11a1900); architecture.md, overview.md (082bcfee) | see content / not merged | not run; checked by script: identifiers and headings kept, 26 files, 0 broken link or anchor | done, to review |
| 3 | 5 | orchestrator | Control pass with the user: passages to move between the three levels (API codes and setting keys in the functional and business documents, game formulas in data-model.md, visual choices in frontend.md), history sentences removed with the attributions, increment labels, long documents (frontend.md, ui-design.md), keywords left unexplained | | | to do |
| 4 | 6 | orchestrator | Last increment (user request, 2026-12-18): record every writing rule of this task for the future changes of the documentation, in CLAUDE.md and the document of its category | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The user guide (doc/functional/user-guide.md, its screenshots and its PDF) is out of the scope for now | user |
| 2026-12-18 | The criterion is a relevant division that eases reading (a list, a table, several sub-paragraphs…), not a length of paragraph | user |
| 2026-12-18 | No loss of data: every fact, value, identifier, date and source of the documents is kept; only the layout changes | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | Every game code (type, item, column) is named and explained where it first appears | user |
| 2026-12-18 | A module, function or type is never cited without what it does, and it is cited in the technical document, not in the business document (tables crate / module / role) | user |
| 2026-12-18 | No long sentence chained with semicolons: a list, a table of cases or numbered steps | user |
| 2026-12-18 | The attributions of decisions (user decision, orchestrator or developer choice, their dates, quoted requests) are removed from the documents: this replaces "every date is kept" and "decisions and their date" of the technical level for these mentions | user |
| 2026-12-18 | The rest is treated with these rules without waiting; a control pass is made afterwards with the user | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The whole documentation is taken up again with the rules of the review, ten agents in parallel, one lot of files each | user |
| 2026-12-18 | CLAUDE.md is not restructured and keeps its attributions; it only receives the writing rules of the documentation at the end of the task (increment 6) | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The dates of history (delivery, change, former state) are removed; the dates of a check in the game or in the code, of a measurement and of a source commit are kept | user |
| 2026-12-18 | The increment labels of the development (S6, T1, Q5, 9ak, F5, M19…) are removed; the feature name and the Backlog task id stay | user |
| 2026-12-18 | Every passage at the wrong level moves to the document of its level and leaves a link: API codes, DTO fields and setting keys out of the functional and business documents, section 8 API mapping, game formulas repeated in data-model.md, visual choices in frontend.md | user |
| 2026-12-18 | The whole history is removed: the documentation describes the current state; the requirements marked Removed or Withdrawn keep their line so that their identifier is not reused | user |
<!-- SECTION:NOTES:END -->
