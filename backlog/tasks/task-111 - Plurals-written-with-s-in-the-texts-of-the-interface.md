---
id: TASK-111
title: Plurals written with (s) in the texts of the interface
status: Done
assignee: []
created_date: '2026-12-21T12:29:00Z'
updated_date: '2026-12-21T19:09:22Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 119000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while fixing the summary of a backup of the collection (TASK-86): about fifteen texts of the interface still write a plural as "(s)", in French and in English, where the application elsewhere has a singular key and a plural key (convention of the keys ending in One, chosen when the count is 1). Keys seen on 2026-12-21, fr: move.restored, move.archived, collection.novelties, collection.dated.deletedFound, collection.detail.copies, backup.done, backup.copied, backup.failed, scans.written, scans.errors, scans.reparsed, chars.selected, items.count. en: collection.novelties, collection.dated.deletedFound, backup.done, backup.copied, backup.failed, scans.written, scans.errors, scans.reparsed, items.count. The key collection.restore.done is fixed by TASK-86. The backend texts (translations/en.json, fr.json) are to check the same way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No text of the interface, in any language, holds "(s)": a test of i18n.test.ts checks it over every dictionary
- [x] #2 Each of these texts reads correctly with a count of 0, of 1 and of several, in English and in French, checked by a test
- [x] #3 No backend text holds "(s)", checked by a test of d2r_core::translations
- [x] #4 frontend.md and the user guide quote the new texts where they quoted the old ones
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | each text with a bracket plural gets a singular key (One) and a plural key, in en and fr, chosen by tCount; test over every dictionary that no text holds a bracket plural; tests at 0, 1 and several | afc6e653 | 106 files, 1979 tests, 100% lines and branches, build OK | Done |
| 1 | 2 | rust-developer | test of d2r_core::translations: no backend text holds a bracket plural | 488de515 / 85828a16 | GATES OK, 3292 passed, 0 failed, 2 ignored | Done |
| 2 | 3 | general-purpose | frontend.md, ui-design.md, architecture.md, three procedures and testing.md quote the new texts; five screenshots of the user guide retaken, PDF regenerated | 21d2acf1 | doc_links: 0 problems | Done |
| 3 | 4 | frontend-developer | the older One texts show the real number and go through tCount; every counted text wrong at 1 (or at 0 in French) gets its singular; shared keys count.* joined by the views; test refusing a digit in a One text | 6bfc0643 | checked with the final run (the first run did not complete: Vitest workers timed out under load, no test failed) | Done |
| 3 | 5 | rust-developer | Language::is_singular and translations::text_counted; singular of the write failure of the import and of the failed rollback of a move; tests of the counted keys | 1f120852 / 1a67d70a | GATES OK, 3296 passed, 0 failed, 2 ignored | Done |
| 4 | 6 | general-purpose, orchestrator, doc-reviewer | documents of the counted texts (eight documents), CLAUDE.md, wording reviewed one document at a time | 8fa1d823, 00524ba9, 8ee609af | doc_links: 0 problems | Done |
| 5 | 7 | runners | final check on the result merged with main (26de667d) | merge into main 549a2256 | front: 106 files, 2006 tests, 100% lines and branches, ledger gate without gap, build OK; Rust: GATES OK, 3296 passed, 0 failed | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Also seen in the review of the Collection tab (TASK-107), en: collection.detail.copies (copy(ies)), collection.novelties (find(s)), the text of the finds lost (find(s) lost).

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The older singular texts that wrote the digit 1 take the real number and go through tCount, so that 0 reads with the singular in French | user |
| 2026-12-21 | The texts without brackets that are wrong at 1 (1 stashes, 1 characters, counts of the statistics, the stash and the backups) are fixed in this task, by the same method | user |
| 2026-12-21 | The backend learns to choose a singular or a plural text by a count, for the write failure of the import and the failed rollback of a move (the orchestrator recommended a rephrasing without plural) | user |

| 2026-12-21 | The three backend messages with a plural and no count next to it (files that could not be put back, files put back) stay as they are | user |
| 2026-12-21 | The shared keys count.* (one key per number, joined by the views with a middle dot) are kept | developer, accepted by the user |
| 2026-12-21 | The ratios keep their plural participle in French (1 / 120 trouvés) and the sizes keep "cells" (1 × 1 cells) | user |
| 2026-12-21 | itemMove.titleOne, itemMove.doneOne, buffer.putOne and collection.stats.chartOne stay chosen by their caller: they name an item or a single day instead of counting | developer |
| 2026-12-21 | api.md quotes in full the message of an import that wrote no file (it starts with "failed", not "stopped") | orchestrator |

| Check | Result |
| --- | --- |
| Mutants of the diff of the backend increment (8) | 6 caught, 2 unviable, none missed (developer's run) |
| Golden files and openapi.yaml | unchanged; the two copies of the contract identical (cmp) |
| User guide | five screenshots retaken with increment 3; no text of the guide changed by increments 4 and 5, PDF unchanged since |
| Logs | no event added |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every counted text of the interface and of the backend agrees with its number, in English and in French. Front end: tCount chooses between a key and its One key by Intl.PluralRules (en: 1; fr: 0 and 1); no text writes a plural with brackets nor a digit in a One text; shared keys count.*. Backend: translations::text_counted and Language::is_singular, with a singular form for the write failure of the import and for the failed rollback of a move. Final runners on the merged result: front 106 files, 2006 tests, 100% lines and branches, build OK; Rust GATES OK, 3296 passed, 0 failed. groma scan and lint after the merge: 31 findings, 31 accepted, 0 new. Documents modified: frontend.md, frontend-item-move.md, ui-design.md, architecture.md, api.md, functional-specification.md, testing.md, new-language.md, new-class-or-skills.md, new-item-type.md, CLAUDE.md, five screenshots of the user guide and its PDF. Merge commit into main: 549a2256. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
