---
id: TASK-47
title: Refactoring of the Rust backend (plan of 2026-12-10)
status: Done
assignee: []
created_date: '2026-12-16T19:07:05Z'
updated_date: '2026-12-16T19:34:53Z'
labels:
  - backend
milestone: m-5
dependencies: []
type: refactor
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
> Refactorings of the Rust code (`backend/`), identified after step 9 of the migration. They are code-quality work with no user-visible change, so they are kept here rather than in the roadmap (Backlog board) (user decision, 2026-12-10). **Started on 2026-12-11 with the architecture batches (A, B, I, F4, F5), see Decisions and Progress.** The findings (§ 1 to 9) are turned into an implementation plan of 9 batches and 34 increments (batch I, added on 2026-12-11 after a review against the hexagonal architecture, replaces batch C), whose scope and decisions were settled by the user on 2026-12-11. Each one follows the usual rules when it is taken up: strict TDD, one increment at a time, `cargo xtask verify`, documents of its category updated, then the item is removed from this list.

### Implementation plan

Proposed on 2026-12-10: 8 batches, 34 increments, plus 2 optional increments advised against at first (E9, done since at the user's request; F6). **Started on 2026-12-11** with batches A, B, I, F4 and F5 (decisions and progress at the end of this section).

Each increment follows the usual cycle: red, green, refactor, runner report, commit. None changes the API: `git diff testdata/golden` stays empty unless stated otherwise.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Order and dependencies

- **D**: independent, it can be slotted in anywhere.
- **E before F1 and F2**: they use the same scan files.
- **G after E and F**: so as not to rewrite the same signatures twice.
- **H last.**

Documents to update along the way:
- `architecture.md`: batches A, D and I;
- `data-model.md`: batches E and F;
- `testing.md`: every batch;
- `development.md`: H1, H3 and H4.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions (user, 2026-12-11)

- **Scope**: the architecture first, on `main`: batches A, B and I, then F4 and F5, in this order, one increment at a time. Batches D, E, G, H and the rest of F stay in this backlog.
- **Second scope** (user, 2026-12-11, once the first was done): the rest of the backlog, on `main`: batches D, E (E1 to E8), F1 to F3, G and H2 to H4, with up to five agents in parallel on independent increments, each in its own worktree.
- **Batch I**: the facade of `d2r-app` sequences "scan, then record the history" under its own lock, which keeps the order of the scans; `SaveLibrary` does not know the history. The inbound ports stay separate traits, one per inbound adapter (settled with I3a).
- **Batch G**: `thiserror`.
- **H1**: dropped. No mutant is excluded by pattern in `mutants.toml`; the `+` on bits stays (§ 8).
- **F6**: out of scope. **E9**: out of scope at first, then asked by the user on 2026-12-11 and done.

### Progress

| Batch | State |
|---|---|
| A | done (2026-12-11) |
| B | done (2026-12-11) |
| I | done (2026-12-11) |
| D | done (2026-12-11) |
| E | done (2026-12-11), E9 included |
| F1 to F3 | done (2026-12-11) |
| G | done (2026-12-11) |
| H | H2 to H4 done (2026-12-11); H1 dropped |
| F4, F5 | done (2026-12-11) |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done: batches A, B, D, E (E9 included), F1 to F5, G, H2 to H4 and I on 2026-12-11, published in release 1.1; H1 dropped (user decision of 2026-12-11). Left open as their own tasks: F6 (TASK-45), unsigned pagination (TASK-46), and the minor findings of § 8 (TASK-42, TASK-43, TASK-44). Taken from doc/technical/refactoring-backlog.md, removed when the roadmap moved to Backlog.md on 2026-12-16.
<!-- SECTION:FINAL_SUMMARY:END -->
