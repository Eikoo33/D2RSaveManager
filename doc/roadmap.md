# Pistes d'amélioration

Liste des évolutions envisagées (établie le 2026-12-08). Coche une case quand la piste est livrée, et retire-la à la release suivante (elle passe alors dans l'historique des versions du [README](../README.md)).

## Fonctionnalités

- [ ] **Restaurer depuis une copie** : parcourir une copie datée (`AAAAMMJJ`), voir ses personnages et objets, restaurer un personnage avec le déplacement sécurisé de l'archivage (rien d'écrasé, retour arrière en cas d'erreur).
- [ ] **Historique d'un objet ou d'un personnage** à partir de la base (un enregistrement par scan) : où était cet objet hier, quand un objet a été gagné ou perdu, évolution de l'or au fil des scans.
- [ ] **Comparer deux états** (deux copies ou deux scans) : objets apparus, disparus ou déplacés (vérifier un échange entre mules).
- [ ] **Bonus des gemmes et runes serties** ajoutés aux propriétés de l'objet parent (limite actuelle, voir [business-rules.md](business-rules.md)).
- [ ] **Niveau requis** tenant compte des affixes magiques et rares (limite actuelle).
- [ ] **Suivi de collection** (« Holy Grail ») : uniques et sets possédés / manquants, pourcentage.
- [ ] **Export CSV / JSON** du résultat d'une recherche d'objets.

## Interface

- [ ] Fiche d'un personnage joué : la liste des objets tombe à ~0 px de haut sur une fenêtre de 900 px ; lui donner une hauteur minimale.
- [ ] En-tête : le titre « D2R Save Manager » passe sur deux lignes quand la fenêtre est étroite (~1000 px).
- [ ] Icône : variante simplifiée pour 16 / 32 px (onglet du navigateur) ; `.ico` pour le setup Windows et le service.

## Qualité et technique

- [ ] Finir la dette de couverture (état courant : [testing.md](testing.md)) : backend (`SaveLibrary`, `ParseCache`, `ScanScheduler`, `GameProcess`, `Models.OccupiedCells`, `ItemDescriber`, `TextFormat`, `gamedata`, `GameDataConfig`, `D2rSaveManagerApplication`).
- [ ] Étendre les mutations PIT à `persistence/`, `SaveLibrary` et `ItemDescriber` une fois couverts ; ajouter Stryker (mutations) au front.
- [ ] Test de démarrage Spring (beans, Hibernate) pour détecter les ruptures lors des montées de version de Java / Spring / Hibernate (écart à la règle « pas de Spring dans les tests » : à décider).
- [ ] Tester `start.cmd` sous Windows natif (jamais testé d'après le README).
