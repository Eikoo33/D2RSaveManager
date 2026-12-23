Images of the rings (`rin`), amulets (`amu`) and jewels (`jew`).

- `ring1`–`ring5`, `amu1`–`amu3`, `jewel01`–`jewel06`: the image variants of each type. The variant of an item is read
  in the save (`graphic`) and chooses the image (`VARIANTS` in `itemIcons.ts`, index `graphic % number of variants`).
  Order checked on screenshots of the game:
  - jewels: variant 0 → `jewel01`, … 5 → `jewel06` (pink, blue, orange, green, red, white);
  - amulets: 0 → `amu1` (cross), 1 → `amu2` (sun), 2 → `amu3` (pentacle);
  - rings, shifted: 0 → `ring3`, 1 → `ring4`, 2 → `ring5`, 3 → `ring1`, 4 → `ring2`.
- `index.json` (`uniques`): image imposed on a unique (column `invfile` of uniqueitems.txt): only Seraph's Hymn
  (`invamu2`). The other uniques and the set items keep the image of their variant.

Source: diablo2.io (`/styles/zulu/theme/images/items/<name>_graphic.png`).

These images are visuals of the game Diablo II: Resurrected © Blizzard Entertainment.
