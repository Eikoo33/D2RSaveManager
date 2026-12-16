---
id: TASK-12
title: Potion images
status: Done
assignee: []
created_date: '2026-12-16T19:00:07Z'
updated_date: '2026-12-16T19:34:44Z'
labels:
  - backend
  - frontend
milestone: m-6
dependencies: []
type: feature
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
potions of the inventory, personal stash and cube drawn with their image, selectable and movable; missing potion images mapped to existing ones; merged into `main` (439e786).

> Working file of the feature (branch `feature/potion-images`, created from `main` on 2026-12-13). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to this archive folder.

**State (2026-12-13): P1, P2, P4 and P5 done; feature finished and merged.**

### Goal

The potions of a character's inventory, personal stash and Horadric Cube, today drawn as hatched cells (`hiddenCells`, never listed nor counted), are drawn with the image of the potion at their place. The game potions without an image get one.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Content | Where | State |
|---|---|---|---|
| P1 | `OccupiedCells.code` in `CharacterDetail.hiddenCells` (DTO, contract, golden files) | `d2r-app`, `d2r-http` | **done** (2026-12-13): `OccupiedCells.code` (base code of the potion, first field); golden files unchanged (no reference character has a potion in its grids, `hiddenCells` empty); the shared stash has no hidden cells, its potions are dropped from the answer (open question to the user) |
| P2 | `hpf`, `mpf`, `rps`, `rpl`, `bps`, `bpl` mapped to existing images in `assets/bases/index.json` (README of the folder), `elx` left without image | `frontend` | **done** (2026-12-13): six entries in `assets/bases/index.json` (`rps` → `healing`, `bps` → `mana`, `hpf` / `rpl` → `superhealing`, `mpf` / `bpl` → `supermana`), no file added; README of `assets/bases` updated; `elx` keeps its pictogram |
| P3 | ~~A hidden cell drawn with the image of its potion, inert~~ replaced by P4 and P5 (potions movable) | `frontend` | dropped |
| P4 | Potions of a character served as items of the layouts (identifier, content hash, described item: name and type), not listed nor counted; the move (preview, series, move) accepts a potion, refused toward a shared stash and the buffer | `d2r-app`, `d2r-http` | **done** (2026-12-13): `CharacterDetail.potions` (`ItemRecord[]`, inventory, personal stash and cube; belt and shared stashes not served), movable like any item; `POTION_TO_SHARED_STASH` and `POTION_NOT_BUFFERABLE` (409); no golden case for the two refusals |
| P5 | Potions in the layouts: image, selection with their card, drag and drop and "Move to…", no row, no buffer | `frontend` | **done** (2026-12-13): `CharacterDetail.potions` drawn in the grids of `CharacterLayout` (sheet, Transfer tab) and of the "Move to…" preview with their image (`elx`: pictogram), selectable with their card, draggable and pickable, not counted, no row nor buffer button; hidden cells of a served potion no longer hatched (`potions.ts` `unservedCells`); picks of a potion kept on reread (`prunePicks` with the potions); a picked potion found again among the potions in a series; refusals (shared stash, buffer, doll) shown like any refused move; 7 tests |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

| Date | Decision |
|---|---|
| 2026-12-13 | **Image in the layout** (user decision): the hatched cells of a potion become the image of that potion, at its place and size; the potions stay **not listed and not counted** (no row, no card, no move); the rule "Potions" of CLAUDE.md is otherwise unchanged |
| 2026-12-13 | **Missing images added** (user decision): Full Healing Potion (`hpf`), Full Mana Potion (`mpf`), Elixir (`elx`), the old red and blue potions (`rps`, `rpl`, `bps`, `bpl`), from diablo2.io like the other images; the Uber materials (`um1`–`um6`), the Scroll of Knowledge (`0sc`), the Colossal Jewel (`cjw`) and Decoy Gidbinn (`d33`) are left without image |
| 2026-12-13 | **API** (choice of the orchestrator): `OccupiedCells` gains `code` (the base code of the potion), so the front end picks its image with the existing lookup (`itemImage`) |
| 2026-12-13 | **Images of the missing potions** (user decision, replaces the download of the decision above: none of them is on diablo2.io): mapped in `assets/bases/index.json` to existing images, no download: `rps` → Healing Potion and `bps` → Mana Potion (the game draws them with the image of `hpo` / `mpo`, `misc.txt` `invfile`), `hpf` and `rpl` → Super Healing Potion, `mpf` and `bpl` → Super Mana Potion (nearest image; in the game `rpl` / `bpl` share the image of `hpf` / `mpf`); the Elixir (`elx`) keeps its pictogram |
| 2026-12-13 | **Movable potions** (user decisions, replace "no card, no move" of the first decision): in the layouts of a character (inventory, personal stash, cube), a potion is drawn with its image, can be **selected** (its card shows, with its name and type) and **moved** (drag and drop, "Move to…"); it stays **not listed** (no row in the lists of the sheet nor in the Items tab) and **not counted** (item counts, search, export); it does not go into the buffer |
| 2026-12-13 | **Shared stash** (user decision): its potions stay invisible (dropped from the answer, as today) |
| 2026-12-13 | **Destination of a potion** (choice of the orchestrator, from the decision above): a character's inventory, personal stash or cube; a shared stash is refused, since a potion would disappear from view there |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.2, merge commit 439e786. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
