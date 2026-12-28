---
id: TASK-234
title: >-
  Details of the sheet: lines rounded so that they add up, without a rounding
  line
status: Done
assignee: []
created_date: '2026-12-28T18:29:20Z'
updated_date: '2026-12-28T20:14:37Z'
labels:
  - backend
  - frontend
milestone: m-15
dependencies: []
type: enhancement
ordinal: 242000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-28), from the detail of the physical damage of a mercenary (266-304: base 56-64, Strength +103/+118, Might +106/+121, Rounding +1/+1). The user prefers a detail that is rounded correctly, without a rounding line.

Today each line of a detail is rounded down on its own, and a line "Rounding" / « Arrondi » holds the difference with the total. The game rounds the total down once.

What is wanted, in every detail of the sheet (character and mercenary, statistics, advanced statistics, selected skills):

- the total stays the one of the game. No total changes, not even by one point;
- the line "Rounding" disappears;
- the lines add up exactly to the total. The missing points go to the lines with the largest decimals, one point each.

Example: Strength 103.6 and Might 106.4, for a total of 266, give 104 and 106. Without Might, the total is 159, so Strength stays at 103.

The user asked for real checks that everything still adds up. A detail that does not add up is reported to them before any other choice.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No detail of the sheet has a rounding line any more, for the character and for the mercenary
- [x] #2 In every detail of every reference save, the lines add up exactly to the value shown
- [x] #3 No total changes: the values of the golden files are the same before and after
- [x] #4 No line is more than one point away from its exact value, and a line without decimals never changes
- [x] #5 business-rules.md gives the rule with the example of the user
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
| 1 | 1 | rust-developer | Exact parts, points given to the largest decimals, `rounding` removed from the domain, the API, the contract and the golden files | `5992e8ef` | with 1b | done |
| 1 | 1b | rust-developer | One share when it is enough, by steps only when needed (Holy Fire) | `b852abd7` | verify without mutants green, 3929 tests (unit 3137, integration 739, golden 53) | done |
| 2 | 2 | frontend-developer | The label « Arrondi » and the kind `rounding` removed | `c88cfd44` | 4408 tests (unit 644, component 2750, integration 1014), coverage 100 %, build green | done |
| 3 | 3 | orchestrator | Independent check on the golden files before and after: same totals, exact sums, no line moved by more than one point | | run again after 1b: 519 golden files, 0 problem | done |
| 3 | 4 | orchestrator, doc-reviewer | Documents, PDF of the guide, Groma, merge | `59b3baac` / `3e25b998` | doc_links 0 problem, Groma 31 findings, 31 accepted | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The total stays the one of the game, the missing points go to the lines with the largest decimals, the rounding line disappears | user |
| 2026-12-28 | In every detail of the sheet | user |
| 2026-12-28 | A detail that does not add up is discussed with the user again | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | Holy Fire: a single share when it adds up, by steps only when needed, so that a whole line never changes | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | Criterion 4 has two exceptions in the reference saves: Holy Shock 22 and Sanctuary 3 keep a share at each step, because their parts rounded down already exceed the total of the game. One line is then up to 1.44 points from its exact value | consequence of the user's choice (by steps only when needed) |
| 2026-12-28 | Groma: shares.rs joins Wearer statistics; the likeness of `of` and `from_both` is accepted | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The details of the sheet have no rounding line any more. The total stays the one of the game. The missing points go to the lines with the largest decimals. The points are shared once, and step by step only when a single share is impossible (Holy Shock 22, Sanctuary 3).

Merge commit 3e25b998, ships in 1.10. Checks: 3929 Rust tests, 4408 front-end tests, coverage 100 %, build green; 519 golden files compared before and after, 0 problem, no total changed. The runners ran on the code of the merge; only documents, Groma and the PDF were committed after them. The values of Holy Fire are not in the golden files: tests/details_add_up.rs checks them.
<!-- SECTION:FINAL_SUMMARY:END -->
