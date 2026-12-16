---
id: TASK-47.5
title: 'Refactoring batch F: Domain types in d2r-app'
status: Done
assignee: []
created_date: '2026-12-16T19:07:23Z'
updated_date: '2026-12-16T19:34:55Z'
labels:
  - backend
milestone: m-5
dependencies: []
parent_task_id: TASK-47
type: refactor
ordinal: 52000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
### Strings

- ~~`Owner.kind: &'static str` becomes `owner_type: String` in `ItemRecord`, and `location` is a `String` too: they are serialized enums.~~ Done (F1 and F2, 2026-12-11): enum `OwnerKind` (`d2r-app` `models/items.rs`, written `character` / `stash`) and `Location` of `d2r-core`, serialized by its key, in `ItemRecord`, `OccupiedCells` and `SetOwner` (the last one was not planned: it copies the location of a record). The JSON is unchanged.
- ~~`Backup.daily_time` is a `String` parsed again by a regex at each call of `daily()`.~~ Done (F3, 2026-12-11): `Option<TimeOfDay>`, parsed once.
- The intervals are `i32` values where `0` means disabled, and `page` / `size` are signed `i32` values.
- ~~`ScanTrigger`, `GitStatus` and `BackupTrigger` have a `name()` method that repeats by hand the `rename_all` of serde.~~ Dropped: a test already compares each `name()` with its serde form, so the duplication is guarded and kept.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Batch F: Domain types in d2r-app

| # | Increment | Red test | Files |
|---|---|---|---|
| F6 (optional) | intervals as a non-zero type instead of `0` = disabled | — | settings, schedulers, views |

Notes on batch F:
- **F3**: the format of `settings.json` must not change, since the installer re-reads it line by line. Decision of the user (2026-12-11): a valid time read from `settings.json` or from the configuration is normalized to `HH:MM` like a time received by the API (`7:05`, typed by hand, is served and written back as `07:05`); today it is only trimmed. Nothing else changes: an invalid stored time is still ignored, an empty one still disables the daily backup.
- **F6**: advised against. The API and the file serve `0` anyway, so the gain is small.
- **Pagination**: moving `page` / `size` to unsigned types was left out of this batch. What `page_of` does with a negative value has not been read, and that behaviour may be frozen by the golden files.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done on 2026-12-11, published in release 1.1 (see the parent task for the decisions and the progress of every batch).
<!-- SECTION:FINAL_SUMMARY:END -->
