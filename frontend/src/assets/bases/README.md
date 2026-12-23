Images of the base items (weapons, armour, shields, class items) and of the miscellaneous items (potions, tomes,
scrolls, keys, quest items) shown in the lists and in the layouts (grids, equipment dolls).

`index.json` maps the code of the item in the game to its image (`cap` → `cap`, `xap` → `cap`…): the exceptional and
elite versions often share the image of the normal item. The codes that already have an icon in `assets/items` (runes,
gems, materials) are not in it. The rings, amulets, charms and jewels, whose image varies from one copy to another, are
in `assets/charms` and `assets/jewelry`. The own images of the uniques and of the sets are in `assets/uniques`. Added
later from the pages of the uniques: Amulet of the Viper (`vip`), Hellforge Hammer (`hfh`), Staff of Kings (`msf`).

Potions absent from diablo2.io, which take the image of a potion of the game (user decision, 2026-12-13, no download):

- `rps` (Small Red Potion) → `healing` and `bps` (Small Blue Potion) → `mana`, because the game gives them the graphic
  of `hpo` / `mpo` (same `invfile` in misc.txt: `invrps`, `invbps`);
- `hpf` (Full Healing Potion) and `rpl` (Large Red Potion) → `superhealing`, `mpf` (Full Mana Potion) and `bpl` (Large
  Blue Potion) → `supermana`, the image of the closest potion (their own graphic, `invrpl` / `invbpl`, is not available
  anywhere).

Without an image (absent from diablo2.io): Elixir (`elx`), Herb, Torch, monster parts (`hrt`, `brz`, `jaw`…), Decoy
Gidbinn, Key to the Cairn Stones, The Golden Bird, The Black Tower Key, Scroll of Knowledge, Uber Ancient Upgrade
Material (`um1`–`um6`). They keep their pictogram.

Source: https://diablo2.io/base/ and https://diablo2.io/misc/ (images `<name>_graphic.png`, renamed without the suffix).
Matched by the English name of the item (page `/base/<name>-tNNNN.html`).

These images are visuals of the game Diablo II: Resurrected © Blizzard Entertainment.
