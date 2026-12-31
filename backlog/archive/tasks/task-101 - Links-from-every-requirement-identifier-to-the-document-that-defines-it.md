---
id: TASK-101
title: Links from every requirement identifier to the document that defines it
status: Done
assignee: []
created_date: '2026-12-20T22:53:51Z'
updated_date: '2026-12-21T14:45:20Z'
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
- [x] #1 Every citation of a requirement identifier in README.md, llm.md and doc/ (archive and versions excluded) is a link to its definition
- [x] #2 Each link opens the document at the requirement it names
- [x] #3 doc/development/documentation.md gives the rule for citing an identifier
- [x] #4 No link is broken: every target anchor exists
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
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | general-purpose | Script tools/doc_links.py (check and fix modes) and requirement identifiers: 212 anchors in functional-specification.md, 919 citations linked in 23 documents; rule in documentation.md; release.sh and development.md | 5b9fea3c | 37 tests of tools/, check: 0 problems | done |
| 2 | 2 | general-purpose | API error codes: 58 anchors in api.md, 471 citations linked; the list comes from the contract (openapi.yaml) | ad2fedaf | check: 0 problems | done |
| 2 | 3 | general-purpose | Setting keys: 21 anchors in configuration.md, 170 citations linked; 8 ambiguous keys linked only where the text names the setting | b86a6301, 12b60879 | 60 tests of tools/, check: 0 problems | done |
| 3 | 4 | doc-reviewer, general-purpose | Wording of the rule; rule completed from the script; a renamed heading "Settings" of api.md is reported | 5 commits up to f9c70a77 | 62 tests of tools/, check: 0 problems | done |
| 3 | main | orchestrator | main merged into the branch; final runners; merge into main | a20c16b7 / fd87b6b4 | on f9c70a77: GATES OK, 3289 passed, 2 ignored; front end 106 files, 1945 tests, 100 %, build OK | done |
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

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The anchor is written on the line of the requirement, between the dash and the bold identifier | developer |
| 2026-12-21 | Left as plain text: identifiers in headings, code blocks and Mermaid diagrams, and the families written with a wildcard (EF-COF-*, RG-EXP-*) | developer |
| 2026-12-21 | The list of the error codes comes from the contract, the list of the setting keys from JsonSettingsStore; the anchors of codes and keys are written by hand | developer |
| 2026-12-21 | An ambiguous setting key (8 of them, also a DTO field or a word of the game) is linked only where the text names the setting; 52 citations stay unlinked, no false link rather than full coverage | orchestrator |

| Check | Result |
| --- | --- |
| python3 tools/doc_links.py on main after the merge | 0 problems; a second --fix changes nothing |
| Removing the anchors and undoing the links | gives back each document byte for byte (developer) |
| Tree of the merge commit fd87b6b4 | identical to f9c70a77, checked by both runners |
| groma scan and lint on main | 31 findings, 31 accepted, 0 new, 0 stale lines |
| Not checked | the rendering of the anchors on GitHub; the user guide cites no identifier, its PDF is unchanged |

| Check | Result |
| --- | --- |
| Rendering of the anchors on GitHub | confirmed by the user on 2026-12-21: a link opens its requirement. In the source editor of VS Code a link only opens the file, because the editor follows a fragment to a heading only; kept as it is (user) |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every citation of a requirement identifier, of an API error code and of a setting key in the documentation is a link to its definition: 212 requirements anchored in functional-specification.md, 58 error codes in api.md, 21 setting keys in configuration.md, 1560 citations linked. tools/doc_links.py checks and fixes the links and is run by release.sh; documentation.md gives the rule. Exceptions kept as plain text: headings, code blocks, diagrams, wildcard families, and ambiguous setting keys where the text does not name the setting. Runners green on the merged result (GATES OK, 3289 Rust tests; 1945 front tests, 100 %, build OK). Merge commit fd87b6b4 on main; ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
