# Front (Vue)

[← Index](../llm.md)

Comportements de l'application web (`frontend/src/`). Composants, état global et conventions.

- **Onglet Characters** :
  - le menu de gauche liste Active characters (avec les vues Played characters / Mules), Shared stash et les dossiers d'archive. Il se replie, et on y dépose des personnages par glisser-déposer ;
  - les cartes portent les badges HC, Ladder, RotW, **Mule** et le nombre d'objets ;
  - quand une fiche est ouverte, la liste passe sur une colonne de 300 px et la fiche prend le reste de la largeur.
- **Fiche personnage** (`CharacterDetail`). Pour une mule, la place libre occupe toute la largeur, puis viennent deux colonnes de haut en bas (classe `split` sur `.body`) : à gauche le layout puis la liste, à droite l'aperçu de l'objet, qui commence au niveau du layout. Pour les autres personnages, le layout occupe toute la largeur, puis la liste et l'aperçu sont côte à côte :
  - bandeau de place libre pour une mule (`FreeSpacePanel`, calculé par `freeSpace.ts`) ; chaque taille d'objet est dessinée case par case ; au survol (ou au focus) d'une taille, ses emplacements (`fits[].spots`) sont envoyés par l'événement `highlight` à `CharacterLayout`, qui les dessine en vert foncé, en pointillés (distinct du vert des sets), dans `ItemGrid` (prop `highlight`) ;
  - bloc repliable « Layout » (`CharacterLayout`) : poupée d'équipement sur une grille de 8×7 avec bascule I / II des jeux d'armes, masquée pour une mule (`hideEquipment`), poupée du mercenaire (`EquipmentDoll`, 6×5 : arme, tête, torse, main gauche ; poupée complète si un objet est ailleurs) affichée si le personnage a un mercenaire (`hasMercenary`) ou des objets de mercenaire, sauf pour une mule, inventaire de 10×4 et coffre personnel de 10×10 (panneaux de 18 à 34 px par case, qui passent à la ligne si la colonne est étroite), chaque objet à sa taille et sa position réelles, potions hachurées ;
  - liste des objets par emplacement, en groupes repliables (la ceinture est repliée par défaut, et aussi l'équipement pour une mule ; état mémorisé dans `localStorage`, clé `d2r.collapsedGroups` ou `d2r.collapsedGroups.mule`) ;
  - aperçu : `ItemTooltip` (image de l'objet au-dessus du nom, 28 px par case, ou pictogramme ; 20 px en mode `compact`), `ItemSize`, `SetPanel`, `UniquePanel`.
- **Coffre partagé** (`StashDetail`) : bloc repliable « Layout » avec les onglets normaux en grilles de 10 × 10 (`ItemGrid`, partagé avec `CharacterLayout`), tous ou l'onglet choisi (dans ce cas, deux colonnes de haut en bas : grille puis liste à gauche, fiche de l'objet à droite dès le haut : `singleTabLayout`) ; changer d'onglet désélectionne l'objet ; onglets normaux (vides compris), puis Runes, Gems et Materials avec sous-catégories et piles.
- **Onglet Items** : recherche avec facettes. Pour le type Charms, des sous-filtres Small / Large / Grand Charm (paramètre `code`, liste `SUB_TYPE_CATEGORIES`). Les exemplaires d'un même unique, objet de set ou mot runique sont regroupés dans un bandeau dépliable. Chaque ligne a une colonne d'icône de type et des icônes d'état. L'image d'un objet vient de `itemTypeIcon(code, category, hints)` : `hints` (l'objet lui-même : `graphic`, `uniqueId`, `setItemId`) choisit la variante d'un charme, d'un anneau, d'une amulette ou d'un joyau, ou l'image propre d'un unique ou d'une pièce de set.
- **Navigation** : tout nom de propriétaire est un `OwnerLink`. `openOwner(type, id, itemId?)` ouvre la fiche, sélectionne l'objet et déplie son groupe ou son onglet.
- **i18n** : `t(key, params)` dans la langue de l'interface, `tItem(key, params)` dans la langue des objets (libellés de la fiche d'un objet, `ItemTooltip`) ; chaque clé doit exister en `en` et en `fr`.
