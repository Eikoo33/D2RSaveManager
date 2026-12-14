# Mercenary information

> Working file of the feature (branch `feature/mercenary-info`, created from `main` on 2026-12-13). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to `doc/functional/roadmap/archive/`.

**State (2026-12-13): in progress.**

## Goal

The roadmap item "Mercenary information on the character sheet" (user's idea, 2026-12-12): the sheet of a character shows its mercenary's name, type, alive or dead state and experience, next to its level, equipment and statistics already shown.

## Decisions taken

- **Data** (user decision, 2026-12-13): name, type (kind, act, variant), alive or dead, experience (with the progress towards the next level).
- **Layout** (user decision, 2026-12-13, among three proposals): the sheet groups by wearer. A **Character** block (its equipment, its statistics, resistances and other) and a **Mercenary** block (identity card, its equipment, its statistics and resistances), side by side on a wide window, stacked on a narrow one. The Layout section keeps the inventory, the personal stash and the cube. Drag and drop to and from both equipments works as before.
- **Name** (orchestrator choice, 2026-12-13): from the game's string table `mercenaries.json` (D2ItemToolkit, `data/d2r/strings/mercenaries.json`, MIT, like the other string tables), `enUS` / `frFR`, key found from `NameFirst` of the mercenary's row of `hireling.txt` and the name number read in the save, counted from 0 (d2s-rs; the reference saves cannot tell 0 from 1; confirmed in the game by the user on 2026-12-14: Ilda's mercenary is Zanarhi, as shown), in the interface language (`ui`), like the class names.
- **Type** (orchestrator choice, 2026-12-13): the kind (column `Hireling` of `hireling.txt`: Rogue Scout, Desert Mercenary, Iron Wolf, Barbarian…), in the interface language (game string if one exists, otherwise a backend translation), its act (`Act`), the difficulty it was hired in (`Difficulty`: 1 Normal, 2 Nightmare, 3 Hell) and its variant: the name of its skill `Skill2` (game string of `skills.json`: Fire Arrow, Prayer, Holy Freeze, Fire Ball, Stun…; developer's finding, 2026-12-13: `Skill1` is the same for every variant of an act). Kind labels: game strings `DesertMerc` / `Barbarian` of `ui.json`, backend texts for the Rogue Scout ("Éclaireuse rogue") and the Iron Wolf, whose game strings are only in the non-embedded `monsters.json`.
- **Experience** (orchestrator choice, 2026-12-13): the experience points, the experience at the start of the current level and the one of the next level (`Exp/Lvl` of `hireling.txt`, the formula the level already uses), `null` at the maximum level.
- **API** (orchestrator choice, 2026-12-13): `CharacterDetail.mercenary: MercenaryInfo | null` (null without a mercenary or with a type unknown to `hireling.txt`):
  `MercenaryInfo { name, kind, act, difficulty, variant, dead, level, experience, levelExperience, nextLevelExperience }` (`name`, `kind`, `variant`: strings, `variant` empty if the row has no `Skill2`; `name` `?` for a number outside the list; `act`: 1–5; `difficulty`: 1–3; `dead`: boolean; `nextLevelExperience`: number or null).

- **Item card column** (user decision, 2026-12-14): the item card (with its size, set and unique panels) moves to a column of its own on the right of the whole sheet, from the Equipment and statistics block down to the list; the wearer blocks, the Layout and the list take all the width left. The Layout grids grow with that width, cells up to **64 px** (user choice among 48 px, 64 px and no limit; 34 px before); the equipment dolls keep their size.

- **Variant icon** (user decision, 2026-12-14): the mercenary card shows the icon of its variant skill instead of its name; the name is the tooltip of the icon. Icons (orchestrator choice): the game's skill icons from [diablo2.io](https://diablo2.io/skills/) (`/styles/zulu/theme/images/items/<skill>_icon.png`, 100 × 100 PNG), like the other item images, for the 13 `Skill2` skills of `hireling.txt`, in `frontend/src/assets/skills/`; a skill without an image keeps its name as text. API (orchestrator choice): `MercenaryInfo.variantSkill`, the `skill` column of `skills.txt` (language-independent, e.g. `Holy Freeze`; empty if the row has no `Skill2`), next to `variant` (its name in the interface language).

## Increments

| # | Increment | Parts | State |
|---|---|---|---|
| M1 | Backend: dead flag and name number kept by the reader; `mercenaries.json` embedded; `MercenaryInfo` (name, kind, act, difficulty, variant, dead, level, experience bounds) in `CharacterDetail`; golden files, contract, api.md, data-model.md | `d2r-save`, `d2r-core`, `d2r-app`, `d2r-http` | **done** (2026-12-13): dead = bit 16 of the flags, name number kept; `mercenaries.json` (149 names) embedded; `MercenaryIdentity` (name from 0, `?` outside the list; kind: `ui.json` or backend texts; variant `Skill2`; experience bounds through `LevelStep::experience_of`); `Snapshot.mercenaries`; contract and 18 golden files; mutations of the diff: 59 caught, 31 unviable, none missed; runner GATES OK |
| M2 | Front: sheet grouped by wearer (Character block, Mercenary block with its identity card: name, kind, act, difficulty, variant, dead badge, level, experience bar); Layout keeps inventory, stash and cube; en / fr | `frontend` | **done** (2026-12-13): the Statistics block became "Equipment and statistics" (`wearers.*`), Character and Mercenary blocks (3 fr / 2 fr from 1000 px, `@container`), `MercenaryCard`, `CharacterLayout` `part` (replaces `hideEquipment`); 968 tests; the key `stats.mercenary` became unused (removed in M3) |
| M3 | Mercenary card and statistics capped at 460 px (seen at 1440 px: values far from their labels); unused key `stats.mercenary` removed (approved by the user) | `frontend` | **done** (2026-12-13): runner green, 968 tests |
| M4 | User guide: text and screenshots of the sheet (character-sheet, stat-sources, character-layout, mule-space, move-to), PDF | `doc/` | **done** (2026-12-13) |
| M5 | Item card in a right-hand column over the whole sheet; Layout grids as wide as the space left, cells up to 64 px | `frontend` | **done** (2026-12-14): split over two developers in parallel: `.body` grid (card column on every row, left column `minmax(0, 1fr)`) and `GRIDS_MAX_CELL_PX` 64 for `part="grids"` of `CharacterLayout`; runner green on both, 969 tests; checked on screenshots at 1440 and 2400 px |
| M7 | Backend: `MercenaryInfo.variantSkill`; golden files, contract, api.md, data-model.md | `d2r-core`, `d2r-app`, `d2r-http` | in progress |
| M8 | Front: variant icon on the mercenary card (`assets/skills/`), name as its tooltip | `frontend` | in progress |
| M6 | User guide screenshots of the sheet retaken, PDF | `doc/` | to do |
