---
id: TASK-10
title: Mercenary information
status: Done
assignee: []
created_date: '2026-12-16T19:00:01Z'
updated_date: '2026-12-16T19:34:43Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-7
dependencies: []
type: feature
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
name, type, alive or dead, experience of the mercenary, sheet grouped by wearer (delivered on 2026-12-14).

> Working file of the feature (branch `feature/mercenary-info`, created from `main` on 2026-12-13). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to `doc/functional/roadmap/archive/`.

**State (2026-12-14): done, merged into `main`.**

### Goal

The roadmap item "Mercenary information on the character sheet" (user's idea, 2026-12-12): the sheet of a character shows its mercenary's name, type, alive or dead state and experience, next to its level, equipment and statistics already shown.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Increment | Parts | State |
|---|---|---|---|
| M1 | Backend: dead flag and name number kept by the reader; `mercenaries.json` embedded; `MercenaryInfo` (name, kind, act, difficulty, variant, dead, level, experience bounds) in `CharacterDetail`; golden files, contract, api.md, data-model.md | `d2r-save`, `d2r-core`, `d2r-app`, `d2r-http` | **done** (2026-12-13): dead = bit 16 of the flags, name number kept; `mercenaries.json` (149 names) embedded; `MercenaryIdentity` (name from 0, `?` outside the list; kind: `ui.json` or backend texts; variant `Skill2`; experience bounds through `LevelStep::experience_of`); `Snapshot.mercenaries`; contract and 18 golden files; mutations of the diff: 59 caught, 31 unviable, none missed; runner GATES OK |
| M2 | Front: sheet grouped by wearer (Character block, Mercenary block with its identity card: name, kind, act, difficulty, variant, dead badge, level, experience bar); Layout keeps inventory, stash and cube; en / fr | `frontend` | **done** (2026-12-13): the Statistics block became "Equipment and statistics" (`wearers.*`), Character and Mercenary blocks (3 fr / 2 fr from 1000 px, `@container`), `MercenaryCard`, `CharacterLayout` `part` (replaces `hideEquipment`); 968 tests; the key `stats.mercenary` became unused (removed in M3) |
| M3 | Mercenary card and statistics capped at 460 px (seen at 1440 px: values far from their labels); unused key `stats.mercenary` removed (approved by the user) | `frontend` | **done** (2026-12-13): runner green, 968 tests |
| M4 | User guide: text and screenshots of the sheet (character-sheet, stat-sources, character-layout, mule-space, move-to), PDF | `doc/` | **done** (2026-12-13) |
| M5 | Item card in a right-hand column over the whole sheet; Layout grids as wide as the space left, cells up to 64 px | `frontend` | **done** (2026-12-14): split over two developers in parallel: `.body` grid (card column on every row, left column `minmax(0, 1fr)`) and `GRIDS_MAX_CELL_PX` 64 for `part="grids"` of `CharacterLayout`; runner green on both, 969 tests; checked on screenshots at 1440 and 2400 px |
| M7 | Backend: `MercenaryInfo.variantSkill`; golden files, contract, api.md, data-model.md | `d2r-core`, `d2r-app`, `d2r-http` | **done** (2026-12-14): `MercenaryIdentity.variant_skill`, 6 golden files, contract; runner GATES OK (2034 tests, 1 ignored), cmp OK |
| M8 | Front: variant icon on the mercenary card (`assets/skills/`), name as its tooltip | `frontend` | **done** (2026-12-14): `skillIcons.ts` (`skillIcon()`), 13 icons and their README, `MercenaryCard` icon (32 px, `title` / `alt`) or the name as text; runner green, 971 tests (48 files) |
| M9 | Backend: variant skill level, base and with items (`variantSkillLevel`, `variantSkillLevelWithItems`); golden files, contract, api.md, data-model.md, business-rules.md | `d2r-core`, `d2r-app`, `d2r-http` | **done** (2026-12-14): base from `Level2` / `LvlPerLvl2` of the row of its level; `mercenary_skill_bonuses` (`item_allskills`, `item_nonclassskill` of that skill), `SkillLevel` with its detail (`variantSkillLevelSources`, added on the user's request); reference values (to check in the game): Eikar Holy Freeze 16 / 16, Lydia Might 19 / 19, Ilda Prayer 18 / 20 (+2 of Andariel's Visage); mutations of the diff: 29 mutants, 19 caught, 10 unviable, none missed; runner GATES OK, cmp OK |
| M10 | Front: level next to the variant icon, blue when raised, detail by source on hover (`StatSources`) | `frontend` | **done** (2026-12-14): `chars.level` reused ("lvl 20" / "niv. 20"), `raised` blue, `StatSources` on hover (opened to the right); runner green, 975 tests; checked on a screenshot (Ilda: Prayer, lvl 20, Base 18 + Andariel's Visage 2) |
| M11 | Layout grids never smaller than 34 px per cell while they fit the column (seen at 1440 px: inventory and stash side by side at ~20 px cells in the narrower left column): they wrap one under the other first | `frontend` | **done** (2026-12-14): `min-width: min(cols × 34 px + frame, 100%)` for `part="grids"`; runner green, 975 tests; checked at 1440 px (cells ~44 px, inventory, cube and stash stacked) |
| M12 | Difficulty at the end of the kind line | `frontend` | **done** (2026-12-14): `mercenary.kindLine` `{kind} · Act {act} · {difficulty}`, the line below hidden when empty; runner green, 976 tests |
| M13 | Layout grids back to 18–34 px per cell (64 px maximum and 34 px minimum of `part="grids"` removed) | `frontend` | **done** (2026-12-14): every part sized from 18 to 34 px again, no CSS rule needed for the Layout columns (the left column has a width of its own); runner green, 975 tests |
| M14 | Character block: Resistances under Statistics, Others beside them | `frontend` | **done** (2026-12-14): `STAT_COLUMNS`, `div.stats-part` 12 px apart; runner green, 975 tests |
| M15a | Backend: damage of the mercenary by type with its composition (`MercenaryStats.damage: DamageLine[]`); golden files, contract, docs | `d2r-core`, `d2r-app`, `d2r-http` | **done** (2026-12-14): `statistics::damage` (own damage of its row added to its weapon's, assumption to check; strength / dexterity bonus of the weapon type; enhanced damage of its other items; elemental and poison damage), property functions 5, 6, 7 and the max of function 16 fixed (Ral gave 5–5); Ilda: physical 511–2943 (303–2712 without its own damage), fire 5–30, poison 75 over 5 s; Eikar 67–74; merged with M15b in its worktree; mutations of the diff: 130 mutants, none missed after one added test; runner GATES OK (2071 tests), front green (985) |
| M15b | Backend: defense of the mercenary with its composition (`MercenaryStats.defense { base, withItems, sources }`); golden files, contract, docs | `d2r-core`, `d2r-app`, `d2r-http` | **done** (2026-12-14): `statistics::defense` (base of its row, armour pieces with their own enhanced defense, flat and per-level defense, set bonuses; no dexterity / 4, assumption to check, wrong: see M19); Ilda 2527 (2568 with dexterity / 4), Eikar 1559; mutations of the diff: 36 mutants, none missed; runner GATES OK (2051 tests) |
| M16 | Front: defense and damage lines in the mercenary statistics, damage in the colour of its type, composition on hover | `frontend` | **done** (2026-12-14): `table.stats.combat` in `StatsPanel`, `--dmg-*` colours, `StatSources` two-column mode; runner green, 985 tests; checked on a screenshot (Ilda) |
| M17 | One damage row: the total of every type, one detail block grouping the types (each in its colour, with its sources) | `frontend` | **done** (2026-12-14): `StatSources` `damage` sections; runner green, 984 tests |
| M18 | A damage range whose minimum equals its maximum is written as one value ("75 over 5 s", not "75–75 over 5 s"; seen on Ilda's poison) | `frontend` | done |
| M19 | Defense of the mercenary counts its dexterity, `floor(dexterity / 4)` (checked in the game, 2026-12-14: Zanarhi shows 2,568 = 2,527 + floor(166 / 4)); base column with the base dexterity, detail: base (= base column), items, then a `dexterity` line for what the dexterity of the items adds (orchestrator's choice, so that the lines keep adding up) | `backend` | **done** (2026-12-14): Ilda 1487 / 2568 (dexterity line +1), Eikar and Lydia 1600; mutations of the diff: 11 mutants, none missed; runner GATES OK (2073 tests) |
| M20 | The "Damage" row of the mercenary takes the colour of its largest elemental part (user request 2026-12-14; as the game, which shows Zanarhi's 591–3048 in poison green): among fire, cold, lightning and poison, the one with the largest average `(min + max) / 2` (poison: its total), the first in that order on a tie; magic is not elemental; normal text colour without an elemental part (orchestrator's choices) | `frontend` | **done** (2026-12-14): `StatsPanel` `damageColor`, `.damage.*` rules global in `style.css`; runner green (992 tests) |
| M21 | In the damage detail, each type's title row puts its minimum in the Min column and its maximum in the Max column (in the colour of its type), instead of one range across both; poison: its length in the label, "Poison damage (5 s)", 75 and 75 in the columns (user request 2026-12-14, "display the damage in the right columns"; orchestrator's choices for poison); then (user decisions 2026-12-14: "remove the Insight lines and show physical", answer "Physical detailed" and "Physical damage"): only the physical section keeps its source lines, the other types show their title row alone; the physical section is titled "Physical damage" / "Dégâts physiques", the row of the table stays "Damage" | `frontend` | **done** (2026-12-14): keys `stats.damage.poisonLength`, `stats.damage.total` added, `stats.damage.physical` "Physical damage", `stats.damage.poisonRange` removed; runner green (993 tests) |
| M22 | In the damage detail, the source lines of the physical damage read as belonging to it: indented 14 px under its title row, labels in `--muted`; type title rows semi-bold (user remark 2026-12-14: "we cannot see that base, Insight and strength belong to physical damage"; orchestrator's choices of the styling; a set bonus line keeps its set green) | `frontend` | **done** (2026-12-14): runner green (993 tests) |
| M6 | User guide screenshots of the sheet retaken, PDF | `doc/` | **done** (2026-12-14): text of the guide (wearer blocks, item card column, variant icon and skill level, difficulty, defense and damage), five screenshots retaken at 1440 px with the game closed (character-sheet 1440 × 2000 with an item selected, stat-sources 1150, character-layout 1500, mule-space and move-to 1000), PDF regenerated |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

- **Data** (user decision, 2026-12-13): name, type (kind, act, variant), alive or dead, experience (with the progress towards the next level).
- **Layout** (user decision, 2026-12-13, among three proposals): the sheet groups by wearer. A **Character** block (its equipment, its statistics, resistances and other) and a **Mercenary** block (identity card, its equipment, its statistics and resistances), side by side on a wide window, stacked on a narrow one. The Layout section keeps the inventory, the personal stash and the cube. Drag and drop to and from both equipments works as before.
- **Name** (orchestrator choice, 2026-12-13): from the game's string table `mercenaries.json` (D2ItemToolkit, `data/d2r/strings/mercenaries.json`, MIT, like the other string tables), `enUS` / `frFR`, key found from `NameFirst` of the mercenary's row of `hireling.txt` and the name number read in the save, counted from 0 (d2s-rs; the reference saves cannot tell 0 from 1; confirmed in the game by the user on 2026-12-14: Ilda's mercenary is Zanarhi, as shown), in the interface language (`ui`), like the class names.
- **Type** (orchestrator choice, 2026-12-13): the kind (column `Hireling` of `hireling.txt`: Rogue Scout, Desert Mercenary, Iron Wolf, Barbarian…), in the interface language (game string if one exists, otherwise a backend translation), its act (`Act`), the difficulty it was hired in (`Difficulty`: 1 Normal, 2 Nightmare, 3 Hell) and its variant: the name of its skill `Skill2` (game string of `skills.json`: Fire Arrow, Prayer, Holy Freeze, Fire Ball, Stun…; developer's finding, 2026-12-13: `Skill1` is the same for every variant of an act). Kind labels: game strings `DesertMerc` / `Barbarian` of `ui.json`, backend texts for the Rogue Scout ("Éclaireuse rogue") and the Iron Wolf, whose game strings are only in the non-embedded `monsters.json`.
- **Experience** (orchestrator choice, 2026-12-13): the experience points, the experience at the start of the current level and the one of the next level (`Exp/Lvl` of `hireling.txt`, the formula the level already uses), `null` at the maximum level.
- **API** (orchestrator choice, 2026-12-13): `CharacterDetail.mercenary: MercenaryInfo | null` (null without a mercenary or with a type unknown to `hireling.txt`):
  `MercenaryInfo { name, kind, act, difficulty, variant, dead, level, experience, levelExperience, nextLevelExperience }` (`name`, `kind`, `variant`: strings, `variant` empty if the row has no `Skill2`; `name` `?` for a number outside the list; `act`: 1–5; `difficulty`: 1–3; `dead`: boolean; `nextLevelExperience`: number or null).

- **Item card column** (user decision, 2026-12-14): the item card (with its size, set and unique panels) moves to a column of its own on the right of the whole sheet, from the Equipment and statistics block down to the list; the wearer blocks, the Layout and the list take all the width left. The Layout grids grow with that width, cells up to **64 px** (user choice among 48 px, 64 px and no limit; 34 px before); the equipment dolls keep their size.

- **Variant icon** (user decision, 2026-12-14): the mercenary card shows the icon of its variant skill instead of its name; the name is the tooltip of the icon. Icons (orchestrator choice): the game's skill icons from [diablo2.io](https://diablo2.io/skills/) (`/styles/zulu/theme/images/items/<skill>_icon.png`, 100 × 100 PNG), like the other item images, for the 13 `Skill2` skills of `hireling.txt`, in `frontend/src/assets/skills/`; a skill without an image keeps its name as text. API (orchestrator choice): `MercenaryInfo.variantSkill`, the `skill` column of `skills.txt` (language-independent, e.g. `Holy Freeze`; empty if the row has no `Skill2`), next to `variant` (its name in the interface language).

- **Variant skill level** (user request, 2026-12-14: "the level of the mercenary's skill, counting its equipment, + all skills notably"): the level of its variant skill (`Skill2`), base and with its items. Base (orchestrator choice, deduced from the game, formula of the game's `hireling.txt` columns): `Level2 + floor((mercenary level − Level of its row) × LvlPerLvl2 / 32)`, on the row of its type (`Id`) whose level step holds its level. With items (orchestrator choice): the base plus, over the items it wears (their set bonuses included, as for its statistics, `EF-PERS-09`), `item_allskills` (+ all skills) and `item_nonclassskill` of that skill ("+N to <skill>" usable by any class); class, tree and class-restricted single skill bonuses do not count for a mercenary (it has no class). API: `MercenaryInfo.variantSkillLevel` and `variantSkillLevelWithItems` (0 without `Skill2`). Display: the level next to the icon, in blue when raised by the items; hovering it shows the detail of the calculation, as for the statistics (user request, 2026-12-14; `RG-PERS-05`, `StatSources`): `MercenaryInfo.variantSkillLevelSources: SourceLine[]` (base line, then one line per item or set bonus that adds levels).

- **Difficulty on the kind line** (user decision, 2026-12-14): the hire difficulty moves to the end of the kind line, "Desert Mercenary · Act 2 · Hell" / "Mercenaire du désert · Acte 2 · Enfer"; the line below keeps the variant icon (or its name) and the skill level.

- **Layout cells back to 34 px** (user decision, 2026-12-14, after trying 64 px on their sheet: "far too big, the item list below is hard to reach"): the Layout grids are sized like before M5 (18 to 34 px per cell, side by side, shrinking rather than wrapping); the item card column over the whole sheet stays. Replaces the 64 px choice and M11.

- **Character resistances under its statistics** (user decision, 2026-12-14, "to save some room"): in the Character block, the Resistances table goes under the Statistics table, in the same sub-column; Others stays in the next sub-column (two sub-columns instead of three).

- **Defense and damage of the mercenary** (user request, 2026-12-14: "add the defense and the damage of the mercenary; for the damage, as in the game, the text in the colour of the damage type (green for poison for example); a tooltip with more information on the composition of the damage; the same tooltip for the defense"): in the Mercenary block, its defense and its damage, with items, as the game's mercenary panel computes them (formulas from `hireling.txt` `Defense`, `Def/Lvl`, `Dmg-Min`, `Dmg-Max`, `Dmg/Lvl`, the items it wears and its strength / dexterity; each rule with its source or "deduced from the game", to be checked against the game's mercenary panel). One damage line per type (physical, then fire, cold, lightning, poison, magic), "min–max" in the game's colour of the type; hovering the defense or a damage line shows its composition (`StatSources` pattern: one line per source, a total). Orchestrator choices (user request "several agents"): three developers in parallel, damage (M15a) and defense (M15b) in the backend, the display (M16), from a DTO fixed beforehand: `MercenaryStats.defense: { base, withItems, sources: SourceLine[] }` (kind `dexterity` added to `SourceLine`), `MercenaryStats.damage: DamageLine[]`, `DamageLine { kind: physical|fire|cold|lightning|poison|magic, min, max, seconds (poison, else null), sources: DamageSourceLine[] }`, `DamageSourceLine { kind: base|item|ownSetBonus|setBonus|percent|strength|dexterity|rounding, name, pieces, min, max }`.

- **One damage line** (user decision, 2026-12-14: "one single damage line"): the mercenary's damage is one "Damage" row; its value is the total of every type, "min–max" (sum of the minimums and of the maximums, poison counted with its total over its duration; then "grouped, not separated": user's answer "one total, one tooltip"); hovering it shows one detail block with, for each type, its name and its "min–max" in the colour of its type, then its sources, and a final total.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.3, merge commit db59f24. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
