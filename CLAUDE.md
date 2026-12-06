# CLAUDE.md

Consignes pour Claude Code dans ce dépôt. La documentation détaillée pour les humains est dans [README.md](README.md). La documentation technique est dans [doc/](doc/), avec un fichier par sujet, indexé par [llm.md](llm.md). Mets à jour le document concerné quand tu changes l'API, le modèle, les règles ou la configuration.

## Projet

D2R Save Manager est un gestionnaire local de sauvegardes de Diablo II: Resurrected.
- **Backend** : Java 21 et Spring Boot 4.1 (Jackson 3, JPA, H2). Il lit les `.d2s` et les `.d2i` en binaire, décrit les objets comme le jeu, les indexe en mémoire, archive les personnages et expose une API REST sur `127.0.0.1:8080`.
- **Front** : Vue 3.5, TypeScript et Vite 8, sur le port 5173. Le proxy `/api` relaie vers le backend.
- **Langues** : le code, les commentaires, le README et l'interface (i18n en / fr) sont en **français**. Réponds à l'utilisateur en français.

## Commandes

```bash
./start.sh                                   # backend + front (compile si besoin), http://localhost:5173
cd backend && mvn -q -B package -DskipTests  # jar : backend/target/d2r-save-manager.jar (ou ./mvnw)
cd backend && mvn -q -B test                 # tests ; RealSavesTest lit D2R_SAVES_DIR en lecture seule
cd frontend && npm run build                 # vue-tsc --noEmit + vite build (c'est la vérification de types)
```

`start.sh` prend en priorité les outils installés dans `~/.local/opt` (jdk-21*, apache-maven-*, node-v*). Si `npm` ou `java` est introuvable dans le shell, ajoute ces dossiers au PATH.

## Règles impératives

- **Ne jamais modifier les vraies sauvegardes** (`/mnt/c/Users/*/Saved Games/Diablo II Resurrected`). Pour tester, utilise une copie des sauvegardes, une base H2 et un `settings.json` temporaires :
  ```bash
  D2R_SAVES_DIR=<copie> PORT=18191 D2R_DB_URL=jdbc:h2:file:<tmp>/d2r \
    java -Dd2r.settings-file=<tmp>/settings.json -jar <copie-du-jar>
  BACKEND_URL=http://127.0.0.1:18191 node node_modules/vite/bin/vite.js --port 5193 --strictPort
  ```
  Lance une **copie** du jar, pour qu'une recompilation ne perturbe pas le processus.
- **Ne tue que les processus que tu as lancés.** Note leurs PID ; l'utilisateur peut avoir l'application ouverte sur 8080/5173.
- **Mets à jour README.md à la fin de chaque tâche** : fonctionnalités, structure, API, selon ce que touche le changement.
- **Ne commite et ne pousse que sur demande.** Le push passe par SSH : `git push git@github.com:Eikoo33/D2RSaveManager.git main <tag>`, car l'HTTPS n'a pas d'identifiants. Les versions sont taguées `1.0`, `1.1`, `1.2`, `1.3`… et le titre du README porte la version.

## Architecture (repères)

- `backend/.../parser/` : lecture binaire (`D2sParser` v97–v105, `D2iParser`, `ItemParser`, Huffman).
- `backend/.../describe/ItemDescriber` : un objet analysé devient un `DescribedItem` (nom, propriétés, set, unique, taille d'inventaire…) dans la langue courante.
- `backend/.../library/SaveLibrary` : scan (cache par fichier), instantané immuable `Snapshot`, index de recherche, regroupement des exemplaires, infos des sets et des uniques. `Models.java` contient tous les DTO de l'API.
- `backend/.../persistence/ScanStore` : recopie chaque scan en base.
- `backend/.../web/ApiController` : routes `/api/*`. Les erreurs sont renvoyées au format `{ code, message }`.
- `frontend/src/` :
  - `api.ts` : types et client REST ;
  - `store.ts` : statut, révision, navigation `openOwner`, `isMule` ;
  - `i18n.ts` : `t()` et les dictionnaires en / fr typés ;
  - `components/` : les vues.

## Conventions et pièges

- **i18n** : chaque clé doit exister en `en` **et** en `fr` (dictionnaires typés, sinon vue-tsc échoue). Utilise `t('clé', { param })`.
- **Deux langues** :
  - `language` (interface) : textes du site (`t()`, `lang`), emplacements, onglets, classes, erreurs (`Language.current`) ;
  - `itemLanguage` (objets) : tout ce que produit `ItemDescriber` et le texte cherché (`itemLang` côté front).
  Dans `SaveLibrary.scan`, `lang` libelle et `itemLang` décrit ; ne les mélange pas.
- **Positions des objets** (`ItemRecord.x/y`) :
  - pour un objet équipé (`location: 'equipped'`), `x` est le numéro d'emplacement : 1 tête, 2 cou, 3 torse, 4 main droite, 5 main gauche, 6 et 7 anneaux, 8 ceinture, 9 pieds, 10 gants, 11 et 12 armes secondaires ;
  - ailleurs, `x/y` sont la colonne et la ligne dans la grille : inventaire 10×4, coffre personnel 10×10, cube 3×4.
- **Potions** (catégorie `poti`, `HIDDEN_CATEGORIES`) : elles ne sont jamais listées ni comptées. Leurs cases occupées sont renvoyées à part, dans `CharacterDetail.hiddenCells`.
- **Mules** : un nom qui correspond à `muleRegex` (réglage, insensible à la casse, `^(Mule|Toto)` par défaut). Côté front, utilise `isMule(name)` / `muleRegex()` de `store.ts`.
- **Clés de regroupement des résultats** : `unique:<id>`, `set:<id>`, `runeword:<nom>`, `item:<id>`.
- **Icônes** :
  - icônes d'état : une règle de plus dans `itemBadges.ts` ;
  - icônes de type : `itemTypeIcons.ts` (vraies images pour les runes, gemmes et matériaux, sinon pictogramme par catégorie).
- **Templates Vue** : la compression des espaces supprime l'espace entre deux éléments inline sur des lignes séparées. Mets `{{ ' ' }}` quand il faut un espace.
- **Vérification visuelle** : une page temporaire `frontend/public/zz-shot.html` affiche l'application dans une iframe et clique dans l'interface, puis Edge headless prend la capture (`--headless=new --screenshot=… --virtual-time-budget=…`). Supprime cette page ensuite. Les transitions CSS restent figées en headless.
