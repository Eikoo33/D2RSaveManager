---
id: TASK-25
title: Collection tracking (Holy Grail)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-16T19:01:40Z'
updated_date: '2026-12-19T19:19:54Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-10
dependencies: []
modified_files:
  - README.md
  - backend/.cargo/mutants.toml
  - backend/.gitattributes
  - backend/crates/d2r-app/src/collection.rs
  - backend/crates/d2r-app/src/collection/collection_service.rs
  - backend/crates/d2r-app/src/collection/collection_service/rune_tests.rs
  - backend/crates/d2r-app/src/collection/collection_service/scan_tests.rs
  - backend/crates/d2r-app/src/collection/collection_service/tests.rs
  - backend/crates/d2r-app/src/collection/collection_service/view_tests.rs
  - backend/crates/d2r-app/src/collection/collection_store.rs
  - backend/crates/d2r-app/src/collection/collection_view.rs
  - backend/crates/d2r-app/src/collection/mode_collection.rs
  - backend/crates/d2r-app/src/collection/rune_counts.rs
  - backend/crates/d2r-app/src/error_messages.rs
  - backend/crates/d2r-app/src/error_messages/collection.rs
  - backend/crates/d2r-app/src/export/inventory.rs
  - backend/crates/d2r-app/src/facade.rs
  - backend/crates/d2r-app/src/facade/tests.rs
  - backend/crates/d2r-app/src/favourites/favourite_items.rs
  - backend/crates/d2r-app/src/inbound.rs
  - backend/crates/d2r-app/src/inbound/collection_commands.rs
  - backend/crates/d2r-app/src/lib.rs
  - backend/crates/d2r-app/src/logs/log_line.rs
  - backend/crates/d2r-app/src/models.rs
  - backend/crates/d2r-app/src/models/collection.rs
  - backend/crates/d2r-app/src/scan/read_queries.rs
  - backend/crates/d2r-app/src/scan/snapshot.rs
  - backend/crates/d2r-app/src/scan/stash_scan.rs
  - backend/crates/d2r-app/src/testing.rs
  - backend/crates/d2r-app/src/testing/collection_store.rs
  - backend/crates/d2r-core/donnees/collection/reign-of-the-warlock-only.txt
  - backend/crates/d2r-core/donnees/strings/monsters.json
  - backend/crates/d2r-core/donnees/strings/npcs.json
  - backend/crates/d2r-core/donnees/strings/objects.json
  - backend/crates/d2r-core/src/chronicle_sources.rs
  - backend/crates/d2r-core/src/codec_tables.rs
  - backend/crates/d2r-core/src/collection_catalogue.rs
  - backend/crates/d2r-core/src/collection_catalogue/tests.rs
  - backend/crates/d2r-core/src/collection_catalogue/warlock_only.rs
  - backend/crates/d2r-core/src/describe/described_item.rs
  - backend/crates/d2r-core/src/lib.rs
  - backend/crates/d2r-core/src/move_buffer.rs
  - backend/crates/d2r-core/src/placement/occupancy.rs
  - backend/crates/d2r-core/src/rune_upgrades.rs
  - backend/crates/d2r-core/src/runewords.rs
  - backend/crates/d2r-core/src/string_table.rs
  - backend/crates/d2r-core/src/uniques_and_sets.rs
  - backend/crates/d2r-core/translations/en.json
  - backend/crates/d2r-core/translations/fr.json
  - backend/crates/d2r-http/src/api_error.rs
  - backend/crates/d2r-http/src/fakes.rs
  - backend/crates/d2r-http/src/fakes/collection_commands.rs
  - backend/crates/d2r-http/src/router.rs
  - backend/crates/d2r-http/src/router/collection.rs
  - backend/crates/d2r-http/src/router/collection/tests.rs
  - backend/crates/d2r-http/src/router/settings_update.rs
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-http/src/views/state.rs
  - backend/crates/d2r-http/tests/contract_golden.rs
  - backend/crates/d2r-infra/src/json_collection_store.rs
  - backend/crates/d2r-infra/src/lib.rs
  - backend/crates/d2r-infra/src/versioned_json.rs
  - backend/crates/d2r-replay/src/index.rs
  - backend/crates/d2r-save/src/chronicle.rs
  - backend/crates/d2r-save/src/error.rs
  - backend/crates/d2r-save/src/lib.rs
  - backend/crates/d2r-save/src/stash.rs
  - backend/crates/d2r-save/tests/reference_saves.rs
  - backend/crates/d2r-server/src/services.rs
  - backend/crates/d2r-server/tests/golden_replay.rs
  - backend/testdata/golden/README.md
  - backend/testdata/golden/describe/fr/Ilda.d2s.json
  - backend/testdata/golden/describe/fr/Lydia.d2s.json
  - backend/testdata/golden/describe/fr/ModernSharedStashSoftCoreV2.d2i.json
  - backend/testdata/golden/describe/fr/MuleItemIII.d2s.json
  - backend/testdata/golden/describe/fr/MuleItemV.d2s.json
  - backend/testdata/golden/describe/fr/MuleItemVI.d2s.json
  - backend/testdata/golden/describe/fr/TotoI.d2s.json
  - backend/testdata/golden/describe/fr/Valhara.d2s.json
  - backend/testdata/openapi.yaml
  - backend/xtask/src/compare.rs
  - doc/development/development.md
  - doc/development/testing.md
  - doc/functional/business-rules.md
  - doc/functional/functional-specification.md
  - doc/functional/user-guide.md
  - doc/index.md
  - doc/procedures/collection-warlock-only-list.md
  - doc/procedures/game-data-update.md
  - doc/procedures/new-game-mode.md
  - doc/procedures/new-item-location.md
  - doc/procedures/new-item-quality-or-field.md
  - doc/procedures/new-item-type.md
  - doc/procedures/new-language.md
  - doc/technical/api.md
  - doc/technical/architecture.md
  - doc/technical/configuration.md
  - doc/technical/data-model.md
  - doc/technical/frontend.md
  - doc/technical/openapi.yaml
  - doc/technical/overview.md
  - doc/technical/rules-implementation.md
  - doc/technical/storage.md
  - doc/technical/ui-design.md
  - frontend/public/user-guide.pdf
  - frontend/src/App.test.ts
  - frontend/src/App.vue
  - frontend/src/api.test.ts
  - frontend/src/api.ts
  - frontend/src/collapsedGroups.test.ts
  - frontend/src/collapsedGroups.ts
  - frontend/src/collection.test.ts
  - frontend/src/collection.ts
  - frontend/src/collectionChart.test.ts
  - frontend/src/collectionChart.ts
  - frontend/src/collectionWall.test.ts
  - frontend/src/collectionWall.ts
  - frontend/src/components/CharacterDetail.vue
  - frontend/src/components/CollectionBar.vue
  - frontend/src/components/CollectionEntryDetail.test.ts
  - frontend/src/components/CollectionEntryDetail.vue
  - frontend/src/components/CollectionProgressChart.test.ts
  - frontend/src/components/CollectionProgressChart.vue
  - frontend/src/components/CollectionStart.test.ts
  - frontend/src/components/CollectionStart.vue
  - frontend/src/components/CollectionStats.test.ts
  - frontend/src/components/CollectionStats.vue
  - frontend/src/components/CollectionTile.test.ts
  - frontend/src/components/CollectionTile.vue
  - frontend/src/components/CollectionView.test.ts
  - frontend/src/components/CollectionView.vue
  - frontend/src/components/CollectionWall.test.ts
  - frontend/src/components/CollectionWall.vue
  - frontend/src/components/EquipmentDoll.vue
  - frontend/src/components/FavouritesView.vue
  - frontend/src/components/ItemGrid.test.ts
  - frontend/src/components/ItemGrid.vue
  - frontend/src/components/ItemSearchPicker.vue
  - frontend/src/components/ItemTile.vue
  - frontend/src/components/ItemTooltip.test.ts
  - frontend/src/components/ItemTooltip.vue
  - frontend/src/components/ItemTypeIcon.vue
  - frontend/src/components/ItemsView.vue
  - frontend/src/components/StashDetail.vue
  - frontend/src/i18n.test.ts
  - frontend/src/i18n.ts
  - frontend/src/locales/en.ts
  - frontend/src/locales/fr.ts
  - frontend/src/main.test.ts
  - frontend/src/store.test.ts
  - frontend/src/store.ts
  - frontend/src/style.css
  - llm.md
