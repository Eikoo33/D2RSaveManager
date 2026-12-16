---
id: TASK-16
title: Interface fixes
status: Done
assignee: []
created_date: '2026-12-16T19:00:17Z'
updated_date: '2026-12-16T19:34:45Z'
labels:
  - frontend
milestone: m-6
dependencies: []
type: enhancement
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
fixes found by the design guide (sticky card, stash sheet, narrow window, dead code), U5 (short window) left for later, then covered by S18 of the character statistics; merged into `main`.

> Working file of the feature (branch `feature/ui-fixes`, created from `main` on 2026-12-12). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to this archive folder.

### Goal

Fix the gaps between the interface and its design found while writing the [interface design guide](../../doc/technical/ui-design.md) (2026-12-12). The user asked to have them done by several agents in parallel (2026-12-12).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Content | State |
|---|---|---|
| U1 | **Card that stays visible**: the card column of the character sheet (`CharacterDetail`) and of the shared stash sheet (`StashDetail`) is `sticky`, but the body around it does not scroll (only the list does), so it has no effect; make the card stay visible while the sheet is scrolled, as the design states | **done** (2026-12-12): the card was already always visible (no ancestor of the card scrolls, only the list does); the dead `sticky` rule is removed |
| U2 | **Stash sheet like the character sheet**: the card column of `StashDetail` is 360 px (300 px under 1200 px of width) instead of half the body, and its item groups can be collapsed like those of `CharacterDetail` (state remembered in `localStorage`, a key of its own) | **done** (2026-12-12): `useCollapsedGroups` (`collapsedGroups.ts`) shared by both sheets; a group of the stash is collapsed with its stacks; the gap between list and card stays 14 px |
| U3 | **Narrow window**: the header wraps instead of overflowing, the folder menu of the Characters tab scrolls on its own, the rows of the Backups and Scans histories hold on a narrow window | **done** (2026-12-12): header and tabs wrap; the folder menu scrolls on its own (`min-height: 0`, `overflow-y: auto`); history rows on three lines under 900 px (the rows fit down to about 810 px) |
| U4 | **Dead code**: the `.drawer` width rule of `CharactersView` that only applies during the closing transition, and the `compact` mode of `ItemTooltip` that no component uses, are removed | **done** (2026-12-12): the `compact` mode of `ItemTooltip` is removed; the `.drawer` width rule is **kept** with a comment: it gives the closing sheet its width during the transition, without it the list would be crushed |
| U5 | **Short window** (found by U1, 2026-12-12): on the character and stash sheets, when the expanded "Layout" block is taller than the window, the item list shrinks to nothing and the bottom of the layout is cut, with no way to scroll. User decision (2026-12-12): **noted for later, nothing changes for now**; the options offered were a sheet that scrolls as a whole with a really sticky card, or a minimum height of the list with a layout that scrolls in its own block | to do (later) |

Choices of the orchestrator (2026-12-12): these fixes are not part of the item move, so they have a branch of their own; the frame of the buffer panel (its class `panel` is styled nowhere) belongs to the item move and is fixed there.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.2, merge commit 5498d78. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
