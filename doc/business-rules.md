# Règles métier et invariants

[← Index](../llm.md)

Règles que le code doit toujours respecter : archivage sans perte, potions masquées, mules, langues, priorité des réglages.

- **Archivage** :
  - un personnage `Nom`, ce sont les fichiers `Nom.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… Ils sont déplacés ensemble ;
  - les `.fltr` restent en place ;
  - aucun écrasement : un conflit de nom bloque toute l'opération ;
  - toutes les vérifications ont lieu avant le premier déplacement, avec retour arrière en cas d'erreur ;
  - le déplacement est refusé si D2R.exe tourne (`GameProcess`, via tasklist), sauf avec `force`.
- **Dossiers d'archive** : sous-dossiers directs du dossier des sauvegardes, avec des noms compatibles Windows ; seul un dossier vide peut être supprimé.
- **Potions** : catégorie `poti` (`HIDDEN_CATEGORIES`). Elles ne sont jamais listées, recherchées ni comptées. Leurs cases occupées sont exposées dans `hiddenCells` pour que le calcul de place libre reste juste.
- **Mules** : un personnage dont le nom correspond à `muleRegex` (insensible à la casse, `^(Mule|Toto)` par défaut ; vide = aucune mule).
- **Ordre de priorité des réglages** : `settings.json` l'emporte sur les variables d'environnement, qui l'emportent sur les défauts. Pour le dossier des sauvegardes uniquement, `D2R_SAVES_DIR` l'emporte sur `settings.json`, qui l'emporte sur la détection automatique de `Saved Games/Diablo II Resurrected`.
- **Limites connues** :
  - les bonus des gemmes et runes enchâssées ne sont pas ajoutés aux propriétés de l'objet parent ;
  - le niveau requis ignore les affixes magiques et rares.
