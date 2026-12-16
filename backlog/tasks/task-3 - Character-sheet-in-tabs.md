---
id: TASK-3
title: Character sheet in tabs
status: Done
assignee: []
created_date: '2026-12-16T18:59:44Z'
updated_date: '2026-12-16T19:34:41Z'
labels:
  - frontend
milestone: m-7
dependencies: []
type: feature
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Overview, Character, Mercenary and Items tabs on the character sheet, the item card column unchanged, experience of the character; merged into `main` (135f8aa).

> Working file of the feature (branch `feature/character-sheet-tabs`, created from `main` on 2026-12-14). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to `roadmap/archive/`.

**State (2026-12-14): done, merged into `main`.**

### Goal

User request (2026-12-14, with a screenshot): reorganise the character sheet. The item card column on the right (card, size, set and unique panels) stays as it is; the rest of the body (Equipment and statistics, Layout, item list) becomes a set of tabs:

- **Overview**: every item of the character in all its layouts;
- **Character**: its equipment and its statistics;
- **Mercenary**: its equipment and its statistics;
- **Items**: all its items by category, as the list is today.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Content | Scope | State |
|---|---------|-------|-------|
| T1 | Tab bar and the four tabs on the character sheet (content moved, action bar in Items, collapse toggles of the two blocks removed, default Overview, Mercenary hidden without a mercenary) | `frontend` | **done** (2026-12-14): developer's choices kept: an item asked for by another view (`focus`) opens the Items tab; ↑ / ↓ only in the Items tab; no "Character" / "Mercenary" title inside their tabs; runner green (1001 tests) |
| T2 | Overview in three columns as the Transfer tab (dolls stacked, inventory + cube, stash) | `frontend` | **done** (2026-12-14): one `CharacterLayout` without `part`, whose columns are `[dolls, ...grids]` on the sheet too; runner green (1005 tests) |
| T3 | Character tab: doll and main statistics on a first row, resistances and others side by side below | `frontend` | **done** (2026-12-14): `STAT_ROW`, `.stats-row`; runner green (1001 tests) |
| T4 | Character tab: fixed widths of the stat columns (340 / 440 / 340 px), no stretching | `frontend` | **done** (2026-12-14): runner green (1006 tests) |
| T5 | Character and Mercenary tabs: the stat columns framed like the Equipment panel | `frontend` | **done** (2026-12-14): global `.panel-title` rule (copies of `CharacterLayout`, `OwnerPanel`, `BufferPanel` trimmed); runner green (1007 tests) |
| X1 | Backend: `experience.txt` (d2data) embedded, `CharacterDetail.experience`; golden files, contract, docs | `d2r-core`, `d2r-app` | **done** (2026-12-14): d2data commit 85b25c06 `experience.json` as `experience.txt`; Eikar 95 (2,494,362,172), Lydia 94; mutations of the diff: 24 mutants, none missed; runner GATES OK |
| X2 | Front end: level and experience bar at the top of the Character tab, shared with the mercenary card | `frontend` | **done** (2026-12-14): `ExperienceBar`, keys `mercenary.*` reused; runner green (1013 tests) |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

- **Default tab** (user decision, 2026-12-14, changed the same day from "always Character"): a sheet always opens on **Overview**, also when another character is opened; the tab is not remembered.
- **Overview content** (user decision, 2026-12-14, "yes, everything"): the equipment doll of the character, the doll of the mercenary (when it has one), the inventory, the Horadric Cube and the personal stash: every item visible at once. The Character and Mercenary tabs keep their own doll.
- **Without a mercenary** (user decision, 2026-12-14): no Mercenary tab (hidden, not disabled); a sheet whose Mercenary tab was shown falls back on Overview when the character opened has none.
- **Action bar** (user decision, 2026-12-14: "move the whole bar, the archive choice and the search bar, into the tab of all the items"): the bar "Archive to…" / "Move to…" (and "Restore" for an archived character) with the "Filter items" field moves into the **Items** tab, above the list; the filter acts on the list.
- **Tab labels** (orchestrator choice, 2026-12-14): Overview / Vue globale, Character / Personnage, Mercenary / Mercenaire, Items / Objets.
- **Collapse toggles** (orchestrator choice, 2026-12-14): the tabs replace the collapsible "Equipment and statistics" and "Layout" blocks, whose fold toggles go away; the categories of the Items tab stay collapsible as today.
- **Mule** (orchestrator choice, 2026-12-14): the rules of today are kept: no doll for a mule; its free-space panel goes into the Overview tab, above the grids it highlights.
- **Selection bar of the move** (orchestrator choice, 2026-12-14): `MoveSelectionBar` stays visible whatever the tab, under the tab bar, since items can be checked from the layouts and from the list.
- **Overview layout** (user decision 2026-12-14, among three proposals): as the Transfer tab, three columns: the character doll with the mercenary doll right below it, then the inventory with the Horadric Cube below it, then the personal stash; no empty band.
- **Character tab layout** (user decision 2026-12-14, among three proposals): the doll on the left and the main statistics next to it; below, the resistances and the others side by side across the width.
- **Mercenary tab layout** (user decision 2026-12-14): kept as it is (card on top, then its doll and its statistics).
- **Fixed statistics columns** (user remark 2026-12-14: "too stretched, make the column fixed for the stats"): the stat columns of the Character tab no longer stretch to the width: fixed widths (orchestrator choice: Statistics 340 px, Resistances 440 px, Others 340 px), left-aligned, wrapping when the tab is narrower.
- **Framed statistics** (user request 2026-12-14: "as you framed Equipment, frame Statistics, Resistances and Others"): in the Character tab, each stat column is a framed panel like the equipment panel (`.panel` frame, its title inside in the panel-title style); then "the same for the mercenary" (user request, same day): the stat column of the Mercenary tab is framed too; widths unchanged (frame included, orchestrator choice).
- **Experience of the character** (user request 2026-12-14: "in the Character tab add the experience like the mercenary, at the top above the layouts"; answers: table from **d2data**, "at the top but not full width, the same width as the mercenary's (the level then the experience)"): at the top of the Character tab, the level ("Level 91") then the experience bar and "Experience: N (P %)" as on the mercenary card, 460 px wide at most. The experience of each level comes from the `experience.txt` table of d2data (already a source of the project, `LICENSE-d2data.txt`).
- **API** (orchestrator choice, 2026-12-14): `CharacterDetail.experience: CharacterExperience | null`, `CharacterExperience { experience, levelExperience, nextLevelExperience }` (the experience of the save, the experience at the start of its level, the one of the next level, `null` at level 99), `null` when the save could not be read; the level stays `CharacterInfo.level`. The front end shares the experience bar of the mercenary card (one component).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.3, merge commit 135f8aa. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
