# Mercenary tab laid out like the Character tab

> **Archived** on 2026-12-16: merged into `main` by the commit a1c7d2b. No longer maintained.

Working file of the feature (branch `feature/mercenary-stats-layout`, started on 2026-12-16). Entry of the [roadmap](../../roadmap.md).

## Decisions (user, 2026-12-16)

- The **Mercenary** tab takes the layout of the **Character** tab: its statistics split into three framed panels instead of one.
  - Row 1: the doll, then the **Statistics** panel (`StatsPanel only="main"`), which also holds its defense and its damages (they belong to its main statistics).
  - Row 2, across the tab, 12 px below: **Resistances** and **Others** side by side, wrapping one under the other on a narrow tab.
  - Same fixed column widths as the Character tab (main 340 px, resistances 440 px, others 340 px).
- The **Auras** panel stays below both rows, never past the right edge of the statistics panels above it (user decision, 2026-12-16).

## Increments

| # | Content | State |
|---|---|---|
| 2 | front end: dead stacked mode of `StatsPanel` removed (user approval, 2026-12-16), `only` required | done (runner green 2026-12-16, 1209 tests) |
| 1 | front end: Mercenary tab in three statistics panels, Auras below (CSS of the rows shared with the Character tab) | done (runner green 2026-12-16, 1212 tests) |
