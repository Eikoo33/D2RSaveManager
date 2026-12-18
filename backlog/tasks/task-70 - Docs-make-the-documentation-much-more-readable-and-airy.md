---
id: TASK-70
title: 'Docs: make the documentation much more readable and airy'
status: Done
assignee: []
created_date: '2026-12-17T23:43:30Z'
updated_date: '2026-12-18T08:24:32Z'
labels:
  - docs
milestone: m-9
dependencies: []
modified_files:
  - CLAUDE.md
  - README.md
  - doc/development/development.md
  - doc/development/documentation.md
  - doc/development/release.md
  - doc/development/testing.md
  - doc/functional/business-rules.md
  - doc/functional/functional-specification.md
  - doc/installation/windows-installer.md
  - doc/procedures/game-data-update.md
  - doc/procedures/new-class-or-skills.md
  - doc/procedures/new-item-location.md
  - doc/procedures/new-item-quality-or-field.md
  - doc/procedures/new-item-type.md
  - doc/procedures/new-language.md
  - doc/procedures/new-save-format.md
  - doc/technical/api.md
  - doc/technical/architecture.md
  - doc/technical/configuration.md
  - doc/technical/data-model.md
  - doc/technical/frontend-character-sheet.md
  - doc/technical/frontend-item-move.md
  - doc/technical/frontend.md
  - doc/technical/overview.md
  - doc/technical/rules-implementation.md
  - doc/technical/storage.md
  - doc/technical/ui-design-character-sheet.md
  - doc/technical/ui-design.md
  - llm.md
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
- [x] #1 No fact, requirement identifier or source is lost: the words of each document before and after are compared by a script, and every difference is explained
- [x] #2 Every relative link and anchor still resolves, and the anchors cited by other documents, the code and release.sh are kept or updated
- [x] #3 The procedures of doc/procedures/ can still be followed step by step
- [x] #4 Each block of README.md, CLAUDE.md, llm.md and doc/ (outside the user guide, doc/archive/ and the published versions) that holds several facts is cut along its structure: a list for steps, cases or items of the same kind, a table for items that share attributes, titled sub-paragraphs or sub-sections for distinct topics
- [x] #5 The form follows the content, not a length: a short paragraph that says one thing is kept, and no list or table is made of unrelated facts
- [x] #6 A reader finds a fact by scanning the headings and the first words of the bullets, checked by the user on the first document before the others are done
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
- [x] #6 frontend/public/user-guide.pdf regenerated if user-guide.md changes
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | orchestrator | Trial on business-rules.md, then the rules of the user's review applied to it; doc/technical/rules-implementation.md created | e6b51fa1 to d038a5bc / 0e1064d4 | not run (documents only) | done |
| 2 | 2 | ten agents (general-purpose, Opus), one lot of files each | The whole documentation with the rules (24 files; CLAUDE.md, the user guide, doc/archive, doc/versions and openapi.yaml untouched) | 30f8e604 to 082bcfee, fix 56248097 / 0e1064d4 | not run; script: identifiers and headings kept, 0 broken link | done |
| 3 | 3 | orchestrator | Control pass, checks: words, numbers and code names before / after compared for each document (AC 1), links and anchors, dates of history removed | d9b5a763 / 0e1064d4 | not run | done |
| 3 | 4 | five agents (general-purpose, Opus) | Control pass, decisions of the user: increment labels and history removed; each passage in the document of its level (functional specification without API code, field, key nor file name; business rules without key, code nor path; game formulas of data-model.md and visual choices of frontend.md linked); explanations checked in the game tables | 29cfec79, 0b2d5ea8, f1231071, 588e9df2, c5bf4ff0, 54e9d40b, dfa0b335 / 0e1064d4 | not run; script: 26 files, 0 broken link, openapi.yaml copies identical, no code changed | done |
| 4 | 5 | orchestrator | Writing rules recorded: doc/development/documentation.md, llm.md, CLAUDE.md | see git log / 0e1064d4 | not run | done |
| 5 | 6 | runners, orchestrator | Final check on the merged result (cargo xtask verify --without-mutants, npm run test:coverage, npm run build), groma scan and lint after the merge | merge 0e1064d4 | GATES OK, 2451 Rust tests; 1456 front-end tests, build; groma: 0 new finding | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The user guide (doc/functional/user-guide.md, its screenshots and its PDF) is out of the scope for now | user |
| 2026-12-18 | The criterion is a relevant division that eases reading (a list, a table, several sub-paragraphs…), not a length of paragraph | user |
| 2026-12-18 | No loss of data: every fact, value, identifier, date and source of the documents is kept; only the layout changes | user |
| 2026-12-18 | Explanatory diagrams are welcome wherever they help (Mermaid, rendered by GitHub) | user |
| 2026-12-18 | A trial on the first part of business-rules.md (branch feature/readable-docs) is shown to the user before the rest is done | user |
| 2026-12-18 | Three levels of documents: business (the rule of the game or of the domain, true without the application, with its source in the game and what was checked in the game) > functional (what the application does with it: EF / RG / ENF requirements, screens, messages, refusals; it links the business rule and the technical section) > technical (code, API codes, DTO fields, byte layouts, decisions and their date) | user |
| 2026-12-18 | The technical details of the rules go to a new document doc/technical/rules-implementation.md, with the titles of the business rules | user |
| 2026-12-18 | The API refusal codes are technical only: the functional level names the refusal and its message | user |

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

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The dated backup folder is written YYYYMMDD everywhere (AAAAMMJJ removed) | user |
| 2026-12-18 | The design reasons kept in ui-design.md (a former trial reworded as the reason of the current choice: larger cells of 64 px would be too big, the chevron and the bin drawn in SVG) stay | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | business-rules.md, Hidden items: the bullet about the pick checkbox and the buffer button is removed (it is in RG-DEP-03 and RG-DEP-18 of the functional specification) | user |
| 2026-12-18 | business-rules.md, List names: the reason stays in words (each list is kept as one file named after it), the file name itself only in storage.md | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-18 | An inventory with two uniques of one group is left by an older tool only: the game does not produce it (RG-DEP-02 aligned on api.md and the code) | user |
| 2026-12-18 | frontend.md and ui-design.md get a table of contents, and their big parts their own file: frontend-character-sheet.md, frontend-item-move.md, ui-design-character-sheet.md | user |

