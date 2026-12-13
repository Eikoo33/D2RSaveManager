# User guide

> Working file of the feature (branch `feature/user-guide`, created from `main` on 2026-12-13). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to [archive/](archive/).

**State (2026-12-13): G1 done, waiting for the user's review.**

## Goal

A complete user guide with screenshots (user's request, 2026-12-13), built on [user-guide.md](../user-guide.md), which holds the former user guide of the README since 2026-12-13.

## Decisions taken

- **Language of the screenshots** (user decision, 2026-12-13): the interface and the items in English, like the text of the guide.
- **Data shown** (user decision, 2026-12-13): the reference saves of the project (`backend/testdata/saves/`, already public), never the real saves.
- **Paths shown** (orchestrator choice, 2026-12-13): neutral paths (`C:\Users\Public\…`), never a path holding the user's name.
- **Place of the images** (orchestrator choice, 2026-12-13): `doc/functional/images/user-guide/`, PNG, 1440 px wide; the procedure to retake them is in [development.md](../../development/development.md#screenshots-of-the-user-guide).

## Increments

| # | Increment | Parts | State |
|---|---|---|---|
| G1 | 15 screenshots (characters, sheet, statistics and their detail, layout and item card, mule, shared stash, archive, Items tab, search, export, Move to…, Transfer tab and buffer, backups, scans, settings); contents, "The interface at a glance", "Troubleshooting" | `doc/` | done (2026-12-13) |
