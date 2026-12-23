Images of the charms: small charm (`cm1`, 1×1), large charm (`cm2`, 1×2), grand charm (`cm3`, 1×3).

- `smallcharm01`–`03`, `mediumcharm01`–`03`, `largecharm01`–`03`: the three image variants of each size.
  The variant of a charm is read in the save (`graphic`, from 0 to 7) and chooses the image (`VARIANTS` in
  `itemIcons.ts`, index `graphic % 3`). Order checked on a screenshot of the game: small charm 0 → 01, 1 → 02, 2 → 03;
  grand charm 0 → 03, 1 → 02, 2 → 01. Large charm: order 01, 02, 03 assumed, not checked.
- `index.json` (`uniques`): own image of the unique charms, by unique identifier (`uniqueId`, column `*ID` of
  uniqueitems.txt): Annihilus, Hellfire Torch, Gheed's Fortune and the Sunder charms (and their Latent and Renewed
  versions). Gheed's Fortune takes `largecharm03`, as in the game.

Source: diablo2.io (`/styles/zulu/theme/images/items/<name>_graphic.png`). The requested page
(https://diablo-archive.fandom.com/wiki/Charms_(Diablo_II)) is protected by a Cloudflare check and was not used.

These images are visuals of the game Diablo II: Resurrected © Blizzard Entertainment.
