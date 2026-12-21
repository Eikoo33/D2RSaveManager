---
id: TASK-9
title: Auras of the mercenary's items
status: Done
assignee: []
created_date: '2026-12-16T18:59:59Z'
updated_date: '2026-12-16T19:34:43Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-4
dependencies: []
type: feature
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Auras panel of the Mercenary tab (auras of its items, levels of a same aura added up, item links, aura detail in the right column), `MercenaryInfo.auras`; merged into `main` (42c64bd).

Working file of the feature (branch `feature/mercenary-auras`, started on 2026-12-16). Entry of the roadmap (Backlog board).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Content | State |
|---|---|---|
| 1 | `d2r-core`: item auras summed (character), auras of the mercenary's usable items (`mercenary_item_auras`) | done (runner green 2026-12-16, 2207 tests) |
| 2 | `d2r-app` / `d2r-http`: `MercenaryInfo.auras`, golden files, `openapi.yaml` | done (runner green 2026-12-16, 2210 tests) |
| 3 | front end: type `MercenaryAura`, "Auras" panel of the Mercenary tab (`MercenaryAuras`), i18n key `mercenary.auras` | done (runner green 2026-12-16, 1200 tests) |
| 3b | front end: panel no wider than the row, never past the statistics (`div.merc-body`, container query) | done (runner green 2026-12-16, 1200 tests) |
| 4 | `d2r-app`: `MercenaryAura.element` (damage element of the aura, for its detail) | done (runner green 2026-12-16, 2211 tests) |
| 5 | front end: aura icon clickable, its detail in the right column (`SkillDetails` with a `MercenaryAura`), keys `skills.detail.levelNoSet` / `compositionNoSet` | done (runner green 2026-12-16, 1212 tests) |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions (user, 2026-12-16)

- **What**: the auras the items the mercenary wears give when equipped (`item_aura`, "Level 12 Conviction Aura When Equipped" of Infinity, Meditation of Insight, Holy Freeze of Doom…), shown on the **Mercenary** tab of the sheet.
- **Only the item auras**: the act 2 mercenary's own aura (its variant) stays in its card, not repeated.
- **Same aura from several items: the levels add up** (user decision, 2026-12-16), for the mercenary **and** for the character: this replaces "the highest of a same aura is kept" of `RG-SKL-02` (2026-12-15). The composition of the level lists each item that gives it.
- **Which items**: those that count for the statistics, the items whose requirements are not met left out (same set of items as the mercenary statistics and as the variant skill level).
- **Detail of an aura** (user request, 2026-12-16): its icon is clickable and shows its detail in the right column, like the Skills tab: icon, name, "Aura given by an item", type (element), level and its composition (item links); no weapon-set rows (the mercenary has one set).
- **Layout**: an **"Auras" panel below the row of the doll and the statistics**, as wide as that row and never past the right edge of the statistics panel (user request, 2026-12-16), in the style of the "Main" statistics panel; one line per aura: icon (`skillIcon`), name (item language, like the Skills tab) and level; below, the names of the items that give it, each a link (`button.link`) that selects the item on the doll and shows its card in the right column. Panel hidden when the mercenary has no item aura.

### API

`MercenaryInfo.auras`: array, sorted by skill identifier, empty without item aura; each entry:
- `skill`: language-independent identifier (`skill` column of `skills.txt`), for the icon;
- `name`: name of the aura in the item language;
- `element`: its damage element (`fire`, `cold`, `lightning`, `poison`, `magic`) or null, as `ItemSkillLine.element`;
- `level`: sum of the levels of the items;
- `sources`: `SourceLine[]` (kind `item`, name, `itemId`, value), one line per item, adding up to `level`.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: merged into main after release 1.4, to be published in 1.5, merge commit 42c64bd. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
