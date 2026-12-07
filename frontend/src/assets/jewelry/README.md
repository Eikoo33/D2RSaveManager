Images des anneaux (`rin`), amulettes (`amu`) et joyaux (`jew`).

- `ring1`–`ring5`, `amu1`–`amu3`, `jewel01`–`jewel06` : les variantes d'image de chaque type. La variante d'un objet est lue dans la sauvegarde (`graphic`) et choisit
  l'image (`VARIANTS` dans `itemIcons.ts`, indice `graphic % nombre de variantes`). Ordre vérifié sur des captures du
  jeu :
  - joyaux : variante 0 → `jewel01`, … 5 → `jewel06` (rose, bleu, orange, vert, rouge, blanc) ;
  - amulettes : 0 → `amu1` (croix), 1 → `amu2` (soleil), 2 → `amu3` (pentacle) ;
  - anneaux, décalés : 0 → `ring3`, 1 → `ring4`, 2 → `ring5`, 3 → `ring1`, 4 → `ring2`.
- `index.json` (`uniques`) : image imposée à un unique (colonne `invfile` de uniqueitems.txt) : seul Seraph's Hymn
  (`invamu2`). Les autres uniques et les objets de set gardent l'image de leur variante.

Source : diablo2.io (`/styles/zulu/theme/images/items/<nom>_graphic.png`).

Ces images sont des visuels du jeu Diablo II: Resurrected © Blizzard Entertainment.
