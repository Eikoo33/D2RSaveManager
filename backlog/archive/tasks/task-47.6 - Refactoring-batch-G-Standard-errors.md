---
id: TASK-47.6
title: 'Refactoring batch G: Standard errors'
status: Done
assignee: []
created_date: '2026-12-16T19:07:25Z'
updated_date: '2026-12-16T19:34:55Z'
labels:
  - backend
milestone: m-5
dependencies: []
parent_task_id: TASK-47
type: refactor
ordinal: 53000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
### Errors

~~`ArchiveError`, `SettingsError` and `BackupError` implement neither `Display` nor `Error`~~ (done, G3, 2026-12-11; `ReadError`, `SaveStoreError`, `FolderNameError` and `GitCallError` do since G1 and G2). So the logs format `reason: String` values by hand, and there are 48 `map_err` calls. `thiserror`, with an English text for the logs and `#[from]` conversions, would remove a good part of them, without touching the localized messages of `ToErrorReport`.

`InvalidParameter` and `ParameterType`, notions of `d2r-http`, moved there (F5, 2026-12-11, `d2r-http/src/params.rs`). The rule stays (review of 2026-12-11): no error of `d2r-app` or `d2r-core` may name an HTTP parameter; the domain returns a typed error that carries the refused value, and the route names the parameter (`ExportFormat::parse` is the only parser concerned today).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Batch G: Standard errors

G1 is done (2026-12-11): `ReadError` derives `thiserror::Error` (2.0.21, declared crate by crate, already in the graph through `tray-icon`). Its text does not repeat its cause, given by `source()`: a log that writes `{error}` must walk the chain of sources (done in G4).

G2 is done (2026-12-11): `SaveStoreError`, `FolderNameError` and `GitCallError` derive `thiserror::Error`; they have no source (their `reason` is a text), so their text holds it. `GitCallError::NotStarted` keeps its raw `reason` for the user (`error_text`): that text is not the `Display`.

G3 is done (2026-12-11): `ArchiveError`, `SettingsError` and `BackupError` derive `thiserror::Error`, with an English text for the logs (the texts shown to the user still come from `error_messages.rs`). `ArchiveError` converts from `FolderNameError` and from `SaveStoreError` (`Store`) with `?`: eight `map_err` left `archive.rs`. Kept: the `map_err` of `CannotCreateFolder` and of the three `Store` results held in a variable while the library is invalidated.

G4 is done (2026-12-11): `d2r_app::error_chain::ErrorChain` writes an error followed by its sources (`text: source: source`), and the logs that wrote an error with `{error:?}` or `.reason()` use it: the refused backup of the scheduler, the failed put-back of the archive, the folder that cannot be listed (`warn_unlistable` no longer takes the folder, named by the error) and the unreadable save of `cached_read.rs`, which now reads `unreadable (save signature 0xaa55aa55 expected, found 0x00000000)` instead of the `Debug` form. `timer.rs` had nothing to change (its only error, tokio's `JoinError`, has no source). Left as it is: `startup.rs` writes `Server stopped ({served:?})`, a `Result` in `Debug` that no test reads. `SaveStoreError::reason()` is still used by `error_messages.rs`, for the text shown to the user.

| # | Increment | Red test | Files |
|---|---|---|---|

Constraints on batch G:
- **Serialization**: `ReadError` and `SaveStoreError` are written in the scan history file. Their serialized form must not move: only `Display` is added.
- **`ArchiveError`**: three variants wrap `SaveStoreError`, so `From` covers only one of them. The `map_err` calls to `CannotCreateFolder` and `MoveInterrupted` stay.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done on 2026-12-11, published in release 1.1 (see the parent task for the decisions and the progress of every batch).
<!-- SECTION:FINAL_SUMMARY:END -->
