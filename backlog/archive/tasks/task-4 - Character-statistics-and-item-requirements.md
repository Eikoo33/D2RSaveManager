---
id: TASK-4
title: Character statistics and item requirements
status: Done
assignee: []
created_date: '2026-12-16T18:59:47Z'
updated_date: '2026-12-16T19:34:41Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-6
dependencies: []
type: feature
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
statistics of the character and its mercenary (base, with items, detail by source), strength, dexterity and class requirements of an item, scroll of every screen in a small window (S18, which covers U5 of the interface fixes); merged into `main` with the item move (896d339).

> Working file of the feature (developed on the branch `feature/item-move`, user decision of 2026-12-12: it reuses the effective attribute engine of the item move, `d2r-core` `placement::attributes`). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to this archive folder.

**State (2026-12-13): S1 to S7 and S6d done and merged into `feature/item-move` (full check green, visual check of Eikar's sheet done). Detail by source of each statistic (request of 2026-12-13, S8 to S11) done: S8 / S9 Rust green (`GATES OK`), S10 front green after the merge (929 tests), visual check of Ilda's tooltip (Tal Rasha's set) on a copy of the saves done. Waiting for the user's review. Comparison with the game (Ilda, Hell): fixes S12 to S15 done and merged (Rust `GATES OK` on the merged result); Eikar's and Lydia's scrolls (bit 7) to confirm in the game.**

### Goal

The sheet of a character shows its statistics twice: **base** (the values of the save, without items) and **with its items** (the active items counted as the game counts them). The same for its mercenary. The card of an item shows every requirement to equip it, in red on a character's sheet when the character does not meet it.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Content | Where | State |
|---|---|---|---|
| S1 | Base statistics of the character read from the save: vitality, energy, unused stat and skill points, maximum life, mana and stamina (fixed point, 8 bits of fraction), experience | `d2r-save` | **done** (2026-12-12): `Character.energy`, `vitality`, `unused_stat_points`, `unused_skill_points`, `max_life`, `max_mana`, `max_stamina`, `experience`; current life, mana and stamina (6, 8, 10) ignored; the reference saves confirm that the stored maxima are the base values (level 1: life = `vit` + `hpadd`, mana = `int`, stamina = `stamina` of `charstats.txt`) |
| S2 | Bonus totals of the active items for every stat (not only strength and dexterity), by weapon set (I: slots 4 / 5, II: slots 11 / 12), "per level" variants resolved; character and mercenary | `d2r-core` `placement::attributes` | **done** (2026-12-12): `WeaponSet`, `StatTotals`, `character_totals`, `mercenary_totals`; per level stats by `op` 2 (`StatDef.op`, `op_stat1`); rule in [business-rules.md](../../doc/functional/business-rules.md) ("Statistics of a wearer") |
| S3 | Item requirements: required strength, dexterity and class in `DescribedItem` (core, DTO, contract, golden files) | `d2r-core`, `d2r-app`, `d2r-http` | done (2026-12-12): `strengthReq`, `dexterityReq`, `requiredClass { id, name }`; the move warnings aligned in S3b |
| S3b | Move warnings of strength and dexterity against the complete requirements of the item (ethereal, requirement percent, socketed items) | `d2r-core`, `d2r-app` | **done** (2026-12-13): `check_equip` computes the required strength and dexterity from the item and the tables by `describe::required_attributes` (`required_attributes`, also used by the describer), `EquipWarning::Strength` / `Dexterity` carry the complete value; no golden file changed |
| S4 | Card of an item: required strength, dexterity and class shown; in red when a given wearer does not meet them | `frontend` | done (class, dexterity, strength, level in the game's order; prop `wearer` of `ItemTooltip`, unmet in `--red`) |
| S5a | Derived statistics (life, mana, stamina by class from `charstats.txt`, resistances by difficulty, speeds, find, reduction) for the character and the mercenary, without the API | `d2r-core` `statistics` | **done** (2026-12-12): `character_statistics`, `mercenary_statistics`, `StatValues`, `Elements`; `ClassDef` rates of `charstats.txt`; `MercenaryAttributes.life`, `resistances`; reference values in the S5a row of [testing.md](../../doc/development/testing.md) |
| S5b | `CharacterDetail.stats` / `mercenaryStats` (DTO, contract, golden files), mercenary level | `d2r-app`, `d2r-http` | **done** (2026-12-13): DTOs `CharacterStats`, `MercenaryStats` (with `level`), `StatValues` in `d2r-app` `models::statistics`, made from `d2r-core` `statistics` (`MercenaryStatistics.level` added); kept by the snapshot per character; `stats` all 0 (vitality, energy, mana, stamina null) for an unreadable save (choice of the developer); contract `CharacterStats`, `MercenaryStats`, `StatValues`, `DifficultyResistances`; golden files `api/` regenerated (only the two keys added) |
| S6a | Statistics panel of the character sheet (base / with items, weapon set displayed) and of the mercenary, against the contract above (API mocked) | `frontend` | **done** (2026-12-13): `StatsPanel`, blocks "Statistics" and "Mercenary statistics (level N)" at the top of the card column (developed in 4930877, merged with S6b: one `weaponSet` model shared with the wearer, shared test fixture `src/statValues.fixture.ts`) |
| S6b | Unmet requirements in red on the character sheet: the card of an item gets the character as wearer (level, effective strength and dexterity of the weapon set displayed, class), or the mercenary for its items (its level and statistics, no class check) | `frontend` | **done** (2026-12-12): the item card of the sheet (preview of the selected item, the only `ItemTooltip` of the sheet) gets the wearer; `CharacterLayout` exposes `v-model:weapon-set`; `Wearer.classId` nullable |
| S6c | Resistances in three columns Normal / Nightmare / Hell, each cell "with items (base)", instead of the difficulty switch (user decision, 2026-12-12) | `frontend` | **done** (2026-12-13): own table between the main statistics and the bonuses, colour rules on the "with items" value, maximum under the label, base in parentheses at 11 px; key `stats.difficulty` removed |
| S6d | Statistics block above the layout, full width, four sub-columns (decision of 2026-12-13) | `frontend` | **done** (2026-12-13): `StatsPanel` prop `only` (`main` / `resistances` / `others`), sub-columns `.stats-columns` of `CharacterDetail` (`STAT_PARTS`), body grid in three rows; keys `stats.main`, `stats.resistances`, `stats.others` added, `stats.mercenary` reworded ("Mercenary (level N)"); collapse key `mercenaryStats` dropped |
| S7 | Requirements of the feature in the functional specification (`EF-` / `RG-`) | `doc` | **done** (2026-12-12): `EF-PERS-08`, `EF-PERS-09`, `RG-PERS-01` to `RG-PERS-04`, `EF-OBJ-05`, `RG-OBJ-03`, `RG-OBJ-04` (see "Requirements" above); placement of S6d added to `EF-PERS-08` / `EF-PERS-09` on 2026-12-13 |
| S8 | Detail by source of the totals and of the statistics: the contribution of each source (base, active item, own set bonus of an item, whole set by its pieces) to each statistic, derived values (life, mana, stamina, resistances: penalty and cap) and rounding included, the lines adding up to the value; character (both weapon sets) and mercenary | `d2r-core` `placement::attributes`, `statistics` | **done** (2026-12-13): `d2r-core` `statistics::character_breakdown` (`[Breakdown; 2]`) / `mercenary_breakdown` (`Option<Breakdown>`): `Breakdown` parallel to `StatValues`, a `Detail` (`Contribution { source, value }`) per statistic; `Source`: `Base`, `Item { index }` (index in `Character.items` / `merc_items`), `OwnSetBonus { index }`, `SetBonus { set_key, pieces }`, `Percent`, `Rounding`, `Penalty`, `Cap`; computed from `placement::attributes::character_detailed_totals` / `mercenary_items_detailed_totals` (`DetailedTotals`: the total and the totals of each source, per level stats resolved per source; the existing totals now taken from it, unchanged); order: base, the items (worn by slot, then the charms), each followed by its own set bonuses (choice of the orchestrator), the whole sets (by their first piece, partial and full bonuses on one line), then percent / rounding, or rounding / penalty / cap for a resistance (`Cap` also for the −100 floor); maximum resistances detailed too (base 75, cap 95); a line at 0 left out; the parts add up to every value of the reference saves (both weapon sets, the mercenary); rule in [business-rules.md](../../doc/functional/business-rules.md) ("Statistics of a wearer") |
| S9 | Detail in the API: `CharacterStats.equippedSources` / `MercenaryStats.equippedSources` (DTO, contract, golden files) | `d2r-app`, `d2r-http` | **done** (2026-12-13): DTOs `StatBreakdown` (the fields of `StatValues` but `maxResistances`, not served; resistances as three lists), `SourceLine { kind, name, pieces, value }`, `SourceKind` (camelCase) in `d2r-app` `models::statistics`, made from the core `Breakdown` by `StatBreakdown::new` with `SourceNames`; `character_scan::statistics` names an item (`item`, `ownSetBonus`) by the `DescribedItem.name` of its record (index in `Character.items`, or offset by their count for `merc_items`) and a set by `ItemDescriber::set_name`, both in the item language; a `None` statistic gives `[]`; an unreadable save gives empty breakdowns (`CharacterStats::default()`, as in S5b); computed once per character at scan time; contract `StatBreakdown`, `DifficultySources`, `SourceLines`, `SourceLine`; golden files `api/` regenerated (only `equippedSources` added) |
| S10 | Tooltip of a value of the statistics block (with items): the lines of its detail, labels of the kinds of line in i18n | `frontend` | **done** (2026-12-13): types `SourceKind`, `SourceLine`, `StatBreakdown`, fields `CharacterStats.equippedSources` / `MercenaryStats.equippedSources` in `api.ts` (fixture `breakdown()`); `StatsPanel` prop `sources`, a value with lines has the `help` cursor (`detailed`) and shows on hover `StatSources` (one line per source in the order received, signed part, base and total unsigned, "%" for a percent statistic, set bonuses in `q-set`, a "Total" line), each resistance cell its own detail, no tooltip for an empty list; `CharacterDetail` passes `equippedSources[weaponSet]` and the mercenary's; keys `stats.source.*` (base, item, ownSetBonus, setBonus, percent, rounding, penalty, cap, total); visual choice in `ui-design.md`; developed in parallel with S9 in a worktree (user request), merged |
| S11 | Functional specification (`EF-PERS-08` / `EF-PERS-09`, rule of the detail) and business rules | `doc` | **done** (2026-12-13): `RG-PERS-05` (detail by source), cited by `EF-PERS-08`; the rule of the computation in [business-rules.md](../../doc/functional/business-rules.md) (S8, S9) |
| S12 | Anya's scrolls read from the quests section of the save, per difficulty | `d2r-save` | **done** (2026-12-13): `Character.anya_scrolls: [bool; 3]` (Normal, Nightmare, Hell), read by `read_quests` (replaces the skip of the `Woo!` section): after the marker, version (4 bytes) and size (2 bytes), then 96 bytes of quest data per difficulty; the "Prison of Ice" word (act 5 quest 3) at offset 74 of each, scroll read = bit 7 (`0x0080`, a quest-specific flag, not bit 0 "completed"); same layout v97 to v105; reference saves: Ilda, Eikar and Lydia three scrolls (bits 7 to 10 set on all three, so the saves alone cannot single out bit 7: Eikar and Lydia to check in the game), the mules none; golden files: `parse/Ilda.d2s.json` added, `api/` regenerated for the new reference save Ilda (character list, counts, item lists; other items unchanged) |
| S13a | `item_stamina_perlevel` (242) not counted in the maximum stamina (nor in its detail) | `d2r-core` | **done** (2026-12-13): `placement::attributes::resolve` leaves 242 unresolved (the totals, so the value and its detail; strength / dexterity unchanged); Ilda as the game shows her (weapon set I, stamina 515); Eikar's stamina 763 / 745 → 668 / 650 (Sandstorm Trek line 105 → 10); developed in parallel in a worktree (user request), merged with S13b |
| S13b | Base resistances raised by 10 per Anya's scroll read, `Quest` line of the detail (after the base) | `d2r-core` | **done** (2026-12-13): `Base.quest_resistance` (10 × scrolls read, character only, 0 for the mercenary) added to every resistance before the penalty, in the base and with items values; maximum resistances unchanged; `Source::Quest` inserted right after `Base` in each resistance of each difficulty, left out at 0; Ilda: base 30 / −10 / −70, Hell with weapon set I fire 64, cold, lightning and poison 75 as the game shows; Eikar and Lydia expectations raised by 30 (capped at 75) |
| S14 | `SourceKind` `quest` in the API (a line `{ kind: 'quest', name: null, pieces: null, value }` in each resistance detail, right after `base`) (contract, golden files) | `d2r-app`, `d2r-http` | **done** (2026-12-13): `SourceKind::Quest` serialized `quest`; `openapi.yaml` enum and descriptions (both copies identical); golden files `api/{en,fr}/character-{Eikar,Lydia,Archive-Lydia}.json` regenerated: base resistances 30 / −10 / −70, with items +30 (capped), a `quest` line of 30 first in every resistance detail, `cap` lines adjusted, mercenaries unchanged |
| S15 | Label of the `quest` line in the tooltip, an i18n key in every language of `LANGUAGES` (en "Anya's quest", fr "Quête d'Anya"; user reminder, 2026-12-13: multilingual), never a text sent by the backend | `frontend` | **done** (2026-12-13): `SourceKind` `quest` (`api.ts`), key `stats.source.quest` in `en.ts` / `fr.ts` ("Anya’s quest", "Quête d’Anya", typographic apostrophe as in `fr.ts`), signed part like the others; developed in parallel in a worktree, merged |
| S16 | Anya's scrolls counted by difficulty: the column of a difficulty counts the scrolls of that difficulty and of the ones before it (base, with items, `quest` line) | `d2r-core`, golden files | **done** (2026-12-13): `Base.quest_resistance: [i64; 3]` from `anya_resistance(anya_scrolls)` (running sum, 10 per scroll read; `[0; 3]` for the mercenary), added per difficulty before the penalty; `Source::Quest` of each difficulty carries its own value, left out at 0; Ilda: base 10 / −20 / −70, Hell with weapon set I unchanged (fire 64, others 75); Eikar and Lydia: Normal and Nightmare lowered by 20 / 10 where not capped; golden files `api/{en,fr}/character-{Eikar,Lydia,Archive-Lydia}.json` regenerated (resistances, `quest` and `cap` lines of Normal and Nightmare only); `openapi.yaml` descriptions updated |
| S17 | Sub-column "Others" of the character without its base column | `frontend` | **done** (2026-12-13): `StatsPanel` with `only: 'others'` renders no base cell and a header with only "With items" (colour rule and hover detail kept); the mercenary's stacked tables (no `only`) keep their base column |
| S18 | Vertical scroll of every screen in a small window: no content out of reach (character sheet first) | `frontend` | **done** (2026-12-13): the character and stash sheets scroll as a whole when statistics + layout + the item list at its 200 px minimum (`--list-min-height`, choice of the developer, to confirm by the user) do not fit, the list keeping its own scroll and the item card staying sticky at the top of the visible part (`.preview-column`, `100cqh`); the left menu scrolls; the other tabs already scrolled (checked, unchanged); unchanged when the window is tall enough; screenshots at 1280×700 and 1920×1080 on a copy of the reference saves |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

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
| 2026-12-13 | **Detail by source** (user decisions: the set bonuses were already counted, the user wants to see them; "détail par objet", "infobulle au survol"): hovering a value of the statistics block (with items) shows its detail, one line per source: the base value, then each active item (its own stats, those of its runeword and of the items in its sockets, by its name), the own set bonuses of a set item on a line of their own ("<item> (set bonus)"), the bonuses of each whole set ("<set> (N pieces)"); the character (each weapon set) and the mercenary |
| 2026-12-13 | **Detail of a derived value** (choices of the orchestrator): life, mana and stamina: per source its flat bonus plus its vitality or energy turned by the rate of the class (quarters), then one line for the percent bonuses of the maximum and one rounding line so the lines add up to the value; per level stats resolved per source, the rounding difference on the rounding line; resistances: per source the raw value, then the penalty of the difficulty and the cap (75 % + maximum of the items, 95 % at most) on lines of their own; a line at 0 is left out, sources ordered as the totals of the items (worn by slot, then the charms, then the whole sets) |
| 2026-12-13 | **Comparison with the game** (user screenshots, Ilda, Hell): strength, dexterity, vitality, energy, life, mana, cast rate, hit recovery, run/walk, magic find, magic damage reduced equal; **resistances** 30 too low (fire 34 instead of 64, poison 63 instead of 75) and **stamina** 91 too high (606 instead of 515) |
| 2026-12-13 | **Anya's scrolls** (user decision): each scroll of resistance of Anya's quest ("Prison of Ice", act 5) read in a difficulty gives +10 to every resistance, in every difficulty; the quests of the three difficulties are read from the save; the **base** resistance counts them (Ilda, three scrolls: Hell −100 + 30 = −70), the penalty of the difficulty stays shown (−100), and the detail shows a line "Anya's quest" ("Quête d'Anya"). **Reference save Ilda** added to `backend/testdata/saves/` (user approval) |
| 2026-12-13 | **Stamina per level** (deduced from the game, one observation: Ilda's Sandstorm Trek, card "+91 Maximum Stamina (Based on Character Level)", the game shows 515 = 483 base + 32 vitality): `item_stamina_perlevel` (242) does not raise the maximum stamina; to confirm with another item |
| 2026-12-13 | **Anya's scrolls by difficulty** (user decision, replaces "in every difficulty" of the decision above): the column of a difficulty counts the scrolls read in that difficulty and the ones before it: Normal +10 (Normal's scroll), Nightmare +20 (Normal and Nightmare), Hell +30 (all three); Ilda, three scrolls: base Normal 10, Nightmare −20, Hell −70 |
| 2026-12-13 | **No base column in "Others"** (user decision): the sub-column "Others" (speeds, find, reductions) of the character shows only the values with items, its base being always 0 |
| 2026-12-13 | **Scroll in a small window** (user request with a screenshot: the bottom of Ilda's sheet, mercenary statistics, cut off with no way to go down): every screen (character sheet, Items, Transfer, Backups, Scans and the others) must let the user reach all its content when the window is too small, with a vertical scroll bar; when the window is large enough, the current behaviour (lists scrolling inside their screen) is kept (choice of the orchestrator) |

#### Requirements

Written in [functional-specification.md](../../doc/functional/functional-specification.md) (S7): `EF-PERS-08` (statistics of the character), `EF-PERS-09` (statistics of the mercenary), `RG-PERS-01` (items counted), `RG-PERS-02` (resistances), `RG-PERS-03` (skills and auras not counted), `RG-PERS-04` (life, mana and stamina) in § 4.2; `EF-OBJ-05` (requirements on the card), `RG-OBJ-03` (unmet requirements in red), `RG-OBJ-04` (required strength and dexterity) in § 4.5; a line in § 7 (known limitations).

### API contract (proposal of the orchestrator)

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

#### Detail by source (S9 / S10, proposal of the orchestrator, 2026-12-13)

`CharacterStats` gains `equippedSources: StatBreakdown[]` (`[weapon set I, weapon set II]`, parallel to `equipped`), `MercenaryStats` gains `equippedSources: StatBreakdown`:

```ts
type SourceKind = 'base' | 'item' | 'ownSetBonus' | 'setBonus' | 'percent' | 'rounding' | 'penalty' | 'cap'
interface SourceLine {
  kind: SourceKind
  name: string | null      // item (item / ownSetBonus) or set (setBonus) name, in the item language; null otherwise
  pieces: number | null    // setBonus only: number of pieces worn
  value: number            // the lines of a statistic add up to its value in `equipped`
}
interface StatBreakdown {
  strength: SourceLine[]; dexterity: SourceLine[]
  vitality: SourceLine[]; energy: SourceLine[]           // [] when the value is null
  life: SourceLine[]; mana: SourceLine[]; stamina: SourceLine[]
  resistances: {                                         // [normal, nightmare, hell]
    fire: SourceLine[][]; cold: SourceLine[][]; lightning: SourceLine[][]; poison: SourceLine[][]
  }
  attackSpeed: SourceLine[]; castRate: SourceLine[]; hitRecovery: SourceLine[]; runWalk: SourceLine[]; blockRate: SourceLine[]
  magicFind: SourceLine[]; goldFind: SourceLine[]
  damageReduced: SourceLine[]; damageReducedPercent: SourceLine[]; magicDamageReduced: SourceLine[]
}
```
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.2, merge commit 896d339. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).

Merged together with the item move (TASK-8), developed on the same branch. S18 (scroll of every screen in a small window) covers U5 (short window) of the interface fixes (TASK-16), which was left for later.
<!-- SECTION:FINAL_SUMMARY:END -->
