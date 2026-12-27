---
id: TASK-202
title: 'Search: oe and œ, ae and æ find the same texts'
status: Done
assignee: []
created_date: '2026-12-26T17:14:03Z'
updated_date: '2026-12-26T21:31:24Z'
labels:
  - backend
milestone: m-12
dependencies: []
type: enhancement
ordinal: 210000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's decision (2026-12-26): the search for 'oeil' does not find 'Œil' today, in the item search as in the catalogue search of the overlay, because the normalisation of the searched text does not split the ligatures. Make 'oe' and 'œ', 'ae' and 'æ' equivalent in every search (search::normalize of d2r-core). The catalogue search of TASK-181 lives on the overlay branch and gets the fix when that branch takes main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The search for oeil finds an item whose French name holds Œil
- [x] #2 The search for œil finds the same items
- [x] #3 business-rules.md says that the ligatures are searched as two letters
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| 2026-12-26 | Lists sorted by the server: a name with œ is sorted at oe, æ at ae | user |
| 2026-12-26 | The character filter and Find by name treat the apostrophe and the space like the item search: l oeil finds the name | user |
| 2026-12-26 | These two filters keep finding a typed word anywhere in the name, not only at the start of a word | user |
| 2026-12-26 | Merge into main approved after these are applied and revalidated | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by e7e0990e, ships in release 1.9. The ligatures œ and æ are read as oe and ae in the item search, in the name filters of the Characters and Collection tabs, and in the sorts of names (backend sort_text, browser nameFilter). The sharp s is not folded. Checks: cargo xtask verify --without-mutants GATES OK (3508 tests), front end 4153 tests in 164 files at 100 %, gate 193 files without gap, build ok, doc_links 0 problem, openapi files identical. Documents: business-rules.md, rules-implementation.md, functional-specification.md, user-guide.md and its PDF, frontend.md, api.md, data-model.md, openapi.yaml, architecture.md, new-language.md, testing.md. Not done: groma scan and lint (DoD 4), run on the user's request.
<!-- SECTION:FINAL_SUMMARY:END -->
