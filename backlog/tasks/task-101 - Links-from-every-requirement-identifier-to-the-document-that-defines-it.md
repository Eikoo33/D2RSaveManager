---
id: TASK-101
title: Links from every requirement identifier to the document that defines it
status: In Progress
assignee: []
created_date: '2026-12-20T22:53:51Z'
updated_date: '2026-12-21T13:53:07Z'
labels:
  - docs
milestone: m-10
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | general-purpose | Script tools/doc_links.py (check and fix modes) and requirement identifiers: one anchor per requirement in functional-specification.md, every citation in README.md, llm.md and doc/ linked to it; rule in documentation.md; release.sh and development.md |  |  | to do |
| 2 | 2 | general-purpose | API error codes: one anchor per code in api.md, every citation linked; the script checks them |  |  | to do |
| 2 | 3 | general-purpose | Setting keys: one anchor per key in configuration.md, every citation linked; the script checks them |  |  | to do |
| 3 | 4 | doc-reviewer, runners | Wording of the new rule; PDF of the user guide if the guide changed; final runners |  |  | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The link of a requirement identifier always goes to its requirement in functional-specification.md | user |
| 2026-12-21 | Each requirement gets its own invisible HTML anchor, so the link opens its exact line | user |
| 2026-12-21 | Every citation is a link, not only the first of a section | user |
| 2026-12-21 | The API error codes (to api.md) and the setting keys (to configuration.md) are linked too; the Backlog task IDs are not | user |
| 2026-12-21 | The task ships in release 1.7 | user |
| 2026-12-21 | A Python script in tools/ keeps the links in step, run by hand and by release.sh; no test in the Rust gate | user |
| 2026-12-21 | Branch feature/doc-links, one developer at a time: the increments rewrite the same documents | orchestrator |
<!-- SECTION:NOTES:END -->
