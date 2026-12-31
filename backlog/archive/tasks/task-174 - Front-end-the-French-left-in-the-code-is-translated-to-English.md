---
id: TASK-174
title: 'Front end: the French left in the code is translated to English'
status: Done
assignee: []
created_date: '2026-12-23T18:27:40Z'
updated_date: '2026-12-23T19:02:22Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: chore
ordinal: 182000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Request of the user (2026-12-23): translate at once the French left in the code of the front end, instead of waiting for each file to be touched. Measure of the day: about 40 files with French comments (about 170 lines) and about 31 test files with French test names (about 170 names), outside locales/. No behaviour changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No comment, test name (describe, it) nor identifier in French is left in frontend/ (src, scripts, configuration), outside the data that stay French (locales/fr.ts, French strings expected by tests)
- [x] #2 A test name cited in doc/ is updated with its translation (grep)
- [x] #3 No behaviour changes: the same number of tests pass, coverage stays 100%
- [x] #4 CLAUDE.md no longer says that untouched files wait for their turn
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
|---|---|---|---|---|---|---|
| 1 | A | frontend-developer | 44 files listed, 17 changed: the two scripts, charmTones, collapsedGroups, BufferMark, BufferToggle, the seven README files of the assets (26 comments, 21 test names) | a6b97af8 | developer pass: 3982 tests, 100% | Done |
| 1 | B | frontend-developer | 39 files listed, 14 changed, components DuplicateMark to MoveMenu (31 comments, 51 test names) | e2e1ec10 | developer pass: 3982 tests, 100% | Done |
| 1 | C | frontend-developer | 56 files listed, 36 changed (123 comments, 136 test names, identifier EPEE renamed SWORD), four test names updated in new-item-type.md | 51d386ed | PASS on 33583693 (the three lots gathered): 3982 tests in 162 files, 100% lines and branches, build OK | Done |
| 2 | last pass | frontend-developer | Messages of coverage-gate.mjs and user-guide-pdf.mjs in English, header of coverage-ledger.txt, comments of favicon.svg, overview.md, game-data-update.md; final sweep | 211d601f, b7ccdb83, fd7fad8e | developer pass: 4001 tests, 100% | Done |
| 2 | rule | orchestrator | CLAUDE.md (the front end is entirely in English) and the definition of frontend-test-runner (message of the gate) | 3cd8e030 / merge b7b74569 | PASS on 3cd8e030 (main merged in): 4001 tests in 162 files, 100% lines (4869) and branches (3726), gate line "Coverage gate: 189 files, 0 in the ledger, no gap.", build OK | Done |
| 2 | review | doc-reviewer | overview.md, game-data-update.md, new-item-type.md: nothing to rewrite, facts right | none | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Translate at once the French left in the code of the front end | user |
| 2026-12-23 | The messages printed by the two scripts go to English, like those of xtask | user |
| 2026-12-23 | The invented French values of the tests ("Titre", "Supprimer", "Épée"...) stay: they are data | user |
| 2026-12-23 | The seven README files of frontend/src/assets are translated in full: they are texts, not data | developer, accepted by the orchestrator |
| 2026-12-23 | scans, backups, SheetItems, listKeys and ItemsView were left to the tasks that changed them at the same time (TASK-171, 172, 175, 176); a grep found no French left in them | orchestrator |

| Message of the scripts | Before | After |
|---|---|---|
| coverage-gate | Barrière de couverture : N fichiers, N dans le registre, aucun écart. | Coverage gate: N files, N in the ledger, no gap. |
| coverage-gate | N écart(s) avec coverage-ledger.txt : | N gap(s) with coverage-ledger.txt: |
| user-guide-pdf | Edge introuvable : ... (variable EDGE) | Edge not found: ... (variable EDGE) |
| user-guide-pdf | Edge n a pas produit le PDF | Edge did not produce the PDF |

| Check | Result |
|---|---|
| Final runner | PASS on 3cd8e030: 4001 tests in 162 files (the figure of main, unchanged by the task), 100% lines and branches, ledger empty, build OK |
| French left on purpose | locales/fr.ts; texts expected or given by tests and fixtures; interface texts quoted inside English test names and comments (BufferMark, CharacterDetail, CharactersView, FavouriteAddItems, FavouriteMark, ItemsView, SetPanel, i18n, App); game code poti, characters of collectionWall and HistoryPager |
| Citations of the old messages | none in doc/, README.md, llm.md, .github/, release.sh; one in .claude/agents/frontend-test-runner.md, updated |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 25 findings, 25 accepted, 0 new, 0 stale |

Not proved: the search goes by accents and common French words; a French identifier without accent outside that list could escape it. Two messages were not triggered by hand ("not covered at 100%", "Edge did not produce the PDF").

Documents modified: CLAUDE.md, overview.md, game-data-update.md, new-item-type.md, .claude/agents/frontend-test-runner.md. Definition of Done item 3: nothing to change in the user guide.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The front end holds no French comment, test name nor identifier any more, and its two scripts print their messages in English. French stays only as data (locales/fr.ts, test data). Merge commit b7b74569 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
