Images des objets de base (armes, armures, boucliers, objets de classe) et des objets divers (potions, tomes,
parchemins, clés, objets de quête) affichées dans les listes et dans les layouts (grilles, poupées d'équipement).

`index.json` associe le code de l'objet dans le jeu à son image (`cap` → `cap`, `xap` → `cap`…) : les versions
exceptionnelles et élites partagent souvent l'image de l'objet normal. Les codes qui ont déjà une icône dans
`assets/items` (runes, gemmes, matériaux) n'y figurent pas. Les anneaux, amulettes, charmes et joyaux, dont l'image
varie d'un exemplaire à l'autre, sont dans `assets/charms` et `assets/jewelry` ; les images propres des uniques et des
sets, dans `assets/uniques`. Ajoutés ensuite depuis les pages des uniques : Amulet of the Viper (`vip`), Hellforge
Hammer (`hfh`), Staff of Kings (`msf`).

Potions absentes de diablo2.io, qui reprennent l'image d'une potion du jeu (décision de l'utilisateur, 2026-12-13,
aucun téléchargement) : `rps` (Small Red Potion) → `healing` et `bps` (Small Blue Potion) → `mana`, car le jeu leur donne
le visuel de `hpo` / `mpo` (même `invfile` dans misc.txt : `invrps`, `invbps`) ; `hpf` (Full Healing Potion) et `rpl`
(Large Red Potion) → `superhealing`, `mpf` (Full Mana Potion) et `bpl` (Large Blue Potion) → `supermana`, image de la
potion la plus proche (leur visuel propre, `invrpl` / `invbpl`, n'est disponible nulle part).

Sans image (absents de diablo2.io) : Elixir (`elx`), Herb, Torch,
parties de monstres (`hrt`, `brz`, `jaw`…), Decoy Gidbinn, Key to the Cairn Stones, The Golden Bird, The Black Tower
Key, Scroll of Knowledge, Uber Ancient Upgrade Material (`um1`–`um6`). Ils gardent leur pictogramme.

Source : https://diablo2.io/base/ et https://diablo2.io/misc/ (images `<nom>_graphic.png`, renommées sans le suffixe).
Correspondance établie par le nom anglais de l'objet (page `/base/<nom>-tNNNN.html`).

Ces images sont des visuels du jeu Diablo II: Resurrected © Blizzard Entertainment.
