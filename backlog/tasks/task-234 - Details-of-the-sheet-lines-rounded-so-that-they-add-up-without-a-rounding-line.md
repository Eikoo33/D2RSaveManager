---
id: TASK-234
title: >-
  Details of the sheet: lines rounded so that they add up, without a rounding
  line
status: In Progress
assignee: []
created_date: '2026-12-28T18:29:20Z'
updated_date: '2026-12-28T19:37:56Z'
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
- [ ] #1 No detail of the sheet has a rounding line any more, for the character and for the mercenary
- [ ] #2 In every detail of every reference save, the lines add up exactly to the value shown
- [ ] #3 No total changes: the values of the golden files are the same before and after
- [ ] #4 No line is more than one point away from its exact value, and a line without decimals never changes
- [ ] #5 business-rules.md gives the rule with the example of the user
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
| 1 | 1 | rust-developer | Exact parts, points given to the largest decimals, `rounding` removed from the domain, the API, the contract and the golden files | `5992e8ef` | runner after 1b | done |
| 1 | 1b | rust-developer | One share when it is enough, by steps only when needed (Holy Fire) | | | in progress |
| 2 | 2 | frontend-developer | The label « Arrondi » and the kind `rounding` removed | | | in progress |
| 3 | 3 | orchestrator | Independent check on the golden files before and after: same totals, exact sums, no line moved by more than one point | | 519 golden files compared: 0 problem, 206 rounding lines gone, no line moved by more than 1 | to run again after 1b |
| 3 | 4 | orchestrator, doc-reviewer | Documents, screenshots and PDF of the guide if they show the line, Groma, merge | | | to do |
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
<!-- SECTION:NOTES:END -->
