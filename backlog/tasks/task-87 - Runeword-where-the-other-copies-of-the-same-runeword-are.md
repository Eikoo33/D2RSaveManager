---
id: TASK-87
title: 'Runeword: where the other copies of the same runeword are'
status: Done
assignee: []
created_date: '2026-12-19T17:12:40Z'
updated_date: '2026-12-19T20:36:43Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-10
dependencies: []
references:
  - collection
  - backend/crates/d2r-app/src/scan/item_search.rs
  - backend/crates/d2r-app/src/scan/read_queries.rs
  - backend/crates/d2r-http/src/router.rs
  - frontend/src/components/UniquePanel.vue
modified_files:
  - CLAUDE.md
  - backend/crates/d2r-app/src/error_messages.rs
  - backend/crates/d2r-app/src/models/items.rs
  - backend/crates/d2r-app/src/models/sets_and_uniques.rs
  - backend/crates/d2r-app/src/scan/item_search.rs
  - backend/crates/d2r-app/src/scan/read_queries.rs
  - backend/crates/d2r-app/tests/golden_api.rs
  - backend/crates/d2r-core/translations/en.json
  - backend/crates/d2r-core/translations/fr.json
  - backend/crates/d2r-http/src/router.rs
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-http/tests/contract_golden.rs
  - backend/crates/d2r-replay/src/index.rs
  - backend/testdata/openapi.yaml
  - backend/xtask/src/compare.rs
  - backend/xtask/src/compare/exhaustive.rs
  - doc/development/development.md
  - doc/development/testing.md
  - doc/functional/business-rules.md
  - doc/functional/functional-specification.md
  - doc/functional/user-guide.md
  - doc/procedures/new-item-quality-or-field.md
  - doc/procedures/new-language.md
  - doc/technical/api.md
  - doc/technical/architecture.md
  - doc/technical/data-model.md
  - doc/technical/frontend-character-sheet.md
  - doc/technical/frontend-item-move.md
  - doc/technical/frontend.md
  - doc/technical/openapi.yaml
  - doc/technical/rules-implementation.md
  - doc/technical/ui-design-character-sheet.md
  - doc/technical/ui-design.md
  - frontend/public/user-guide.pdf
  - frontend/src/api.test.ts
  - frontend/src/api.ts
  - frontend/src/components/CharacterDetail.test.ts
  - frontend/src/components/CharacterDetail.vue
  - frontend/src/components/CopiesPanel.vue
  - frontend/src/components/ItemsView.test.ts
  - frontend/src/components/ItemsView.vue
  - frontend/src/components/RunewordPanel.test.ts
  - frontend/src/components/RunewordPanel.vue
  - frontend/src/components/StashDetail.test.ts
  - frontend/src/components/StashDetail.vue
  - frontend/src/components/UniquePanel.test.ts
  - frontend/src/components/UniquePanel.vue
  - frontend/src/locales/en.ts
  - frontend/src/locales/fr.ts
type: feature
ordinal: 95000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the item lists (Items tab, list of a stash or of a character), the card of a set item or of a unique shows a box that says where the other copies are. Do the same for a runeword: a box in its card that lists where the other copies of the same runeword are, each one opening its owner on the item.

Rule given by the user (2026-12-19): the copies are grouped by the kind of base the runeword was made in. Example: Phoenix can be made in a weapon or in a shield; on the card of a Phoenix shield, only the other Phoenix made in a shield are listed, not those made in a weapon.

Open questions for the user before development:

1. How fine is the kind of base: the family a runeword recipe allows (weapon, body armour, helm, shield), or the exact type of item (sword, polearm, paladin shield)?
2. Does the grouping of the results of the Items tab (key runeword:<name>, which groups the copies of a runeword today) follow the same split by kind of base?
3. Which milestone?
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The card of a runeword shows a box listing the other copies of the same runeword made in the same kind of base, with their owner and place
- [x] #2 A copy made in another kind of base is not listed: a Phoenix shield does not list a Phoenix weapon
- [x] #3 Each line of the box opens its owner on the item, as the boxes of the set items and of the uniques do
- [x] #4 The box is shown in the Items tab, in the item list of a character and in the item list of a stash
- [x] #5 A runeword that has no other copy of its kind of base shows no list of copies, as a unique without other copy does
- [x] #6 The kind of base comes from the game data, never from the name of the item
- [x] #7 business-rules.md, rules-implementation.md, functional-specification.md, api.md, openapi.yaml, data-model.md, frontend.md and the user guide describe the box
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
Branch `feature/runeword-copies`, created from `main` (`f4a9a55b`).

