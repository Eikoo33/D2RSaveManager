# Auras of the mercenary's items

Working file of the feature (branch `feature/mercenary-auras`, started on 2026-12-16). Entry of the [roadmap](../roadmap.md).

## Decisions (user, 2026-12-16)

- **What**: the auras the items the mercenary wears give when equipped (`item_aura`, "Level 12 Conviction Aura When Equipped" of Infinity, Meditation of Insight, Holy Freeze of Doom…), shown on the **Mercenary** tab of the sheet.
- **Only the item auras**: the act 2 mercenary's own aura (its variant) stays in its card, not repeated.
- **Same aura from several items: the levels add up** (user decision, 2026-12-16), for the mercenary **and** for the character: this replaces "the highest of a same aura is kept" of `RG-SKL-02` (2026-12-15). The composition of the level lists each item that gives it.
- **Which items**: those that count for the statistics, the items whose requirements are not met left out (same set of items as the mercenary statistics and as the variant skill level).
- **Layout**: an **"Auras" panel, full width, below the row of the doll and the statistics**, in the style of the "Main" statistics panel; one line per aura: icon (`skillIcon`), name (item language, like the Skills tab) and level; below, the names of the items that give it, each a link (`button.link`) that selects the item on the doll and shows its card in the right column. Panel hidden when the mercenary has no item aura.

## API

`MercenaryInfo.auras`: array, sorted by skill identifier, empty without item aura; each entry:
- `skill`: language-independent identifier (`skill` column of `skills.txt`), for the icon;
- `name`: name of the aura in the item language;
- `level`: sum of the levels of the items;
- `sources`: `SourceLine[]` (kind `item`, name, `itemId`, value), one line per item, adding up to `level`.

## Increments

| # | Content | State |
|---|---|---|
| 1 | `d2r-core`: item auras summed (character), auras of the mercenary's usable items (`mercenary_item_auras`) | done (runner green 2026-12-16, 2207 tests) |
| 2 | `d2r-app` / `d2r-http`: `MercenaryInfo.auras`, golden files, `openapi.yaml` | done (runner green 2026-12-16, 2210 tests) |
| 3 | front end: type `MercenaryAura`, "Auras" panel of the Mercenary tab (`MercenaryAuras`), i18n key `mercenary.auras` | done (runner green 2026-12-16, 1200 tests) |
