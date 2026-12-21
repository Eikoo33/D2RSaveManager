---
id: TASK-6
title: Dead code pass
status: Done
assignee: []
created_date: '2026-12-16T18:59:51Z'
updated_date: '2026-12-16T19:34:42Z'
labels:
  - backend
  - frontend
milestone: m-6
dependencies: []
type: chore
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
candidates, the user's decisions (2026-12-12), rule of approval before any removal; merged into `main`.

> Working file of the task (branch `feature/dead-code`, created from `main` on 2026-12-12). When it is merged into `main`, this file moves to this archive folder.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Rule

User decision (2026-12-12): **no dead code is removed before the user has seen the list of candidates and approved it**. The developers only report numbered candidates (B… for the backend, F… for the front end) with the evidence; the removals are delegated once approved.

### Candidates and decisions (2026-12-12)

| # | Item | Decision |
|---|---|---|
| B1 | `d2r-app` `read_queries::character_counts`, only called by its own test | remove (with its test) |
| B2 | `d2r-save` `BitReader::byte_position`, only read by test assertions | remove (assertions use `bit_position`) |
| B3 | `d2r-save` `TxtTable::has_column`, only read by test assertions | remove (assertions use `get`) |
| B4 | `d2r-core` `RunewordDef.english_name` and the reading of `*Rune Name` | remove (tests use `name_key`) |
| B5 | `d2r-app` `ScannedStash.empty_stacks`, left over from the Java database | remove |
| B6 | `impl Invalidate for &T`, used only by tests | keep |
| B7 | `From<Quality>` / `From<Mode> for u8`, used by the parse golden files and needed by a future save writer | keep |
| B8 | save-format fields read only by the golden files (`personalized_name`, `filled_sockets`, `quest_difficulty`, `last_save_time`, rare affixes) | keep |
| F1 | CSS variables `--green` and `--blue`, never read | remove |
| F2 | `.row` selector of `BackupView`, matching no element | remove |
| F3 | `assets/charms/README.md` cites `CHARM_VARIANTS`, now `VARIANTS` | fix |

**State (2026-12-12): B1-B5 and F1-F3 done**, checked by the runners (backend `GATES OK`, front end 100%).

Kept as they are: the `export`s used only inside their own file (live code). Noticed on the way: the personalized name of an item (`personalized_name`) is read but never shown.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.2, merge commit 33c90b3. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