type: feature
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Show the uniques, set items, runes and runewords found and missing, with a percentage of the collection (the 'Holy Grail' of the players). Decisions taken with the user on 2026-12-18, before any development: see the notes. Not started; no milestone chosen yet. First step when it starts: a spike that checks whether the shared stash of the recent saves (version 105) holds a Chronicle of the finds kept by the game, as another tool (D2R Arcane Tracker) says, and what it gives (item, date, character).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Collection tab in the header shows the collection of the game mode shown; each of the four game modes has its own collection
- [x] #2 At the first opening of a mode without a collection, the user chooses a new collection or the take-over of what exists
- [x] #3 The take-over records the finds of the game's Chronicle with their date and source, then the items seen by the scan (current saves, shared stashes, archive folders) as found before, dated the take-over, without carrier
- [x] #4 After each scan, an item of the catalogue seen for the first time is recorded with its date and where it was seen; a find stays counted when the item is gone
- [x] #5 The wall shows the 4 categories and their sub-groups, found items in colour, missing ones greyed, with a filter missing / found
- [x] #6 The statistics give the global percentage, one per category and per sub-group, the last finds and the progress over time
- [x] #7 The tab carries a badge with the number of new finds, cleared when the tab is consulted
- [x] #8 The source of a find given by the Chronicle (monster or object) is shown by its game name
- [x] #9 The collection files of the data folder are documented in storage.md and the events of the collection are logged under their own category
- [x] #10 No save is written: the collection only reads the saves
- [x] #11 A click on a found entry of the wall lists where its copies are today (character or stash, location), each line opening the sheet on the item; an entry found but no longer owned carries a discreet mark and can be filtered
- [x] #12 The catalogue leaves out the uniques that are quest items and counts 415 uniques, 135 set items, 33 runes and 99 runewords in Reign of the Warlock, 397, 127, 33 and 94 in the Expansion (user decision of 2026-12-19, replacing the 421 uniques of the first criterion)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Branch `feature/collection`, created from `main` (36ff8c71). Plan approved by the user on 2026-12-19.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | `d2r-save`: reading of the Chronicle tab of a shared stash (20-byte header, three blocks of 10-byte records: identifier, source, date in minutes), given by `read_d2i` in the tab; checked on the two reference stashes of Reign of the Warlock (126 / 363 / 20 finds, and the empty hardcore one) | 8c84c984 / 52b8e339 | green: `cargo xtask verify --without-mutants`, GATES OK, 2711 tests | Done |
| 1 | 2 | rust-developer | `d2r-core`: catalogue of the collection built from the embedded tables: 421 uniques (the `disableChronicle` ones left out, except the 12 unique charms), 135 set items, 33 runes, the runewords; 4 categories and their sub-groups (uniques: weapons, armour, jewellery and charms, then item type; set items: one per set); one key per entry (`unique:<id>`, `set:<id>`, `rune:<code>`, `runeword:<name>`) | 144b8145 / 4096da4e | green: `cargo xtask verify --without-mutants`, GATES OK, 2717 tests | Done |
| 1 | 3 | rust-developer | `d2r-core`: game string tables `monsters.json`, `npcs.json`, `objects.json` embedded (source and licence in `game-data-update.md` and the README); name of the source of a find from its string identifier, in a given language | 5890f122 / d9892ea2 | green: `cargo xtask verify --without-mutants`, GATES OK | Done |
| 1 | 4 | frontend-developer | Tab `Collection` in the header (empty view), its i18n keys en / fr, kept in `localStorage` like the others | 30d30314 / dea9eb08 | green: `npm run test:coverage` (1578 tests, gate without gap) and `npm run build` | Done |
| 2 | 16 | rust-developer | `d2r-core`: hand-kept list, in an embedded text file next to the game tables, of what only exists in Reign of the Warlock (uniques, set items, runewords), proposed to the user before it is merged; one catalogue per kind of game, the Expansion one without these entries; the runes of a runeword in its entry, for its image; procedure to keep the list after a game patch | 04b0f841, a50b8b36 / 3ffb50b8 | green: `cargo xtask verify --without-mutants`, GATES OK, 2742 tests | Done |
| 2 | 5 | rust-developer | `d2r-app` `collection/`: the collection of a game mode (finds: key, date of the first time, origin Chronicle / scan / found before, source, novelty; no carrier), the port `collection_store` and its hand-written fake | 885b7fb1 / 72eaf2c0 | green: `cargo xtask verify --without-mutants`, GATES OK, 2745 tests | Done |
| 3 | 6 | rust-developer | `d2r-infra`: JSON store of the collections, one file per game mode in the data folder, format in `storage.md`; an unreadable file is logged and never overwritten | aacd0e60, 1c1f28ba / c64f1d26 | green: `cargo xtask verify --without-mutants`, GATES OK, 2755 tests | Done |
| 3 | 7 | rust-developer | `d2r-app`: start of a collection: new from scratch, or take-over of what exists (Chronicle of the shared stash of the mode with date and source, then the items of the snapshot: current saves, shared stashes, archive folders, status found before, date of the take-over, no carrier); logs `collection` | 86a0d543 / be1efdcb | green: `cargo xtask verify --without-mutants`, GATES OK, 2775 tests | Done |
| 3 | 8 | rust-developer | `d2r-app`: step after each scan: every item of the catalogue seen for the first time in the started collection of the mode shown is recorded with the date of the scan and no carrier; in Reign of the Warlock the Chronicle of the shared stash is read again at each scan and stays the reference for what it holds (its date and its source); a find is never removed; count of novelties and its reset; logs | db7dc2d7 / 341841b9 | green: `cargo xtask verify --without-mutants`, GATES OK, 2803 tests | Done |
| 4 | 9 | rust-developer | `d2r-app`: read model of the Collection tab: wall (categories, sub-groups, entries with name, image key, missing, found and owned, or found and no longer owned; the copies owned today from the last scan (owner, location, item id to open its sheet), date, origin, source; the runes of a runeword for its image), percentages (global, category, sub-group), last finds, progress over time | ca67d043, a9a2e3f0 / a25e00c3 | green: `cargo xtask verify --without-mutants`, GATES OK | Done |
| 5 | 10 | rust-developer | `d2r-http` and `d2r-server`: routes `GET /api/collection`, `POST /api/collection/start`, `POST /api/collection/seen`, count of novelties in the status; assembly in the facade; golden files, `openapi.yaml`, `api.md`, `data-model.md` | 4aeacd4a / aadf38c8 | green: `cargo xtask verify --without-mutants`, GATES OK, 2828 tests | Done |
| 6 | 11 | frontend-developer | `api.ts` types and client, state of the collection, badge of the novelties on the tab, cleared when the tab is consulted | 4799d3a4 / 28145609 | green: `npm run test:coverage` (1613 tests, gate without gap) and `npm run build` | Done |
| 6 | 12 | frontend-developer | First opening: choice between a new collection and the take-over of what exists | e3d41d72 / b908b22a | green: `npm run test:coverage` (1629 tests, gate without gap) and `npm run build` | Done |
| 7 | 13 | frontend-developer | Wall of item images by category and sub-group: found in colour, missing greyed, found but no longer owned in colour with a discreet mark, filter missing / found / no longer owned; a click on a found entry opens a detail panel that lists where its copies are today, each line opening the sheet of the character or stash on the item; a runeword shown by its runes side by side; detail of a find (date, source, found before) | 6b8fe402 / 31b69eeb | green: `npm run test:coverage` (1650 tests in the worktree, 1691 on the merged result, gate without gap) and `npm run build` | Done |
| 7 | 14 | frontend-developer | Statistics: global percentage, per category and per sub-group, last finds, progress over time | a99fe2d0 / a4a4a098 | green: `npm run test:coverage` (1638 tests in the worktree, 1654 on the merged result, gate without gap) and `npm run build` | Done |
| 8 | 15 | orchestrator | Documentation: `functional-specification.md`, `business-rules.md`, `rules-implementation.md`, `frontend.md`, `ui-design.md`, `architecture.md`, `configuration.md` (logs), `testing.md`, procedures for game changes, `llm.md`; user guide, screenshots, PDF | | | Done |
| 8 | 17 | rust-developer | Last finds of the view without the found-before finds (user decision) | 4e5e87a6 / 532f5737 | green: `cargo xtask verify --without-mutants` GATES OK (2829 tests, golden replay run) | Done |
| 8 | 18 | frontend-developer | Two unused CSS rules of CollectionView.vue removed (.to-find, .found; approved by the user); refusal of an already started collection shown in a toast | 6a8a418d / dfff836d | green: `npm run test:coverage` (1691 tests, gate without gap) and `npm run build` | Done |
| 8 | 19 | frontend-developer | Name of a rune in orange, as in the game, everywhere in the application (user decision) | 27181808 / ab5b26b7 | green: `npm run test:coverage` (1693 tests, gate without gap) and `npm run build` | Done |
| 9 | 20 | frontend-developer | Detail of a found entry: copies socketed in the same item on one line, followed by ×n (user decision) | 8bd4d0f4 / 4201c459 | green: `npm run test:coverage` (1697 tests, gate without gap) and `npm run build` | Done |
| 9 | 21 | frontend-developer | Wall: the count of each heading follows the filter (missing / total under the Missing filter; user request) | cf54af8d / cec758a0, repaired by 90be2c99 | green: `npm run test:coverage` (1696 tests in the worktree; merged result red at cec758a0, green at 90be2c99 with 1700 tests) and `npm run build` | Done |
| 10 | 22 | rust-developer | Quest items left out of the catalogue of the collection, from the game tables (user decision) | c878b7ac / 5bc2a53d | green: `cargo xtask verify --without-mutants` GATES OK (2831 tests, golden replay run) | Done |
| 11 | 23 | rust-developer | Wall tree: weapons grouped by type like the armour, then a sub-group per tier (normal, exceptional, elite) in each type of weapon and armour; labels Armour (was Defensive equipment) and Body armour (was Armour) (user decision); after increment 22 | cc017529 / 141c9583 | green: `cargo xtask verify --without-mutants` GATES OK (2833 tests, golden replay run) | Done |
| 12 | 24 | rust-developer | A rune made in the cube is not a find: a rune that appears between two scans while the rune just below loses what the cube recipe takes is not recorded (user decision); after increment 23 | b384a820 / 4f560c81 | green: `cargo xtask verify --without-mutants` GATES OK (2857 tests, golden replay run, no golden file changed) | Done |
| 12 | 25 | frontend-developer | Wall: fourth indent, the tier headings and their tiles one step under their type (user decision) | 7dfd15a3 / 19cff5e2 | green: `npm run test:coverage` (1701 tests, gate without gap) and `npm run build` | Done |
| 13 | 26 | rust-developer | Wall tree: class items of the armour (circlets, barbarian helms, druid pelts, necromancer heads, paladin shields, warlock grimoires) in their own groups, by the UI category of the game, as the class weapons (user decision); after increment 24 | 31c7396c / 84ca53a6 | Rust runner green: GATES OK, 2858 tests, 2 ignored; golden collection-taken-over en / fr (same 682 entries, same totals) | Done |
| 13 | 27 | rust-developer | Category of the body armour named Armures de corps everywhere in the application (filters, item cards, wall), the label of the wall alone removed (user decision); with increment 26 | 40917a74 / 3f513dbe | Rust runner green on the whole branch: GATES OK, 2859 tests, 2 ignored; 43 golden files, label only (script: 113 replacements, no other difference) | Done |
| 13 | 28 | frontend-developer | Wall: buttons to unfold everything and to fold everything (user request) | 0637e891 / e7a1ebcb | Front runner green: worktree 1702 tests, merged result 1703 tests in 98 files, 100% coverage, build OK | Done |
| 14 | 29 | frontend-developer | Wall: expand all and collapse all as two discreet icon buttons (double chevrons, text as tooltip), same place (user decision) | 8b06d1e0 / e26ef674 | Front runner green: worktree 1703 tests (two passes), merged result 1704 tests in 98 files, 100% coverage, build OK | Done |
| 14 | 30 | frontend-developer | Grids: ordinary border for the cell of a rune, only its name stays orange (user decision) | ad55b500 / e1b8e133 | Front runner green: 1704 tests in 98 files, 100% coverage, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The collection counts the uniques, the set items, the runes and the runewords. An ethereal variant (each unique counted normal and ethereal) is kept as an idea for later, not in the first version | user |
| 2026-12-18 | An item found one day stays counted after it is sold, lost or destroyed: the application remembers each item seen, with the date of the first time | user |
| 2026-12-18 | Softcore and hardcore are two separate collections | user |
| 2026-12-18 | At the first start with the feature (first install or update), the user chooses: a new collection from scratch, or a scan of what exists. The scan of what exists reads the Chronicle of the game with everything it gives (date, who…), then scans every character to complete, those items getting a special status ('found before' or similar) | user |
| 2026-12-18 | A new tab 'Collection' in the header | user |
| 2026-12-18 | A wall of item images grouped by category: found in colour, missing greyed, with a filter missing / found | user |
| 2026-12-18 | Statistics: global percentage and per category, last finds, progress over time | user |
| 2026-12-18 | A new find shows a small badge on the Collection tab with the number of novelties; the number is cleared when the tab is consulted | user |
| 2026-12-18 | Seen elsewhere (D2R Arcane Tracker, TheHolyGrail, d2-holy-grail, Maxroll): totals differ between tools (502 or 506 uniques and set items; 381 + 127 + 33 runes + 93 runewords = 634 in Arcane Tracker); our list comes from the embedded game tables | orchestrator |
| 2026-12-18 | Still open: the milestone, the exact categories of the wall, what 'who' and the date are when the Chronicle does not give them, the old dated backups (not asked for) | orchestrator |

