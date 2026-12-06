# Front (Vue)

[← Index](../llm.md)

Comportements de l'application web (`frontend/src/`). Composants, état global et conventions.

- **Onglet Characters** :
  - le menu de gauche liste Active characters (avec les vues Played characters / Mules), Shared stash et les dossiers d'archive. Il se replie, et on y dépose des personnages par glisser-déposer ;
  - les cartes portent les badges HC, Ladder, RotW, **Mule** et le nombre d'objets ;
  - quand une fiche est ouverte, la liste passe sur une colonne de 300 px et la fiche prend le reste de la largeur.
- **Fiche personnage** (`CharacterDetail`) :
  - bandeau de place libre pour une mule (`FreeSpacePanel`, calculé par `freeSpace.ts`) ;
  - bloc repliable « Layout » (`CharacterLayout`) : poupée d'équipement sur une grille de 8×7 avec bascule I / II des jeux d'armes, inventaire de 10×4 et coffre personnel de 10×10, chaque objet à sa taille et sa position réelles, potions hachurées ;
  - liste des objets par emplacement, en groupes repliables (la ceinture est repliée par défaut) ;
  - aperçu : `ItemTooltip`, `ItemSize`, `SetPanel`, `UniquePanel`.
- **Coffre partagé** (`StashDetail`) : onglets normaux (vides compris), puis Runes, Gems et Materials avec sous-catégories et piles.
- **Onglet Items** : recherche avec facettes. Les exemplaires d'un même unique, objet de set ou mot runique sont regroupés dans un bandeau dépliable. Chaque ligne a une colonne d'icône de type et des icônes d'état.
- **Navigation** : tout nom de propriétaire est un `OwnerLink`. `openOwner(type, id, itemId?)` ouvre la fiche, sélectionne l'objet et déplie son groupe ou son onglet.
- **i18n** : `t(key, params)` ; chaque clé doit exister en `en` et en `fr`.
