# Checkboxes shown on hover

> **Archived** on 2026-12-14: merged into `main` by the commit 8625f15. No longer maintained.

Branch `feature/checkboxes-on-hover`, started on 2026-12-14 (item of [roadmap.md](../../roadmap.md)).

## Decisions

- User's idea and answers (2026-12-12), Gmail / Google Photos pattern:
  - in the Characters tab, the checkboxes of the item rows (character and shared stash sheets) and of the character cards are **invisible at rest**;
  - a box appears when its row or card is hovered or holds the keyboard focus; it stays focusable (hidden by opacity, not removed);
  - as soon as one item (or one card) of a list is checked, **every box of that list stays visible** until nothing is checked any more;
  - **Ctrl+click** on a row or a card checks or unchecks it without opening it; the existing Shift+click range of the cards is kept.
- Orchestrator's choices: one reusable global CSS rule (`style.css`), written by C1 and applied by C2, developed in parallel (user's request): `.hover-check` on the box (opacity 0 at rest, still focusable), `.hover-check-host` on the row or card that reveals it on hover or keyboard focus, `.checking` on the list while one of its boxes is checked (every box visible).

## Increments

| Id | Content | State |
|---|---|---|
| C1 | Item rows of the character sheet (Items tab) and of the shared stash sheet: hidden boxes, visible on hover / focus / when something is checked, Ctrl+click | done (1025 tests, runner) |
| C2 | Character cards of the Characters tab: the same, Ctrl+click, Shift+click kept; Shift+click on a card body extends the range too (developer's choice) | done (1017 tests in its worktree, runner) |

Merged result of C1 and C2: 1028 tests in 51 files, 100 % lines and branches, `npm run build` OK (runner); visual check done (boxes hidden at rest, all shown once a card is ticked); guide screenshots with character cards retaken.
