---
id: TASK-5
title: Checkboxes shown on hover
status: Done
assignee: []
created_date: '2026-12-16T18:59:49Z'
updated_date: '2026-12-16T19:34:42Z'
labels:
  - frontend
milestone: m-7
dependencies: []
type: enhancement
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
checkboxes of the character cards and item rows hidden at rest, shown on hover or focus or while something is ticked, Ctrl+click; merged into `main` (8625f15).

Branch `feature/checkboxes-on-hover`, started on 2026-12-14 (item of roadmap.md (Backlog board)).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| Id | Content | State |
|---|---|---|
| C1 | Item rows of the character sheet (Items tab) and of the shared stash sheet: hidden boxes, visible on hover / focus / when something is checked, Ctrl+click | done (1025 tests, runner) |
| C2 | Character cards of the Characters tab: the same, Ctrl+click, Shift+click kept; Shift+click on a card body extends the range too (developer's choice) | done (1017 tests in its worktree, runner) |

Merged result of C1 and C2: 1028 tests in 51 files, 100 % lines and branches, `npm run build` OK (runner); visual check done (boxes hidden at rest, all shown once a card is ticked); guide screenshots with character cards retaken.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions

- User's idea and answers (2026-12-12), Gmail / Google Photos pattern:
  - in the Characters tab, the checkboxes of the item rows (character and shared stash sheets) and of the character cards are **invisible at rest**;
  - a box appears when its row or card is hovered or holds the keyboard focus; it stays focusable (hidden by opacity, not removed);
  - as soon as one item (or one card) of a list is checked, **every box of that list stays visible** until nothing is checked any more;
  - **Ctrl+click** on a row or a card checks or unchecks it without opening it; the existing Shift+click range of the cards is kept.
- Orchestrator's choices: one reusable global CSS rule (`style.css`), written by C1 and applied by C2, developed in parallel (user's request): `.hover-check` on the box (opacity 0 at rest, still focusable), `.hover-check-host` on the row or card that reveals it on hover or keyboard focus, `.checking` on the list while one of its boxes is checked (every box visible).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.3, merge commit 8625f15. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