| 2026-12-18 | Study of the Chronicle (read-only, on the reference shared stash and on the user's): the tab of type 2 of a version 105 shared stash holds it. Body after the 64-byte tab header: 24 bytes of header (magic c0 ed ea c0, a 16-bit version 1, three 16-bit counts: 126, 363 and 20 in the user's file), then records of 10 bytes: a 16-bit value of unknown meaning (0 for every runeword; 3021, 3062, 3060… elsewhere, not found in the embedded string tables: perhaps the source of the drop), a 32-bit date in minutes since 1970 (2026-02-12 to 2026-11-18 in the user's file), a 32-bit identifier | orchestrator |
| 2026-12-18 | Identifiers of the Chronicle: the first block matches the column *ID of setitems.txt (125 of 126), the second the column *ID of uniqueitems.txt (362 of 363), the third the string identifier of a runeword name (Insight 20568, Spirit 20635, Coven 27650…). One record sits one place off at each boundary and 6 empty records end the tab: the exact bounds of the blocks are to settle when reading it for real. No rune, no character name. The column disableChronicle of both tables (5 set items, 24 uniques) marks what the game leaves out of its own Chronicle | orchestrator |
| 2026-12-18 | Consequence: the take-over of what exists can give a date to each set item, unique and runeword of the Chronicle, but not who found it; the runes and the 'who' can only come from the scan of the characters. Today read_d2i (d2r-save stash.rs) skips this tab (TabKind::Chronicle, no item list) | orchestrator |

| 2026-12-18 | Study of the Chronicle, second pass: it corrects the layout noted before. Body of the tab of type 2, after its 64-byte header: 20 bytes (magic c0 ed ea c0, 16-bit version 1, three 16-bit counts: set items, uniques, runewords, then zeros), then one record of 10 bytes per find, in three blocks in that order: a 32-bit identifier, a 16-bit source, a 32-bit date in minutes since 1970-01-01. With this layout every record of the reference stash matches: 126 of 126 set items (column *ID of setitems.txt), 363 of 363 uniques (column *ID of uniqueitems.txt), 20 of 20 runewords (identifier of the string RunewordNN of item-runes.json, the one a save already holds); the 6 remaining records and the last 4 bytes are zero | orchestrator |
| 2026-12-18 | The source of a find is the identifier of a game string: the name of the monster that dropped it (monsters.json: Andariel 3021 for 81 finds, Mephisto 3062 for 77, Diablo 3060, Duriel 3054, Baal 22447; npcs.json: Nihlathak 22483) or of the object opened (objects.json: Chest 3261); 137 of the 137 values of the file are found there. It is 0 for every runeword. These three string tables (monsters.json, npcs.json, objects.json of the game) are not embedded today: showing the source means adding them (same origin and licence as the tables already embedded, see game-data-update.md) | orchestrator |
| 2026-12-18 | The game's exclusions hold in the file: none of the 5 set items and 24 uniques marked disableChronicle appears in it; without them the game counts 135 set items and 409 uniques. No rune, no character name, no record of an ethereal version, one record per item (first find only). The hardcore stash is absent from the user's machine: its Chronicle is expected in its own file, not verified. Only one file was available: the reference stash and the user's hold the same Chronicle | orchestrator |

| 2026-12-18 | Study of the Chronicle, third pass, on the hardcore stash the user created (ModernSharedStashHardCoreV2.d2i, now a reference save). The hardcore stash of Reign of the Warlock has its own Chronicle, empty: softcore and hardcore are separate, as the collection expects. Its tab of type 2 is 148 bytes: the 64-byte tab header, the 20-byte header of the Chronicle with its three counts at 0, no record, then a trailer of 64 bytes. This corrects the end of the layout noted before: the softcore Chronicle does not end with 6 empty records and 4 bytes, but with the same trailer of 64 bytes (20 + 509 records of 10 bytes + 64 = 5174 bytes). The trailer is all zeros in the softcore stash and holds values in the new hardcore one (82 35 24 f2, then 1f ff 00 00, three times ff ff 00 00, zeros, then 28 bytes ff): meaning unknown, to study if the collection needs it | orchestrator |
| 2026-12-18 | The shared stashes named SharedStash…V2.d2i (Expansion, three tabs) hold no Chronicle, and Classic has no shared stash: the Chronicle only exists for Reign of the Warlock, so the take-over of what exists can only date the finds of that kind of game (see TASK-76 for the modes) | orchestrator |

| 2026-12-19 | Milestone 1.7 | user |
| 2026-12-19 | One collection per game mode: the kind of game (Expansion, Reign of the Warlock) and softcore or hardcore, four collections; this replaces the two collections (softcore, hardcore) of 2026-12-18 | user |
| 2026-12-19 | Of the 29 items the game leaves out of its Chronicle (disableChronicle), the collection counts the 6 unique charms (Cold Rupture, Flame Rift, Crack of the Heavens, Rotting Fissure, Bone Break, Black Cleft) and their 6 Crafted versions; the 10 uniques without a base item, Azurewrath, Constricting Ring and the 5 items of the set Warlord's Glory stay out: 135 set items and 421 uniques | user |
| 2026-12-19 | The source of a find given by the Chronicle (monster or object) is shown from the first version: the game string tables monsters.json, npcs.json and objects.json are embedded | user |
| 2026-12-19 | In the take-over of what exists, an item found only by the scan of the characters gets the status 'found before', the date of the take-over, and no carrier | user |
| 2026-12-19 | The take-over of what exists reads what the scan already sees: current saves, shared stashes and archive folders; the dated backups are not read | user |
| 2026-12-19 | The wall has 4 categories: Uniques (sub-groups weapons, armour, jewellery and charms, then by item type), Set items (one sub-group per set), Runes, Runewords, with a percentage per category and per sub-group | user |

| 2026-12-19 | Plan of 15 increments in 8 waves approved | user |
| 2026-12-19 | No carrier is ever kept for a find. In Reign of the Warlock the Chronicle of the game stays the reference at every scan for what it holds (uniques, set items, runewords: its date and its source); everything else (the Expansion, the runes, the unique charms) only gets a date. Orchestrator's reading of the answer 'on RotW always take the Chronicle as reference, otherwise nothing, only the date', to confirm with the user before increment 8 | user |
| 2026-12-19 | The catalogue is specific to each kind of game when the game tables tell what only exists in Reign of the Warlock; the developer of increment 2 checks it first and the question comes back to the user otherwise | user |

| 2026-12-19 | Correction of the study of 2026-12-18: the Chronicle tab of the softcore reference stash is 5238 bytes (64 + 20 + 509 records of 10 bytes + 64); 5174 was its content without the 64-byte tab header. Confirmed by the test on the reference stashes (increment 1) | developer |
| 2026-12-19 | A Chronicle that cannot be read leaves its error in the tab (StashTab.error) and the reading of the stash goes on; the scan does not show this error yet: to decide in the increment of the take-over | developer |

| 2026-12-19 | The game tables do not tell what only exists in Reign of the Warlock (version is 100 everywhere, nothing marks the last sets nor the recent runewords): increment 2 builds a single catalogue. The user asks for a hand-kept list in an editable file: where the file lives and its content are to settle, then a new increment | user |
| 2026-12-19 | The unusual rows of the 421 uniques stay, as in the game: the 8 Rainbow Facet entries, the 6 PreCrafted charms, the 6 uniques on a Colossal Jewel and Hellwarden's Will | user |
| 2026-12-19 | The 99 runewords of the catalogue are the rows of runes.txt the game makes (complete filled); the 82 others are left out | developer |
| 2026-12-19 | Key of a runeword in the catalogue: runeword: followed by its normalized English name, stable whatever the language; the entry also carries the identifier of its name string, by which the Chronicle names it | developer, accepted by the orchestrator |
| 2026-12-19 | The 12 unique charms are kept by a rule on the data (a row marked disableChronicle is left out unless its base is a charm), pinned by a test on the excluded identifiers | developer, accepted by the orchestrator |
| 2026-12-19 | The tab bar of the header is built from the list TABS instead of hand-written buttons, same rendering | developer, reported to the user |

| 2026-12-19 | The list of what only exists in Reign of the Warlock is kept by hand in a text file of the repository, embedded in the binary next to the game tables; the collections of the Expansion do not count these entries (new increment 16) | user |
| 2026-12-19 | In the wall, a runeword is shown by the images of its runes side by side, in order, with its name below | user |

| 2026-12-19 | Confirmed: no carrier is ever kept for a find; in Reign of the Warlock the Chronicle stays the reference at every scan for what it holds, everything else only gets a date | user |

| 2026-12-19 | List of what only exists in Reign of the Warlock, validated: the uniques 408 to 419 (Ars Al'Diabolos, Ars Tor'Baalos, Ars Dul'Mephistos, Measured Wrath, Dreadfang, Wraithstep, Bloodpact Shard, Sling, Opalvein, Entropy Locket, Gheed's Wager, Hellwarden's Will), the sets Bane's Garments (132 to 134) and Horazon's Splendor (135 to 139), the runewords Authority, Void, Coven, Vigilance and Ritual | user |
| 2026-12-19 | The 6 uniques on a Colossal Jewel (420 to 425: Defender's Bile, Guardian's Thunder, Protector's Frost, Defender's Fire, Protector's Stone, Guardian's Light) also only exist in Reign of the Warlock; the 6 Latent and the 6 Renewed charms exist in both kinds of game. The Expansion catalogue: 403 uniques, 127 set items, 33 runes, 94 runewords | user |
| 2026-12-19 | Images are regular screenshots sent to the user during the feature, kept in C:\Users\Public\d2r-collection-shots; every green increment is merged into feature/collection as it comes, so that the user can build and test | user |
| 2026-12-19 | Dates of a find are UTC timestamps in milliseconds (Timestamp of d2r-app), the Chronicle minutes being UTC too; the first date recorded for a key stays, a Chronicle find is never replaced | developer, accepted by the orchestrator |

| 2026-12-19 | A click on a found entry of the wall opens a detail panel: the date and the source of the find, then every copy owned according to the last scan (character or stash, location); a click on a line opens the sheet of the character or stash on that item, as in the Items tab. This is read from the scan, not kept in the collection: no carrier is stored | user |
| 2026-12-19 | The wall shows three states: missing (greyed), found and owned (colour), found but no longer owned (colour with a discreet mark, the detail saying no copy is left); the filter gets the choice no longer owned | user |
| 2026-12-19 | The fake of the collection store is left out of the mutations in backend/.cargo/mutants.toml, like the other fakes of testing/ | developer, accepted by the orchestrator |

| 2026-12-19 | Given to increment 7, to confirm with the user: every item the scan knows counts for the collection wherever it is (equipped, inventory, stash, cube, belt, mercenary, shared stash tabs with the materials tab), items socketed in another item included (a unique jewel or a rune in a socket); a dead hardcore character and a mule count like any other | orchestrator |
| 2026-12-19 | Given to increment 7: a Chronicle that cannot be read is logged and the take-over goes on with the scan alone; a start is refused when the collection is already started or its file unreadable | orchestrator |

| 2026-12-19 | The collections are kept in a folder collection/ of the data folder, one compact JSON file per game mode (rotw.json, rotw-hardcore.json, expansion.json, expansion-hardcore.json), written like the other files of the data folder; a key written twice makes the file unreadable | developer, accepted by the orchestrator |
| 2026-12-19 | The log category collection is added; it changes the list of categories of GET /api/logs, so four golden files gain one line | orchestrator |

| 2026-12-19 | The collection started is that of the mode shown; starting one already started is refused (COLLECTION_ALREADY_STARTED, 409), as is one whose file is unreadable; one lock protects every change of a collection | developer, accepted by the orchestrator |
| 2026-12-19 | Take-over of the reference saves, Reign of the Warlock softcore: 509 finds from the Chronicle (126 set items, 363 uniques, 20 runewords) and 51 found before (33 runes, 6 runewords, 2 set items, 10 uniques), 560 in all | developer |

| 2026-12-19 | Confirmed: every item the scan knows counts for the collection, items socketed in another item included | user |
| 2026-12-19 | After a scan, only the collection of the mode shown is updated, for now; updating every started collection needs a rework of the walk of the scan and of the snapshot: Backlog task TASK-84, created on main | user |
| 2026-12-19 | A scan find is dated the end of its scan (Snapshot.scanned_at). The collections are kept in memory after their first read (KnownCollections): the file is read once per mode and per run, written only when something changes; an unreadable file is read again only at the next start of the application | developer, accepted by the orchestrator |
| 2026-12-19 | An unreadable Chronicle is logged at DEBUG after a scan (WARN at the take-over), so that the line does not repeat at every scan | developer, accepted by the orchestrator |

| 2026-12-19 | The game has no translated name for the item types: the unique armour is grouped by the existing categories (helms, body armours, shields, gloves, boots, belts), the jewellery by amulets, rings, charms, jewels, and the unique weapons by the tier of their base: normal, exceptional, elite. This replaces the sub-groups by item type of 2026-12-18 | user |
| 2026-12-19 | In French the family of the defensive uniques is labelled 'Équipement défensif' | user |
| 2026-12-19 | Read model of the tab: one answer with the state (not started, started, unreadable), the four categories and their groups, each entry with its state (missing, owned, no longer owned), its find and its copies owned; dates in milliseconds, percentages computed by the interface; 240 KB of JSON for the reference saves after a take-over | developer, accepted by the orchestrator |

| 2026-12-19 | Unique weapons by tier: 75 normal, 78 exceptional, 64 elite in Reign of the Warlock (62 elite in the Expansion); the tier comes from ItemBase.tier, already read from weapons.txt | developer |
| 2026-12-19 | Contract given to increments 10 and 11, run in parallel: GET /api/collection answers the CollectionView of the mode shown; POST /api/collection/start takes a choice new or takeOver; POST /api/collection/seen clears the novelties; the status carries collectionNovelties | orchestrator |

| 2026-12-19 | The golden replay runs on a stopped clock (2026-12-01), given to the services through services_at, so that the take-over gives the same dates at every run | developer, accepted by the orchestrator |
| 2026-12-19 | After a scan, only the first failed write of a streak is logged as an error, the next ones at debug until a write succeeds | orchestrator |
| 2026-12-19 | Consulting the Collection tab clears the novelties, those that arrive while the tab is shown included; a refused clearing shows no message, the badge stays and the next consultation tries again | developer, accepted by the orchestrator |
| 2026-12-19 | Increments 12, 13 and 14 run in parallel, each in its own components (CollectionStart, CollectionWall and CollectionEntryDetail, CollectionStats) | orchestrator |

| 2026-12-19 | Merged result checked at 43363f1b: cargo xtask verify --without-mutants GATES OK (2828 tests), npm run test:coverage (1613 tests) and npm run build green | orchestrator |
| 2026-12-19 | Start screen: two framed buttons with their explanation (the take-over one depends on the kind of game), a confirmation that names the mode and says a started collection cannot be reset, a success toast; texts written by the developer, to be validated by the user on the screenshot | developer |
| 2026-12-19 | To do before the end: a visible error when the collection was already started from another window; two CSS rules of CollectionView.vue left unused (.to-find, .card > p), candidates for removal to show to the user | orchestrator |

| 2026-12-19 | Statistics: three panels (summary with a bar per category, last finds, progress chart); step chart on a real time scale, full height = total of the catalogue; completion in the success green #9fd49a; absolute dates in the last finds; new format formatDay | developer |
| 2026-12-19 | Merge of increment 14: conflicts with the start screen resolved keeping both sides; statistics section of ui-design.md numbered 7.11; import of formatNumber removed from CollectionView.vue (no longer used) | orchestrator |
| 2026-12-19 | Merged result checked at a4a4a098: npm run test:coverage (93 files, 1654 tests, gate without gap) and npm run build green | orchestrator |
| 2026-12-19 | Open: no caption for the jump of the take-over day in the chart (the view does not say which day it was; would need a backend field); CSS rule .found of CollectionView.vue now unused, third candidate for removal to show to the user | orchestrator |

| 2026-12-19 | Wall: tree rendered as the backend gives it, headings fold (remembered per path), filter of four buttons not remembered; tile of 86 px with the name always visible under the picture (most uniques show the picture of their base); missing in grey and not clickable; no longer owned with a dashed border and a crossed circle; novelty with a gold border and a New pill; detail in a sticky column of 300 px with OwnerLink per copy | developer |
| 2026-12-19 | Merge of increment 13: statistics then wall in the started state of CollectionView; ui-design.md sections 7.10 start, 7.11 statistics, 7.12 wall | orchestrator |
| 2026-12-19 | Merged result checked at 31b69eeb: npm run test:coverage (97 files, 1691 tests, gate without gap) and npm run build green | orchestrator |
| 2026-12-19 | Open, for the user: width of the page (1180 px, about 8 tiles per row with the detail open); name of a rune in white as elsewhere in the application rather than orange as in the game | orchestrator |

| 2026-12-19 | The last finds do not list the found-before finds (they are all dated the day of the take-over and hide the real last finds) | user |
| 2026-12-19 | Restart of a collection: not in this task, new Backlog task TASK-85 on main | user |
| 2026-12-19 | The page of the Collection tab keeps its width of 1180 px | user |
| 2026-12-19 | Dead code: removal of the CSS rules .to-find and .found of CollectionView.vue approved; .card > p is kept, it still styles the error and loading paragraphs (it was wrongly listed as unused) | user, corrected by the orchestrator |
| 2026-12-19 | Refusal COLLECTION_ALREADY_STARTED shown in an error toast, since the view read again unmounts the start screen and its message | orchestrator |
| 2026-12-19 | testing.md Current state updated: 1691 front-end tests in 97 files, 2828 Rust tests (commit 6ca24452) | orchestrator |

| 2026-12-19 | The name of a rune is orange, as in the game, everywhere in the application and not only in the Collection tab | user |
| 2026-12-19 | TASK-84 (finds of every game mode at each scan) goes into milestone 1.7 (set on main, commit 373792f4) | user |
| 2026-12-19 | Once increments 17 to 19 are merged: everything committed on feature/collection and the worktrees and their branches removed, so that the user tests the branch | user |

| 2026-12-19 | Increment 17: golden files collection-taken-over.json (en, fr) changed in lastFinds only (20 found-before runes replaced by the 20 most recent finds of the Chronicle), diff reviewed | orchestrator |
| 2026-12-19 | Increment 19: a rune is recognised by its category (qualityClass takes the category) and, in the Collection tab, by the prefix of its key (entryTone); class q-rune, variable --q-rune equal to --q-crafted; the border of a rune cell in the grids and the equipment turns orange too, to be confirmed by the user | developer |
| 2026-12-19 | Merged result checked at ab5b26b7: cargo xtask verify --without-mutants GATES OK (2829 tests, openapi copies identical); npm run test:coverage (97 files, 1693 tests, gate without gap) and npm run build green | orchestrator |
| 2026-12-19 | Screenshots of the user guide to retake for the rune colour: items.png, favourites.png, probably stash-sheet.png | developer |
| 2026-12-19 | Worktrees of the increments and their branches removed after their merge, on the user's request | orchestrator |

| 2026-12-19 | Detail of a found entry: the copies socketed in the same item (two Ber runes of one Infinity) are shown on one line followed by ×2; the title keeps the number of copies | user |

| 2026-12-19 | Wall: under the Missing filter the headings count what is missing (6 / 75 (8%)) instead of what is found | user |
| 2026-12-19 | Same rule extended to the No longer owned filter (headings count the entries no longer owned); All and Found keep found / total | orchestrator, to be confirmed by the user |

| 2026-12-19 | The quest items (Horadric Staff, Hell Forge Hammer, Khalim's Flail, Khalim's Will and the like) do not belong to the collection; this replaces the earlier choice to keep every row as the game does | user |
| 2026-12-19 | The exclusion is a rule read from the game tables (quest item of the base), never a list of names; it covers every quest item, Staff of Kings included | orchestrator |
| 2026-12-19 | Merge of increment 21 repaired (commit 90be2c99): the manual resolution had lost the closing brace of groupCopies and the end of its test block, found by the runner on the merged result | orchestrator |

| 2026-12-19 | Increment 20: two copies share a line when both are socketed and have the same owner and the same item identifier (the carrier), never by its name | developer |
| 2026-12-19 | Increment 21: the heading keeps its short form; its title names what is counted (found, missing, no longer owned) | developer |
| 2026-12-19 | Merged result checked at 90be2c99: npm run test:coverage (97 files, 1700 tests, gate without gap) and npm run build green | orchestrator |

| 2026-12-19 | Wall: weapons grouped by type like the armour (replaces the grouping by tier alone); in each type of weapon and of armour, one sub-group per tier (normal, exceptional, elite) with its own count | user |
| 2026-12-19 | Labels: Équipement défensif becomes Armure, Armures becomes Armure de corps (body armour) | user |
| 2026-12-19 | Increment 23 starts after the merge of increment 22: both change the collection views of the golden files | orchestrator |

| 2026-12-19 | Increment 22: quest item = non-zero quest column of weapons.txt / armor.txt / misc.txt, new field ItemBase.quest_item (misc_item only marks the 14 real quest items); six uniques leave the catalogue (Amulet of the Viper, Staff of Kings, Horadric Staff, Hell Forge Hammer, Khalim's Flail, Khalim's Will): 682 entries in Reign of the Warlock, 651 in the Expansion; a novelty on a key the catalogue lost is no longer counted | developer |
| 2026-12-19 | New collection: the first scan after the start records everything the saves and the Chronicle hold (560 finds on the reference saves). Global and dated collections discussed with the user and recorded with the open questions in TASK-86 on main (commit 7dc60daf) | user, orchestrator |

| 2026-12-19 | A rune made in the cube does not count as a find: a rune must be picked up | user |
| 2026-12-19 | How it is told: deduction between two scans (a rune that appears while the rune just below loses what the cube recipe takes is taken as made in the cube), a save holding neither identifier nor origin for a rune | user, on the orchestrator's proposal |
| 2026-12-19 | Take-over: the runes present are marked found before in both kinds of game (the Chronicle holds no rune); the cube rule applies to the runes that appear afterwards | user |

| 2026-12-19 | Increment 23: the weapon types are the UI categories of the game (UICategory of itemtypes.txt, new field ItemBase.ui_category), labels from the game strings; armour stays grouped by the category of the base; Body armor / Armure de corps is a label of the wall only (key collection.type.bodyArmor), the item category keeps its name elsewhere | developer |
| 2026-12-19 | Golden change of increment 23 checked by script: the same 682 entries with identical content, same totals per category, the rest of the answer identical | orchestrator |
| 2026-12-19 | Open, for the user: fourth indent of the wall (types and tiers share an indent), Armure de corps everywhere or on the wall only, class items of the armour in their own groups, order of the weapon types, label Lancer | orchestrator |

| 2026-12-19 | Wall: a fourth indent is added so that the tiers sit one step under their type | user |
| 2026-12-19 | Wall: the class items of the armour get their own groups, as the class weapons | user |
| 2026-12-19 | Wall: the weapon types keep the order of the game and the label Lancer of the game | user |
| 2026-12-19 | Armure de corps everywhere or on the wall only: the user asks for a screenshot before answering | user |
| 2026-12-19 | New Backlog task TASK-87 on main (other copies of a runeword in its card, by kind of base), commit dc0ad1bb | user |

| 2026-12-19 | The category of the body armour is named Armures de corps (plural) everywhere in the application, the wall included; seen on the screenshots 11-mur-armure-fr and 12-objets-categories-fr | user |

| 2026-12-19 | Wall: two buttons, unfold everything and fold everything | user |
| 2026-12-19 | Fold everything folds the groups of every depth (only the categories stay visible, and a category unfolded again shows its families folded); the result is remembered like a fold made by hand | orchestrator |

| 2026-12-19 | Increment 25: step of 12 px per depth (12, 24, 36), capped at the fourth; the tier heading is 12 px, semi-bold, muted (choice of the developer, to be seen by the user on the screenshot) | developer |
| 2026-12-19 | Increment 28 launched as a first draft at the user's request, in parallel with increment 25 | user |

| 2026-12-19 | Increment 24, two changes to the orchestrator's design, accepted: the deduction cascades over several ranks (9 El made into 3 Eld then 1 Tir between two scans is not a find), and a stack of the materials tab counts its quantity | developer accepted by the orchestrator |
| 2026-12-19 | Increment 24: recipe quantities are constants deduced from the game (cubemain.txt is not embedded): 3 runes up to Pul, 2 from Um; an incomplete scan (unreadable save or missing folder) records no rune and keeps the counts of the last complete scan; a rune taken as made in the cube stays missing, without copies | developer |
| 2026-12-19 | Open, for the user: a mention on the tile of a rune held but made in the cube; a save unreadable for good stops the recording of the runes of its mode; a lower rune picked up and made into the next one before the game saves is still counted | orchestrator |

| 2026-12-19 | Increment 28: "Expand all" / "Collapse all" buttons next to the filter of the wall, acting on the whole tree (groups hidden by the filter included), remembered under the same key as a manual fold; first draft, place of the buttons and the same buttons on the character and stash sheets left open | user (request), developer (details) |

| 2026-12-19 | Increment 26: the armour family of the wall is grouped by the UI category of the game like the weapons; class items get their own groups named after the class (Barbarian, Necromancer, Paladin, Druid, Warlock) plus Circlets; the helms group takes the label of the game ("Heaumes" in French, not "Casques"); a type without UI category falls back to the category of its base; group keys of the armour types changed (remembered folds of these groups are lost) | user (labels: "Heaumes", class names), developer (fallback) |

| 2026-12-19 | Increment 27: the body armour category is "Armures de corps" in French everywhere (filters, item cards, sets, wall); the wall uses the text of the category, its own text is removed; English unchanged ("Body armor"), so the user-guide screenshots (English) are not concerned | user |

| 2026-12-19 | Answers on the open points: expand all / collapse all stay next to the filter but as two discreet icon buttons (increment 29); no such buttons on the character and stash sheets; no mention on the tile of a rune held but made in the cube; the "No longer owned" filter keeps its own counts per group; in the grids the cell of a rune has an ordinary border, only its name is orange (increment 30); tier headings of the wall stay muted | user |

| 2026-12-19 | Increment 30: only the grid cell (ItemGrid) drew an orange border for a rune; it now asks the quality class without the category; the equipment doll is left as is (a rune cannot be equipped) | developer, accepted by the orchestrator |

| 2026-12-19 | Protection of the collection files (backup, git sync): later, in its own task on main; a save that stays unreadable keeps blocking the rune recording of its mode (a false find is worse than a late one); texts of the start screen validated; feature declared finished ("merge") | user |

| 2026-12-19 | Final checks on the merged result (main merged into the branch, commit 11aae17d, same tree as the merge commit 307e72aa): Rust runner GATES OK, 2859 tests, 2 ignored, openapi copies identical; front runner 1704 tests in 98 files, 100% lines and branches, build OK. User guide: Collection section, the 24 screenshots retaken with the new header (user decision) and 3 new ones, PDF regenerated, README gallery. groma after the merge: scan created 27 elements and refreshed 84; lint 29 findings, all accepted, 0 new, 1 stale line of groma-accepted.txt reported to the user (class_skill_ids, set_members). In criterion 4, where an item was seen is the origin of the find (Chronicle or scan): the carrier is not kept, by the user's decision | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Collection tracking (Holy Grail) delivered: a Collection tab per game mode, started from nothing or by taking over the game's Chronicle and the saves; finds recorded after each scan and never removed, runes made in the Horadric Cube left out; a wall of every unique, set item, rune and runeword by category, type and tier, with filter, folding and the detail of where each found item is; statistics (percentages, last finds, progress) and a badge of new finds on the tab. Also: runes named in orange everywhere, body armour category named Armures de corps in French. Merged into main by commit 307e72aa (git merge --no-ff of feature/collection), final greens of both runners on the merged tree (Rust: GATES OK, 2859 tests; front end: 1704 tests, 100% coverage, build OK). Ships in release 1.7. Follow-ups kept as their own tasks: TASK-84 (finds of every game mode at each scan), TASK-85 and TASK-86 (restart, global and dated collections), TASK-88 (protection of the collection files).
<!-- SECTION:FINAL_SUMMARY:END -->
