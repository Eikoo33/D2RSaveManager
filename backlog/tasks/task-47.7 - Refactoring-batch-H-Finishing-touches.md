---
id: TASK-47.7
title: 'Refactoring batch H: Finishing touches'
status: Done
assignee: []
created_date: '2026-12-16T19:07:28Z'
updated_date: '2026-12-16T19:34:56Z'
labels:
  - backend
milestone: m-5
dependencies: []
parent_task_id: TASK-47
type: refactor
ordinal: 54000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
### Minor

- **Code bent for the mutants**:
  - `+` instead of `|` on bits, in four places;
  - `descendants` without an early exit.

  The idiom is `|`: exclude these mutants in the configuration of cargo-mutants instead.
- ~~**`TempDir` twice**~~: done (H2, 2026-12-11). The two hand-written copies are removed; the tests of `d2r-infra` and `d2r-server` use `tempfile::TempDir`, already a test dependency of the workspace.
- ~~**Lints**: only `clippy::all` is enabled.~~ Done (H3 and H4, 2026-12-11): `unreachable_pub` and `clippy::cast_possible_truncation` are workspace lints.
- **Required level computed twice** (found on 2026-12-14, unusable items): `d2r-app` `item_move::move_service::required_level` describes the whole item to read its required level; it could call `ItemDescriber::item_required_level` (`d2r-core` `describe::required_level`), which the statistics use.
- **Memory**: `ItemRecord` copies `owner_name`, `owner_class` and `folder` for each item; an `Arc<str>` would do if memory matters.
- **Git children that escape the stop** (found on 2026-12-11): `git_process::stop_with_children` finds the descendants of git by their parent PID and kills them one `taskkill /F` at a time (sysinfo), from the top down. A process started by fork then exec in the shell of Git for Windows (`sleep 3` in `sleep 3; echo …`) has for parent an intermediate process that no longer exists: it escapes the tree and is never killed. A single command (`sh -c 'ssh …'`, the case of `GIT_SSH_COMMAND`) stays reachable. The clean fix is a Windows Job Object, which needs `unsafe` (forbidden) or a new dependency (`win32job`, `command-group`: licence to check, user's decision); `taskkill /F /T` in one command would stop the tree faster without reaching these orphans.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Batch H: Finishing touches

| # | Increment | Red test | Files |
|---|---|---|---|
| ~~H1~~ (dropped, user decision of 2026-12-11) | `\|` instead of `+` on bits (4 places); mutants `\|` → `^` excluded by `exclude_re` | none | `item.rs`, `bit_reader.rs`, `huffman.rs`, `.cargo/mutants.toml` |

H3 is done (2026-12-11): `unreachable_pub = "warn"` in `[workspace.lints.rust]`; 68 items narrowed to `pub(crate)` or `pub(super)` (`d2r-save` 9, `d2r-http` 24, `d2r-server` 2, `xtask` 33), nothing became dead, no `allow`.

H4 is done (2026-12-11), for the whole workspace: `cast_possible_truncation = "warn"` in `[workspace.lints.clippy]`. `d2r-save` had 18 truncating casts (not 40: the others widen, or change the sign): `BitReader::read_bits_u8::<COUNT>` and `read_bits_u16::<COUNT>` read at most 8 or 16 bits, the bound being checked at compile time, and return the value without a cast. The 8 casts of the other crates are replaced by conversions (`poison` of the describer computes in integers, the same result for every value a save can hold). One `#[expect]` remains, on `truncated_i32` of `json_settings_store.rs`: Rust has no safe conversion from a float to an integer. Not enabled: `cast_possible_wrap` and `cast_lossless` (the `read_bits(n)? as i32` of `item.rs`).
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done on 2026-12-11, published in release 1.1 (see the parent task for the decisions and the progress of every batch).
<!-- SECTION:FINAL_SUMMARY:END -->
