---
id: TASK-47.4
title: 'Refactoring batch E: Raw item model'
status: Done
assignee: []
created_date: '2026-12-16T19:07:20Z'
updated_date: '2026-12-16T19:34:55Z'
labels:
  - backend
milestone: m-5
dependencies: []
parent_task_id: TASK-47
type: refactor
ordinal: 51000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
### Raw item model

In `d2r-save/src/item.rs` (lines 88 to 157):
- ~~`page`, `file_index`, `runeword_id`, `quest_difficulty` and `graphic` are `-1` for "absent".~~ Done (E3 to E5, 2026-12-11): `page: Option<u8>`, `file_index` and `runeword_id: Option<u16>`, `quest_difficulty: Option<i32>` (the value read minus `Save Add` may be negative), `graphic: Option<u8>`. The lookups `unique`, `set_item` and `runeword` of `d2r-core` take a `u16`. Left aside: indexing these tables by `u16` instead of `i32`.
- ~~`quality: i32`, with 9 constants, should be an enum `Quality`.~~ Done (E1, 2026-12-11): the describer matches the enum.
- ~~`mode: i32` is compared with `1` and `3` written in place, `scan.rs` included.~~ Done (E2, 2026-12-11): enum `Mode` (`Stored`, `Equipped`, `Belt`, `Ground`, `Cursor`, `Other(u8)`; `Belt` and `Cursor` were added to the four values planned, since the game writes them).
- ~~`flags: u32` read bit by bit by its users.~~ Done (E7, 2026-12-11): `ItemFlags` wraps the saved bits, with one method per flag read (`is_identified`, `is_ethereal`, `is_runeword`, `is_compact`, `is_ear`, `is_socketed`, `is_personalized`, `has_chronicle`, `has_compact_chronicle`) and `bits()` for `golden_parse.rs`. `Item::new` still takes the `u32` and wraps it; the `FLAG_*` constants stay, they give the layout of the bits.
- ~~`compact` duplicates a bit of `flags`.~~ Done (E6, 2026-12-11): method `Item::is_compact()`.
- ~~`StashTab.kind` is a `u8` with three constants.~~ Done (E8, 2026-12-11): enum `TabKind`.

Ideally, the data specific to the quality becomes an enum: magic prefixes, rare names, file index. A magic item then can no longer carry `rare_prefixes`. This is the largest piece of work: it touches the describer, and maybe the reference files of the parser, which have not been reviewed yet.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Batch E: Raw item model

One field at a time. The test `golden_parse.rs` writes its own JSON: it keeps writing `-1` for `None` and the integer of the quality, so its reference files do not move.

| # | Increment | Red test | Files touched besides `item.rs` |
|---|---|---|---|

E9 is done (2026-12-11, at the user's request once E1 to E8 were merged): `Item.quality` is a `QualityData`, an enum whose variants carry what the file holds for that quality: `Inferior { row: Option<u8> }` (no row for an item bought from the player), `Normal { charm_affix: Option<CharmAffix> }`, `Superior { row: u8 }`, `Magic { prefix: u16, suffix: u16 }`, `Set { row: u16 }`, `Rare(RareAffixes)`, `Unique { row: u16 }`, `Crafted(RareAffixes)`, `Tempered(RareName)`, `Unknown(u8)`. An absence is an `Option` only where the file tells it apart (the presence bit of each rare affix); elsewhere 0 keeps meaning "none", as in the game tables. The fields `file_index`, `magic_prefix`, `magic_suffix`, `rare_name_1`, `rare_name_2`, `rare_prefixes` and `rare_suffixes` left `Item`; `QualityData::kind()` gives the `Quality` without data. The affix keys of `d2r-core` `affixes.rs` take a `u8` or a `u16`.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done on 2026-12-11, published in release 1.1 (see the parent task for the decisions and the progress of every batch).
<!-- SECTION:FINAL_SUMMARY:END -->
