---
id: TASK-47.3
title: 'Refactoring batch D: Game tables in a single copy'
status: Done
assignee: []
created_date: '2026-12-16T19:07:18Z'
updated_date: '2026-12-16T19:34:54Z'
labels:
  - backend
milestone: m-5
dependencies: []
parent_task_id: TASK-47
type: refactor
ordinal: 50000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
### Game tables

`d2r-core/src/codec_tables.rs` copies part of `d2r-save/src/codec_tables.rs`:
- **Duplicated code**:
  - ~~`descendants` is identical in both files;~~ done (D1, D2, 2026-12-11): `d2r_save::codec_tables::ItemTypes`, used by both;
  - ~~the `*ID` / `ID` resolution and `STAT_COUNT`~~: done (D3, 2026-12-11), `stat_id` and `STAT_COUNT` of `d2r-save`;
  - left duplicated, out of batch D: the loop of `parse_items` (`weapons`, `armor`, `misc`, first code wins) and the frame of `parse_stats`, which read different columns into different containers.
- ~~**Dead fields**~~: done (D4, 2026-12-11). 8 fields removed from the `ItemBase` of `d2r-core` and 11 from its `StatDef`; `charm`, `missile` and `scroll_or_book` stay (read by the describer and by the inventory export). `ItemBase.type_code` / `type2_code` and `TxtTable::get_bool` of `d2r-save`, noticed during D4 with no reader left, were removed afterwards (user decision, 2026-12-11); the column `type` is still read, to compute the category.

**Proposal**: `d2r-save` exposes the tree of item types (`descendants`), and the `ItemBase` of `d2r-core` keeps only what the description needs.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Batch D: Game tables in a single copy

| # | Increment | Red test | Files |
|---|---|---|---|

D4: the list of dead fields comes from an approximate grep. A field is removed; if production code breaks, it is kept. The tests that only read these fields go with them.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done on 2026-12-11, published in release 1.1 (see the parent task for the decisions and the progress of every batch).
<!-- SECTION:FINAL_SUMMARY:END -->