| 2026-12-18 | Meaning of `set1…7` of properties.txt checked on the web (community D2R Data Guide) and written in game-data-update.md with its source | user |

| Check | Result |
|---|---|
| rust-test-runner on main 0e1064d4, cargo xtask verify --without-mutants | GATES OK: 2451 tests passed, 0 failed, 1 ignored, coverage without gap, cargo deny passed |
| frontend-test-runner on main 0e1064d4, npm run test:coverage and npm run build | green: 82 files, 1456 tests, coverage gate without gap, build without error |
| Links and anchors, 30 files | 0 broken |
| groma scan | created 0, refreshed 72, matched 0 |
| groma lint (tools/groma_lint.py) | 30 findings, 30 accepted, 0 new, 0 stale line |
| User guide | not changed (out of the scope), its PDF not regenerated |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The documentation (README.md, llm.md, doc/ outside the user guide, the archive and the published versions) is restructured so that a fact is found by scanning headings, tables and bullets.

- Three levels of documents: business rules (business-rules.md), what the application does (functional-specification.md, ui-design.md for the visual choices), technical documents. The code names, API codes, DTO fields and setting keys of the rules moved to the new doc/technical/rules-implementation.md.
- Every keyword explained (game codes, columns, statistics, modules with their role), checked in the game tables; no decision author nor date, no history, no increment label left in the documents.
- frontend.md and ui-design.md split: frontend-character-sheet.md, frontend-item-move.md, ui-design-character-sheet.md, each with a table of contents.
- The writing rules are recorded in the new doc/development/documentation.md and named in CLAUDE.md.
- No file of backend/ nor frontend/src/ changed; openapi.yaml untouched.

Merge commit: 0e1064d4 on main. Ships in release 1.6.

Checks: runners green on the merged result (Rust GATES OK, 2451 tests; front end 1456 tests, build), 0 broken link on 30 files, words before / after compared by script, groma scan and lint without new finding.

Known limits: the meaning of set2…7 of properties.txt is a hypothesis (the source describes set1 only); the rendering on GitHub was not checked.
<!-- SECTION:FINAL_SUMMARY:END -->
