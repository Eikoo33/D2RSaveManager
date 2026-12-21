---
id: TASK-101
title: Links from every requirement identifier to the document that defines it
status: To Do
assignee: []
created_date: '2026-12-20T22:53:51Z'
labels:
  - docs
dependencies: []
type: docs
ordinal: 109000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The documentation cites the requirement identifiers (`EF-…`, `RG-…`, `ENF-…`, for example `RG-ARC-04`) as plain text: about 1050 citations in 22 documents, 8 of them already links. The reader cannot jump from a citation to the rule it names. Each citation must be a link to the place that defines the identifier (for `RG-ARC-04`: its functional rule in doc/functional/functional-specification.md).

Requested by the user on 2026-12-20, while reading doc/technical/api.md.

Open questions, to ask when the task is launched:
- which release (milestone) it goes into;
- the target of a link: the requirement in functional-specification.md only, or the business rule in business-rules.md when one details it;
- the anchor: the requirements are list items (`- **RG-ARC-04** …`), which have no anchor in Markdown; an explicit anchor per requirement (`<a id="rg-arc-04">`), or a link to the heading of its section;
- whether every citation of an identifier is linked, or only the first one of each section;
- whether the other codes are linked too: the Backlog tasks (`TASK-86`), the API error codes (to api.md), the setting keys (to configuration.md);
- whether a test or a script keeps the links in step (an identifier without a definition, a citation without a link), and whether the PDF of the user guide and its generator follow.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every citation of a requirement identifier in README.md, llm.md and doc/ (archive and versions excluded) is a link to its definition
- [ ] #2 Each link opens the document at the requirement it names
- [ ] #3 doc/development/documentation.md gives the rule for citing an identifier
- [ ] #4 No link is broken: every target anchor exists
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
