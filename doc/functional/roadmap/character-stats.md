# Character statistics and item requirements

> Working file of the feature (developed on the branch `feature/item-move`, user decision of 2026-12-12: it reuses the effective attribute engine of the item move, `d2r-core` `placement::attributes`). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to [archive/](archive/).

**State (2026-12-13): every increment (S1 to S7, and S6d: statistics block above the layout, full width, four sub-columns) done and merged into `feature/item-move`; full check green (`cargo xtask verify --without-mutants` `GATES OK`, front end 905 tests after S6d); visual check of Eikar's sheet on a copy of the reference saves done. Waiting for the user's review; the rules move to their documents and this file to [archive/](archive/) when `feature/item-move` is merged into `main`.**

## Goal

The sheet of a character shows its statistics twice: **base** (the values of the save, without items) and **with its items** (the active items counted as the game counts them). The same for its mercenary. The card of an item shows every requirement to equip it, in red on a character's sheet when the character does not meet it.

## Decisions taken

| Date | Decision |
|---|---|
| 2026-12-12 | **Branch**: the feature stays on `feature/item-move` (user decision), so the existing `placement::attributes` engine (`RG-DEP-08`) is reused and extended |
| 2026-12-12 | **Statistics shown** (user decision): attributes (strength, dexterity, vitality, energy, unused stat and skill points); life, mana and stamina (maximum); resistances (fire, cold, lightning, poison); speeds and find (increased attack speed, faster cast rate, faster hit recovery, faster run/walk, faster block rate, magic find, gold find, damage reduced, damage reduced %, magic damage reduced) |
| 2026-12-12 | **Items counted** (user decision): the rule of `RG-DEP-08` (worn items, inventory charms, own and whole-set bonuses, runes, gems and jewels in sockets, "per level" variants), **with the weapon set that is active**: the active set is the one displayed (I or II, toggle of the sheet). The backend computes both sets; the front end shows the one displayed |
| 2026-12-12 | **Resistances** (user decision): shown for the three difficulties (penalty 0 in Normal, −40 in Nightmare, −100 in Hell), capped at 75 % plus the maximum resistance of the items (never above 95 %) |
| 2026-12-12 | **Skills and auras not counted** (user decision): passive skills, auras (Paladin, act 2 mercenary) and their bonuses are left out; a roadmap item records them for later |
| 2026-12-12 | **Mercenary** (user decision): its statistics too, in this feature: base values of its type and level (`hireling.txt`: life, strength, dexterity, resistances), then with the items it wears (no weapon swap) |
| 2026-12-12 | **Item requirements** (user decision): the card shows the required strength, the required dexterity and the required class, next to the required level that it already shows; on a character's sheet, a requirement the character does not meet (with its items, weapon set displayed) is in red, as in the game |
| 2026-12-12 | **Required strength and dexterity** (choice of the orchestrator, the game's rule): `reqstr` / `reqdex` of the base, −10 when ethereal, then the requirement stat (`item_req_percent`, 91) applied, at least 0; the highest with the requirements of the socketed items |
| 2026-12-12 | **Order and rounding** (S3, deduced from the game by the developer, to confirm): the percent is applied first, `req + req × pct / 100` truncated toward 0 (Reaper's Toll 114 / 89), then −10 when ethereal (ethereal Reaper's Toll 104 / 79); the percent counts the stat 91 of the item, of its runeword and of the jewels in its sockets ("Requirements -15%" jewels lower their holder) |
| 2026-12-12 | **Order of the ethereal reduction kept** (user decision): the requirement percent first, then −10 when ethereal (Reaper's Toll ethereal: 104 / 79), a **hypothesis to check in the game** (roadmap item). **Move warnings aligned** (user decision): the strength and dexterity warnings of the move (`RG-DEP-08`) compare with the complete required strength and dexterity of the item (`DescribedItem.strengthReq` / `dexterityReq`), not `reqstr` / `reqdex` of the base only (S3b) |
| 2026-12-12 | **Layout of the statistics** (user decisions on the S6a proposal): two collapsible blocks "Statistics" and "Mercenary statistics (level N)" at the top of the item card column of the sheet, above the card (the mercenary's collapsed by default, both for a mule), kept; **resistances in three columns Normal / Nightmare / Hell, each cell "with items (base)"**, instead of the difficulty selector of the proposal. **Unreadable save**: `stats` all zero (`vitality`, `energy`, `mana`, `stamina` null) and `mercenaryStats` null (choice of the S5b developer, kept by the orchestrator) |
| 2026-12-13 | **Statistics block moved** (user decisions, replace the placement of S6a): one collapsible "Statistics" block (key `stats`, folded by default for a mule) at the top of the body of the sheet, **above the layout, across the whole width**, not sticky; inside, four sub-columns side by side: **Statistics** (attributes, life, mana, stamina, unused points), **Resistances**, **Others** (speeds, find, reductions), **Mercenary (level N)** (its three tables stacked; absent without a mercenary). The mercenary block loses its own toggle (key `mercenaryStats` dropped). The sub-columns wrap on a narrow window (choice of the orchestrator); a column "Others" with every row at 0 shows a faint dash (choice of the developer); after the visual check, the four sub-columns stay on one line down to a block of about 1000 px, tightened (user decision) |

### Requirements

Written in [functional-specification.md](../functional-specification.md) (S7): `EF-PERS-08` (statistics of the character), `EF-PERS-09` (statistics of the mercenary), `RG-PERS-01` (items counted), `RG-PERS-02` (resistances), `RG-PERS-03` (skills and auras not counted), `RG-PERS-04` (life, mana and stamina) in § 4.2; `EF-OBJ-05` (requirements on the card), `RG-OBJ-03` (unmet requirements in red), `RG-OBJ-04` (required strength and dexterity) in § 4.5; a line in § 7 (known limitations).

## API contract (proposal of the orchestrator)

`DescribedItem` gains:
- `strengthReq: number | null`, `dexterityReq: number | null` (none without requirement);
- `requiredClass: { id: number, name: string } | null` (class identifier as `CharacterInfo.classId`, name in the item language).

`CharacterDetail` gains `stats: CharacterStats` and `mercenaryStats: MercenaryStats | null` (none without a mercenary of known type and experience):

```ts
interface StatValues {
  strength: number; dexterity: number
  vitality: number | null; energy: number | null      // null for the mercenary
  life: number; mana: number | null; stamina: number | null
  resistances: {                                       // [normal, nightmare, hell], capped
    fire: number[]; cold: number[]; lightning: number[]; poison: number[]
  }
  maxResistances: { fire: number; cold: number; lightning: number; poison: number }
  attackSpeed: number; castRate: number; hitRecovery: number; runWalk: number; blockRate: number
  magicFind: number; goldFind: number
  damageReduced: number; damageReducedPercent: number; magicDamageReduced: number
}
interface CharacterStats {
  unusedStatPoints: number; unusedSkillPoints: number
  base: StatValues
  equipped: StatValues[]                               // [weapon set I, weapon set II]
}
interface MercenaryStats { level: number; base: StatValues; equipped: StatValues }  // level: for its item requirements
```

## Increments

| # | Content | Where | State |
|---|---|---|---|
| S1 | Base statistics of the character read from the save: vitality, energy, unused stat and skill points, maximum life, mana and stamina (fixed point, 8 bits of fraction), experience | `d2r-save` | **done** (2026-12-12): `Character.energy`, `vitality`, `unused_stat_points`, `unused_skill_points`, `max_life`, `max_mana`, `max_stamina`, `experience`; current life, mana and stamina (6, 8, 10) ignored; the reference saves confirm that the stored maxima are the base values (level 1: life = `vit` + `hpadd`, mana = `int`, stamina = `stamina` of `charstats.txt`) |
| S2 | Bonus totals of the active items for every stat (not only strength and dexterity), by weapon set (I: slots 4 / 5, II: slots 11 / 12), "per level" variants resolved; character and mercenary | `d2r-core` `placement::attributes` | **done** (2026-12-12): `WeaponSet`, `StatTotals`, `character_totals`, `mercenary_totals`; per level stats by `op` 2 (`StatDef.op`, `op_stat1`); rule in [business-rules.md](../business-rules.md) ("Statistics of a wearer") |
| S3 | Item requirements: required strength, dexterity and class in `DescribedItem` (core, DTO, contract, golden files) | `d2r-core`, `d2r-app`, `d2r-http` | done (2026-12-12): `strengthReq`, `dexterityReq`, `requiredClass { id, name }`; the move warnings aligned in S3b |
| S3b | Move warnings of strength and dexterity against the complete requirements of the item (ethereal, requirement percent, socketed items) | `d2r-core`, `d2r-app` | **done** (2026-12-13): `check_equip` computes the required strength and dexterity from the item and the tables by `describe::required_attributes` (`required_attributes`, also used by the describer), `EquipWarning::Strength` / `Dexterity` carry the complete value; no golden file changed |
| S4 | Card of an item: required strength, dexterity and class shown; in red when a given wearer does not meet them | `frontend` | done (class, dexterity, strength, level in the game's order; prop `wearer` of `ItemTooltip`, unmet in `--red`) |
| S5a | Derived statistics (life, mana, stamina by class from `charstats.txt`, resistances by difficulty, speeds, find, reduction) for the character and the mercenary, without the API | `d2r-core` `statistics` | **done** (2026-12-12): `character_statistics`, `mercenary_statistics`, `StatValues`, `Elements`; `ClassDef` rates of `charstats.txt`; `MercenaryAttributes.life`, `resistances`; reference values in the S5a row of [testing.md](../../development/testing.md) |
| S5b | `CharacterDetail.stats` / `mercenaryStats` (DTO, contract, golden files), mercenary level | `d2r-app`, `d2r-http` | **done** (2026-12-13): DTOs `CharacterStats`, `MercenaryStats` (with `level`), `StatValues` in `d2r-app` `models::statistics`, made from `d2r-core` `statistics` (`MercenaryStatistics.level` added); kept by the snapshot per character; `stats` all 0 (vitality, energy, mana, stamina null) for an unreadable save (choice of the developer); contract `CharacterStats`, `MercenaryStats`, `StatValues`, `DifficultyResistances`; golden files `api/` regenerated (only the two keys added) |
| S6a | Statistics panel of the character sheet (base / with items, weapon set displayed) and of the mercenary, against the contract above (API mocked) | `frontend` | **done** (2026-12-13): `StatsPanel`, blocks "Statistics" and "Mercenary statistics (level N)" at the top of the card column (developed in 4930877, merged with S6b: one `weaponSet` model shared with the wearer, shared test fixture `src/statValues.fixture.ts`) |
| S6b | Unmet requirements in red on the character sheet: the card of an item gets the character as wearer (level, effective strength and dexterity of the weapon set displayed, class), or the mercenary for its items (its level and statistics, no class check) | `frontend` | **done** (2026-12-12): the item card of the sheet (preview of the selected item, the only `ItemTooltip` of the sheet) gets the wearer; `CharacterLayout` exposes `v-model:weapon-set`; `Wearer.classId` nullable |
| S6c | Resistances in three columns Normal / Nightmare / Hell, each cell "with items (base)", instead of the difficulty switch (user decision, 2026-12-12) | `frontend` | **done** (2026-12-13): own table between the main statistics and the bonuses, colour rules on the "with items" value, maximum under the label, base in parentheses at 11 px; key `stats.difficulty` removed |
| S6d | Statistics block above the layout, full width, four sub-columns (decision of 2026-12-13) | `frontend` | **done** (2026-12-13): `StatsPanel` prop `only` (`main` / `resistances` / `others`), sub-columns `.stats-columns` of `CharacterDetail` (`STAT_PARTS`), body grid in three rows; keys `stats.main`, `stats.resistances`, `stats.others` added, `stats.mercenary` reworded ("Mercenary (level N)"); collapse key `mercenaryStats` dropped |
| S7 | Requirements of the feature in the functional specification (`EF-` / `RG-`) | `doc` | **done** (2026-12-12): `EF-PERS-08`, `EF-PERS-09`, `RG-PERS-01` to `RG-PERS-04`, `EF-OBJ-05`, `RG-OBJ-03`, `RG-OBJ-04` (see "Requirements" above); placement of S6d added to `EF-PERS-08` / `EF-PERS-09` on 2026-12-13 |
