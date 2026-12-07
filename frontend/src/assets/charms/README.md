Images des charmes : petit charme (`cm1`, 1×1), grand charme (`cm2`, 1×2), charme géant (`cm3`, 1×3).

- `smallcharm01`–`03`, `mediumcharm01`–`03`, `largecharm01`–`03` : les trois variantes d'image de chaque taille.
  La variante d'un charme est lue dans la sauvegarde (`graphic`, de 0 à 7) et choisit l'image (`CHARM_VARIANTS` dans
  `itemIcons.ts`, indice `graphic % 3`). Ordre vérifié sur une capture du jeu : petit charme 0 → 01, 1 → 02, 2 → 03 ;
  charme géant 0 → 03, 1 → 02, 2 → 01. Grand charme : ordre 01, 02, 03 supposé, non vérifié.
- `index.json` (`uniques`) : image propre des charmes uniques, par identifiant d'unique (`uniqueId`, colonne `*ID`
  de uniqueitems.txt) : Annihilus, Hellfire Torch, Gheed's Fortune et les charmes Sunder (et leurs versions Latent et Renewed).
  Gheed's Fortune prend `largecharm03`, comme dans le jeu.

Source : diablo2.io (`/styles/zulu/theme/images/items/<nom>_graphic.png`). La page demandée
(https://diablo-archive.fandom.com/wiki/Charms_(Diablo_II)) est protégée par une vérification Cloudflare et n'a pas
été utilisée.

Ces images sont des visuels du jeu Diablo II: Resurrected © Blizzard Entertainment.
