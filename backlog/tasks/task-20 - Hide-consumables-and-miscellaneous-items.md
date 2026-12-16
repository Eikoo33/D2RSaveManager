---
id: TASK-20
title: Hide consumables and miscellaneous items
status: Done
assignee: []
created_date: '2026-12-16T19:00:38Z'
updated_date: '2026-12-16T19:34:46Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-8
dependencies: []
type: feature
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Potions, tomes, scrolls, keys, quivers, throwing potions, ears and real quest items are not listed, searched, counted nor exported by default, still drawn in the layouts and movable; setting showMiscItems to show them again (RG-OBJ-01).

Branch `feature/hidden-consumables`, started on 2026-12-14, from the roadmap item "Hide consumables and miscellaneous items in the item lists, show them in the layouts" (user's idea, 2026-12-11).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| Id | Content | Depends on | State |
|---|---|---|---|
| H1 | Rust: rule "is a miscellaneous item" in `d2r-core` | | done (2026-12-14): `ItemBase.misc_item` of `codec_tables`, computed from `MISC_ITEM_TYPES` (descendants of the eight root types) and `REAL_QUEST_ITEMS`; a magic quiver keeps the code `aqv` / `cqv`; 2085 Rust tests, `GATES OK` |
| H2 | Rust: setting `showMiscItems` (store, settings API, contract, golden files) | | done (2026-12-14): stored and served, no effect on the scan yet; 2082 Rust tests, `GATES OK` |
| F1 | Front: checkbox of the settings dialog (en / fr) | H2 (contract) | done (2026-12-14): checkbox and hint after the mule pattern, `Settings.showMiscItems` in `api.ts`; 1029 front tests, 100 % lines and branches, build OK |
| H3 | Rust: the scan hides by the setting; `hiddenItems` / `hiddenCells` for characters (grids, equipment) and shared stashes; search and counters follow | H1, H2 | done (2026-12-14): `scan::MiscItems` in `ScanSettings`, the fingerprint and the freshness check; `/api/stash` returns `StashDetail`; the hidden stacks of the materials tab are not served; the export already leaves the hidden items out (it reads the snapshot); the front stays broken on this branch until F2; 2094 Rust tests, `GATES OK` |
| H4 | Rust: move and buffer refusals extended to the hidden items, codes renamed | H3 | done (2026-12-15): `MiscItems::of` / `hides`, the single rule of the scan, passed by the facade to the move and the buffer; `check_hidden`; `HIDDEN_ITEM_TO_SHARED_STASH` / `HIDDEN_ITEM_NOT_BUFFERABLE`, also within the same shared stash and in a series; a reference added while listed stays in the buffer; 2113 Rust tests, `GATES OK` |
| H5 | Rust: the export follows the setting | H3 | done (2026-12-15): `Sheet::of` gives a sheet to every item; the Horadric Cube exported in "Runes, gems and materials"; 2110 Rust tests, `GATES OK` |
| H6 | Rust: potions and throwing potions never exported; dead fields `scroll_or_book` / `missile` removed | H5 | done (2026-12-15): `ItemBase.throwing_potion`; quest potions and the Elixir stay materials; 2117 Rust tests, `GATES OK` |
| F2 | Front: layouts draw `hiddenItems` (character grids and doll, shared stash grids and their hidden cells); error codes renamed | H3 | done (2026-12-15): `potions.ts` becomes `hiddenItems.ts`; quivers on the doll; shared stash tabs in the detail view, the Transfer tab and the Move to preview; the front referenced no error code; `bkd`, `g34`, `luv`, `0sc` have no game image (category pictogram); 1044 front tests, 100 % lines and branches, build OK |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions

- User decisions (2026-12-14):
  - **hidden items** ("miscellaneous items"): by default they are not listed, searched nor counted (Items tab, item lists of the characters and stashes, counters), but the layouts draw them as real tiles, with their image;
  - the hidden categories, by game item type (`itemtypes.txt`, with the types that derive from them through `Equiv1` / `Equiv2`): potions `poti`, tomes `book`, scrolls `scro`, keys `key` (the chest Key and the Black Tower Key), arrows `bowq` and bolts `xboq` (magic quivers `mboq` / `mxbq` included), throwing potions `tpot`, ears `play`, and the **real quest items** of type `ques` only;
  - the real quest items: Scroll of Inifuss `bks`, Key to the Cairn Stones `bkd`, Potion of Life `xyz`, A Jade Figurine `j34`, The Golden Bird `g34`, Lam Esen's Tome `bbb`, Horadric Scroll `tr1`, Mephisto's Soulstone `mss`, Book of Skill `ass`, Khalim's Eye `qey`, Heart `qhr` and Brain `qbr`, Malah's Potion `ice`, Scroll of Resistance `tr2`. The other `ques` items stay listed: Horadric Cube, keys of Terror / Hate / Destruction, Diablo's Horn, Baal's Eye, Mephisto's Brain, the essences, the Token of Absolution, the Standard of Heroes, the Worldstone shards, the summon and upgrade materials of the Ancients;
  - the option to show them again is a **setting** of the settings dialog, kept in `settings.json`, off by default; it applies to the Items tab and to the item lists of the characters and stashes;
  - with the setting on, the potions are listed like the other hidden items (searched, counted, exported);
  - while the setting hides them, **no hidden item goes to a shared stash nor into the buffer** (the two refusals of the potions, extended to every hidden item); with the setting on, they move like any item. The potions of the belt stay out of reach;
  - the **export follows the setting**: the hidden items are not exported; with the setting on, they are exported (potions excepted, decision of 2026-12-15 below). The export's own list of exclusions (potions, scrolls, tomes, arrows, bolts, Horadric Cube, chest Key) goes: the Horadric Cube is exported.
- User decisions (2026-12-15): **potions and throwing potions are never exported**, whatever the setting (the other miscellaneous items follow it, in "Runes, gems and materials"); the fields `ItemBase::scroll_or_book` and `ItemBase::missile` of `d2r-core` `codec_tables`, without reader since H5, are removed (dead code approved).
- Orchestrator's choices (2026-12-14):
  - setting `showMiscItems` (boolean, `false` by default) in `settings.json` and in the settings API;
  - the rule "is a miscellaneous item" is a pure function of `d2r-core`, from the game tables; no new field of `ItemRecord`;
  - the setting is an input of the scan, like the languages: it enters the fingerprint, so changing it rescans (new revision) and the snapshot hides or lists accordingly;
  - API: `CharacterDetail.potions` becomes `hiddenItems`: every hidden item of its grids (inventory, personal stash, cube) and of its equipment (quivers), for the layouts; the detail of a shared stash gets `hiddenCells` and `hiddenItems` too. The belt, the cursor and the items stored elsewhere stay unserved;
  - error codes: `POTION_TO_SHARED_STASH` becomes `HIDDEN_ITEM_TO_SHARED_STASH`, `POTION_NOT_BUFFERABLE` becomes `HIDDEN_ITEM_NOT_BUFFERABLE`, raised only while the setting hides the item. A potion is still never worn (RG-DEP-06).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.4, merge commit ab6affa. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
