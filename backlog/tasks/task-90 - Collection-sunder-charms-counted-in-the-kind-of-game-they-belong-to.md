---
id: TASK-90
title: 'Collection: sunder charms counted in the kind of game they belong to'
status: Done
assignee: []
created_date: '2026-12-19T21:17:32Z'
updated_date: '2026-12-19T21:43:43Z'
labels:
  - backend
  - docs
  - game-data
milestone: m-10
dependencies: []
modified_files:
  - backend/crates/d2r-app/src/collection/collection_service/scan_tests.rs
  - backend/crates/d2r-app/src/collection/collection_service/tests.rs
  - backend/crates/d2r-app/src/collection/collection_service/view_tests.rs
  - backend/crates/d2r-app/src/facade/tests.rs
  - backend/crates/d2r-core/donnees/collection/expansion-only.txt
  - backend/crates/d2r-core/donnees/collection/reign-of-the-warlock-only.txt
  - backend/crates/d2r-core/src/collection_catalogue.rs
  - backend/crates/d2r-core/src/collection_catalogue/kind_only_list.rs
  - backend/crates/d2r-core/src/collection_catalogue/tests.rs
  - doc/development/testing.md
  - doc/functional/business-rules.md
  - doc/functional/functional-specification.md
  - doc/functional/images/user-guide/collection-entry.png
  - doc/functional/images/user-guide/collection-start.png
  - doc/functional/images/user-guide/collection.png
  - doc/functional/user-guide.md
  - doc/index.md
  - doc/procedures/collection-kind-only-lists.md
  - doc/procedures/collection-warlock-only-list.md
  - doc/procedures/game-data-update.md
  - doc/procedures/new-game-mode.md
  - doc/technical/api.md
  - doc/technical/architecture.md
  - doc/technical/data-model.md
  - doc/technical/frontend.md
  - doc/technical/rules-implementation.md
  - doc/technical/storage.md
  - doc/technical/ui-design.md
  - frontend/public/user-guide.pdf
  - llm.md
type: bug
ordinal: 98000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by comparing the catalogue of the collection with the Holy Grail tool of Maxroll (2026-12-19): the Reign of the Warlock catalogue counts 415 uniques where Maxroll counts 409, the six more being the original sunder charms (rows 401 to 406 of uniqueitems.txt, grand charms), which the game data marks as no longer dropping.

Rule given by the user (2026-12-19): the original sunder charms belong to the Expansion, so they are kept in the Expansion catalogue and removed from the Reign of the Warlock one; conversely the sunder charms of Reign of the Warlock (the six latent and the six renewed ones, rows 426 to 437) are not in the Expansion catalogue, just like the uniques and set items added with Reign of the Warlock.

Today the Reign of the Warlock catalogue counts the six original ones, and the Expansion catalogue counts the twelve latent and renewed ones (they are not in the list of what only exists in Reign of the Warlock).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Reign of the Warlock catalogue does not hold the six original sunder charms: 409 uniques
- [x] #2 The Expansion catalogue holds the six original sunder charms and none of the twelve latent and renewed ones: 385 uniques
- [x] #3 Set items, runes and runewords of both catalogues are unchanged (135 / 33 / 99 and 127 / 33 / 94)
- [x] #4 A find already recorded for an entry that leaves a catalogue stays in the collection file and is no longer counted
- [x] #5 business-rules.md, rules-implementation.md, functional-specification.md, the procedure collection-kind-only-lists.md and the user guide give the rule and the new counts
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
| 1 | 1 | rust-developer | List `expansion-only.txt` (rows 401 to 406), the twelve latent and renewed charms added to `reign-of-the-warlock-only.txt`; both catalogues built from the catalogue of the tables minus the list of the other kind; `WarlockOnly` renamed `KindOnlyList`; tests, golden files of the collection views, documents, procedure renamed `collection-kind-only-lists.md` | `5117ac56` / `cd35ac20` | GATES OK, 2866 passed, 2 ignored, openapi copies identical, ledgers unchanged | Merged |
| 2 | 2 | orchestrator | User guide (counts, what each game mode counts), three collection screenshots retaken on a copy of the reference saves, PDF, testing.md | in `cd35ac20` | no code change | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-19 | The six original sunder charms count in the Expansion only; the latent and renewed ones in Reign of the Warlock only, like the uniques and set items added with Reign of the Warlock | user |
| 2026-12-19 | Runewords stay one entry each (Maxroll counts one per family of base): no change | user |
| 2026-12-19 | A second list kept by hand (`expansion-only.txt`) rather than a rule read from the ladder-season columns or the base code of the tables | developer's proposal, chosen by the orchestrator |
| 2026-12-19 | A key present in both lists is refused by the tests | developer, accepted by the orchestrator |

| Check | Result |
| --- | --- |
| Tables of the game | twelve charm rows are kept although the Chronicle leaves them out: 401 to 406 (original) and 427, 433 to 437 (renewed); the latent ones (426, 428 to 432) are ordinary rows |
| Counts | Reign of the Warlock 409 / 135 / 33 / 99 (676); Expansion 385 / 127 / 33 / 94 (639) |
| Reference saves | two original charms (Cold Rupture, Flame Rift) no longer counted in Reign of the Warlock: take-over 558 / 676, 49 found before |
| Runewords of Reign of the Warlock checked on the web | Authority, Coven, Void, Vigilance, Ritual: the five of the list |
| groma after the merge | scan created 1 (renamed file, joined to Collection catalogue); lint 29 findings, 29 accepted, 0 new, 0 stale |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The catalogue of each kind of game only counts what exists in it: the six original sunder charms in the Expansion only, their latent and renewed versions in Reign of the Warlock only. Reign of the Warlock counts 409 uniques (676 entries), the Expansion 385 (639). A find already recorded on an entry that left a catalogue stays in the file and is no longer counted. Runner green (GATES OK, 2866 passed). Merge commit into main: cd35ac20. Ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
