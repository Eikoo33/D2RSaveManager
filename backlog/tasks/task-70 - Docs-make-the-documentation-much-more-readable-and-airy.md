---
id: TASK-70
title: 'Docs: make the documentation much more readable and airy'
status: In Progress
assignee: []
created_date: '2026-12-17T23:43:30Z'
updated_date: '2026-12-18T00:04:12Z'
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

State on 2026-12-18 (end of day): trial on branch feature/readable-docs (worktree D2RSaveManager-wt/readable), commits e6b51fa1, acef0dc9, 4887d9cc, fbc78697; not merged, not pushed. Done: first half of business-rules.md restructured; twelve sections split into business text + doc/technical/rules-implementation.md (indexed in llm.md); RG-OBJ-01, RG-DEP-01, RG-DEP-02 redistributed across the three levels. Waiting: the user's validation of the three-level split before treating the rest (temporary headings 'Other rules', 'Other statistics', 'Other game rules' still in place).
<!-- SECTION:NOTES:END -->