Contract of the two increments:

- `GET /api/runeword?name=<item name>&category=<category key>` answers `{ name, category, categoryLabel, owners }`, `owners` being the same records as those of `GET /api/unique`, in the same order (active owners first, then by normalized owner name); `NOT_FOUND` (404) when no copy matches; `MISSING_PARAMETER` (400) for a missing parameter.
- A copy matches when the item carries a runeword, its normalized name equals the normalized `name` and its category key equals `category` (the category of the base comes from the item type of the game tables: `weap`, `tors`, `helm`, `shld`).
- Grouping key of the Items tab: `runeword:<normalized name>:<category key>`, such as `runeword:spirit:shld`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | Grouping key of the runewords split by the category of the base; query `runeword_info`, DTO `RunewordInfo`, route `GET /api/runeword`, `NotFound::Runeword` with its texts en / fr; `xtask compare --exhaustive` covers the route; 10 new golden files, 16 regenerated (runeword keys only); both `openapi.yaml`; backend documents | `894164ee` / `04606a5e` | GATES OK, 2865 passed, 2 ignored | Merged |
| 1 | 2 | frontend-developer | `api.runeword`, type `RunewordInfo`; `RunewordPanel` and `CopiesPanel` (display shared with `UniquePanel`); shown in the Items tab, the character sheet and the stash sheet; i18n `runeword.copies`, `runeword.only`; front-end documents | `96ace330` / `16539af9` | 99 files, 1714 tests, 100% lines and branches, build OK | Merged |
| 2 | 3 | orchestrator | User guide (two sentences, no new screenshot: no existing one shows a runeword card), PDF, `testing.md` figures, `CLAUDE.md` grouping key | `8d40c9c1` | Merged result: GATES OK, 2865 passed, 2 ignored, openapi copies identical; front end 99 files, 1714 tests, 100% lines and branches, build OK | Done |
| 3 | 4 | orchestrator | Test by the user, then merge into `main`, groma scan and lint, Final Summary | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-19 | The kind of base is one of four families: weapon, body armour, helm, shield (not the exact item type, not the exact base) | user |
| 2026-12-19 | The grouping of the results of the Items tab follows the same split: a Phoenix weapon and a Phoenix shield are two result lines | user |
| 2026-12-19 | Milestone 1.7 | user |
| 2026-12-19 | The box behaves exactly like the box of a unique: same look, the copy of the card listed with the others, same lone-copy case | user |
| 2026-12-19 | The family is the category of the base item, read from the item type of the game tables; the route takes the name and the category rather than an item identifier, so that the box also works on the read-only sheet of a dated backup, as the box of a unique does | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-19 | A runeword that is not found answers `NOT_FOUND`, the code shared by every lookup that finds nothing (character, unique, set), not a code of its own | developer, accepted by the orchestrator |
| 2026-12-19 | `CopiesPanel` holds the display shared by the boxes of a unique and of a runeword; each keeps its own loading | developer, accepted by the orchestrator |
| 2026-12-19 | The title of the box names the family before the count ("Shield · 2 copies"): to be confirmed by the user when testing | developer |

| Check | Result |
| --- | --- |
| Final runners on `8d40c9c1` (same tree as the merge, `backlog/` apart) | Rust: GATES OK, 2865 passed, 2 ignored, openapi copies identical; front end: 99 files, 1714 tests, 100% lines and branches, build OK |
| groma scan after the merge | created 2 (`RunewordPanel.vue`, `CopiesPanel.vue`), refreshed 89, findings 30 |
| groma lint after the merge | 30 findings, 28 accepted, 2 new (routes `unique` / `runeword` / `set` of `router.rs` alike; `load` of `RunewordPanel.vue` and `UniquePanel.vue` alike), 1 stale line (`unique` + `set`); reported to the user, who decides |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The card of a runeword shows a box listing its copies made in the same family of base (weapon, body armour, helm, shield), in the Items tab, the character sheet and the stash sheet, each line opening its owner on the item; the result rows of the Items tab group the copies of a runeword by the same family. Backend: route GET /api/runeword, grouping key runeword:<name>:<category key>. Front end: RunewordPanel, with CopiesPanel shared with the box of a unique. Merge commit into main: 18add85d. Ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
