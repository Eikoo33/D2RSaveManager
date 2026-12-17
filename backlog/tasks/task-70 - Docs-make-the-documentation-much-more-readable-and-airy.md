---
id: TASK-70
title: 'Docs: make the documentation much more readable and airy'
status: To Do
assignee: []
created_date: '2026-12-17T23:43:30Z'
updated_date: '2026-12-17T23:44:35Z'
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
User request of 2026-12-18. TASK-66 split frontend.md into sections and bullets; the other documents still pack many facts into one paragraph or bullet. Lines over 600 characters measured on 2026-12-18: business-rules.md 57 (longest 7,772), functional-specification.md 51 (3,716), ui-design.md 44 (6,455), frontend.md 33, architecture.md 24 (6,159), CLAUDE.md 13, api.md 12 (6,842), game-data-update.md 12, new-save-format.md 10, development.md 8, user-guide.md 8, windows-installer.md 5, and a few in the other procedures, testing.md, storage.md, release.md, data-model.md, llm.md and README.md. Goal: a reader finds a fact by scanning headings, then reads short bullets or a table, with blank lines between blocks. The facts, the requirement identifiers (EF-, RG-, ENF-) and their sources stay; frontend.md also loses the history notes that only say when a choice was made, once they are in git or in a Backlog task. Not concerned: doc/archive/, the release notes and version-history.md entries already published, the Backlog files. To decide with the user before starting: the maximum length of a line, the documents to do first, and whether the user guide (whose change means a new PDF) is in the scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No paragraph, bullet or table cell of README.md, CLAUDE.md, llm.md and doc/ (outside doc/archive/ and the published versions) exceeds the length agreed with the user, checked by a script
- [ ] #2 Each document has headings that name its topics, one fact per bullet, a table where several items share the same attributes, and a blank line between blocks
- [ ] #3 No fact, requirement identifier or source is lost: the words of each document before and after are compared by a script, and every difference is explained
- [ ] #4 Every relative link and anchor still resolves, and the anchors cited by other documents, the code and release.sh are kept or updated
- [ ] #5 The procedures of doc/procedures/ can still be followed step by step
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
<!-- SECTION:NOTES:END -->
