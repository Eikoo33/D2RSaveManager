# Potion images

> Working file of the feature (branch `feature/potion-images`, created from `main` on 2026-12-13). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to [archive/](archive/).

**State (2026-12-13): started.**

## Goal

The potions of a character's inventory, personal stash and Horadric Cube, today drawn as hatched cells (`hiddenCells`, never listed nor counted), are drawn with the image of the potion at their place. The game potions without an image get one.

## Decisions taken

| Date | Decision |
|---|---|
| 2026-12-13 | **Image in the layout** (user decision): the hatched cells of a potion become the image of that potion, at its place and size; the potions stay **not listed and not counted** (no row, no card, no move); the rule "Potions" of CLAUDE.md is otherwise unchanged |
| 2026-12-13 | **Missing images added** (user decision): Full Healing Potion (`hpf`), Full Mana Potion (`mpf`), Elixir (`elx`), the old red and blue potions (`rps`, `rpl`, `bps`, `bpl`), from diablo2.io like the other images; the Uber materials (`um1`–`um6`), the Scroll of Knowledge (`0sc`), the Colossal Jewel (`cjw`) and Decoy Gidbinn (`d33`) are left without image |
| 2026-12-13 | **API** (choice of the orchestrator): `OccupiedCells` gains `code` (the base code of the potion), so the front end picks its image with the existing lookup (`itemImage`) |
| 2026-12-13 | **Images of the missing potions** (user decision, replaces the download of the decision above: none of them is on diablo2.io): mapped in `assets/bases/index.json` to existing images, no download: `rps` → Healing Potion and `bps` → Mana Potion (the game draws them with the image of `hpo` / `mpo`, `misc.txt` `invfile`), `hpf` and `rpl` → Super Healing Potion, `mpf` and `bpl` → Super Mana Potion (nearest image; in the game `rpl` / `bpl` share the image of `hpf` / `mpf`); the Elixir (`elx`) keeps its pictogram |

## Increments

| # | Content | Where | State |
|---|---|---|---|
| P1 | `OccupiedCells.code` in `CharacterDetail.hiddenCells` (DTO, contract, golden files) | `d2r-app`, `d2r-http` | **done** (2026-12-13): `OccupiedCells.code` (base code of the potion, first field); golden files unchanged (no reference character has a potion in its grids, `hiddenCells` empty); the shared stash has no hidden cells, its potions are dropped from the answer (open question to the user) |
| P2 | `hpf`, `mpf`, `rps`, `rpl`, `bps`, `bpl` mapped to existing images in `assets/bases/index.json` (README of the folder), `elx` left without image | `frontend` | **done** (2026-12-13): six entries in `assets/bases/index.json` (`rps` → `healing`, `bps` → `mana`, `hpf` / `rpl` → `superhealing`, `mpf` / `bpl` → `supermana`), no file added; README of `assets/bases` updated; `elx` keeps its pictogram |
| P3 | A hidden cell is drawn with the image of its potion (fallback: the hatched cell when no image) | `frontend` | to do |
