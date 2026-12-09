# D2R Save Manager — v0.17

Gestionnaire local des sauvegardes de **Diablo II: Resurrected**, sous Windows.

Il lit vos personnages et vos coffres partagés, et vous permet de :
- retrouver n'importe quel objet en quelques frappes ;
- ranger les personnages dont vous ne vous servez plus, sans risque pour vos sauvegardes ;
- copier vos sauvegardes automatiquement, avec un envoi facultatif vers un dépôt git.

L'application tourne entièrement sur votre machine, dans votre navigateur, et n'écoute que sur `127.0.0.1`. **Elle ne modifie jamais le contenu d'une sauvegarde** : elle les lit, les déplace et les copie, rien de plus.

## Sommaire

- [Ce que fait l'application](#ce-que-fait-lapplication)
- [Installation](#installation)
- [Premiers pas](#premiers-pas)
- [Utilisation](#utilisation)
- [Réglages et données](#réglages-et-données)
- [Limites connues](#limites-connues)
- [Développer](#développer)
- [Migration vers Rust (en cours)](#migration-vers-rust-en-cours)
- [Documentation](#documentation)
- [Historique des versions](#historique-des-versions)
- [Sources et licences](#sources-et-licences)

## Ce que fait l'application

La liste complète et numérotée des exigences est dans la [spécification fonctionnelle](doc/fonctionnel/specification-fonctionnelle.md).

**Personnages**
- **Cartes :** portrait et couleur de la classe, niveau, Hardcore (et mort), Ladder, Reign of the Warlock, nombre d'objets, date de dernière partie, or porté et or du coffre personnel.
- **Filtres et tri :** filtre par classe et par nom, tri par nom, niveau ou date.
- **Fiche d'un personnage :** objets regroupés par emplacement (équipement, mercenaire, inventaire, ceinture, cube, coffre, cadavre, golem).
- **Layout comme dans le jeu :** poupée d'équipement avec les deux jeux d'armes, mercenaire, inventaire 10 × 4 et coffre personnel 10 × 10. Chaque objet y est à sa taille et à sa place réelles.
- **Mules :** un personnage dont le nom correspond à un motif réglable (`^(Mule|Toto)` par défaut) est une mule. Elle est rangée à part, et sa fiche montre sa place libre : les cases libres, et combien d'objets de chaque taille (1×1 à 2×4) y tiennent encore. Le filtre **Place pour** retrouve les mules où un objet d'une taille donnée tient encore.

**Coffres partagés**
- **Cartes :** tous les `.d2i`, y compris ceux des dossiers d'archive, avec le nombre de runes, de gemmes, de matériaux, d'uniques, d'objets de set et de mots runiques, et l'or.
- **Contenu :** onglets numérotés comme dans le jeu, avec leur grille. L'onglet matériaux de Reign of the Warlock est présenté en trois onglets, **Runes** (de El à Zod), **Gemmes** et **Matériaux**, avec la quantité de chaque pile.

**Objets**
- **Index :** tous les objets de toutes les sauvegardes, personnages actifs et archivés, mercenaires et coffres partagés compris. Les potions ne sont jamais listées ni comptées, mais leurs cases restent occupées dans les layouts.
- **Description comme dans le jeu :**
  - nom, type de base et palier ;
  - défense, durabilité, quantité et niveau requis ;
  - propriétés et bonus de set ;
  - objets sertis, éthéré, châsses ;
  - runes d'un mot runique ;
  - taille dans l'inventaire.
- **Images réelles :**
  - runes, gemmes, matériaux, armes, armures, charmes, anneaux, amulettes et joyaux, dans la variante que le jeu a donnée à chaque exemplaire ;
  - image propre des uniques et des objets de set qui en ont une ;
  - sinon, un pictogramme teinté selon la qualité.
- **Recherche plein texte** avec facettes (qualité, type, type de base, emplacement, éthéré, châsses, propriétaire), tri et pagination. Les exemplaires d'un même unique, d'un même objet de set ou d'un même mot runique sont regroupés sur une ligne.
- **Icônes d'état dans les listes :** éthéré, châsses, résistances, dégâts, vitesses, vie, mana, or et objets magiques trouvés… Elles permettent de comparer les charmes et les bijoux sans ouvrir leur fiche.
- **Sets et uniques :** sous la fiche d'un objet de set, tous les objets du set et qui les possède. Sous un unique, tous ses exemplaires et où ils sont.
- **Navigation :** un nom de personnage ou de coffre est cliquable partout et ouvre sa fiche sur l'objet concerné. La sélection se fait aussi au clavier (↑ ↓).

**Archivage**
- **Dossiers d'archive :** ce sont les sous-dossiers du dossier des sauvegardes. Le jeu ne voit pas les personnages qu'ils contiennent.
- **Déplacement :** par glisser-déposer ou par le menu « Déplacer vers… ». Tous les fichiers d'un personnage partent ensemble.
- **Sécurités :**
  - refus si le jeu tourne, avec possibilité de forcer ;
  - aucun fichier écrasé ;
  - toutes les vérifications avant le premier déplacement ;
  - retour à l'état initial en cas d'erreur.

**Copies et scans**
- **Copies datées (`AAAAMMJJ`) :** au démarrage, pendant le jeu, chaque jour à heure fixe ou sur demande. Seuls les fichiers nouveaux ou modifiés sont copiés, et rien n'est jamais supprimé. Après la copie, un commit et un push du dossier des sauvegardes sont possibles s'il est un dépôt git.
- **Scans :** au démarrage, toutes les 10 minutes (réglable) et en continu pendant que le jeu tourne. Une partie sauvegardée apparaît en 2 à 4 secondes, et l'interface se recharge d'elle-même.
- **Historiques :** les copies et les scans ont chacun leur historique, consultable dans l'interface.

**Langues**
- **Deux réglages indépendants, en français ou en anglais :** la langue de l'interface (français par défaut) et celle des objets (anglais par défaut, comme dans le jeu). Les textes des objets viennent des fichiers de langue du jeu.

## Installation

### Windows : le setup (recommandé)

Téléchargez `D2RSaveManager-setup-<version>.exe` depuis les [releases GitHub](https://github.com/Eikoo33/D2RSaveManager/releases) et lancez-le.

Il n'y a rien d'autre à installer : Java et git sont embarqués. L'application s'installe comme **service Windows** : elle démarre avec la machine et redémarre seule après un plantage. Le setup vous demande :
- le dossier d'installation ;
- le dossier des sauvegardes et le port, 8080 par défaut ;
- la langue de l'interface et celle des objets ;
- l'intervalle des scans, le scan en continu pendant le jeu et le motif des mules ;
- la base de données : H2 embarquée par défaut, ou PostgreSQL, MySQL / MariaDB ou SQL Server.

Ouvrez ensuite http://127.0.0.1:8080/, aussi accessible par un raccourci du menu Démarrer.
- **Réinstallation :** elle reprend les valeurs précédentes, sauf le mot de passe de la base.
- **Désinstallation :** elle se lance depuis le menu Démarrer, et vous demande s'il faut garder vos données.

Installation silencieuse, détails du service et construction du setup : [windows-service.md](doc/installation/windows-service.md).

### Depuis les sources

Prérequis : **Java 27** et **Node.js 20+**. Maven n'est pas nécessaire, grâce au wrapper `backend/mvnw`.

```bash
./start.sh            # Linux / WSL
start.cmd             # Windows (non testé)
```

Ouvrez ensuite http://localhost:5173. Le premier lancement compile le backend et installe les dépendances du front. Les suivants ne recompilent que si le code a changé. Ctrl+C arrête tout.

## Premiers pas

1. **Dossier des sauvegardes.** Il est trouvé tout seul (`%USERPROFILE%\Saved Games\Diablo II Resurrected`, ou son équivalent sous WSL). Sinon, choisissez-le dans ⚙ Réglages.
2. **Langues.** Toujours dans ⚙ Réglages : langue de l'interface et langue des objets. La recherche porte sur la langue des objets : cherchez `"all resistances"` en anglais, `"toutes les résistances"` en français.
3. **Mules.** Si vos mules ne s'appellent ni « Mule… » ni « Toto… », adaptez le motif des mules dans ⚙ Réglages. Un motif vide désactive la séparation.
4. **Copies.** Dans l'onglet **Sauvegardes**, activez la copie et choisissez un dossier des copies, **en dehors** du dossier des sauvegardes.

## Utilisation

### Rechercher un objet

| Exemple | Signification |
|---|---|
| `shako` | objets dont un mot commence par « shako » (accents et majuscules ignorés) |
| `fire resist` | les deux termes (ET) |
| `ber \| jah` | l'un ou l'autre (OU) |
| `ring -magic` | exclut « magic » |
| `"faster run/walk"` | expression exacte |

La recherche porte sur :
- le nom, le type de base et la qualité ;
- les propriétés, y compris les bonus de set ;
- les objets sertis ;
- le propriétaire, son emplacement, sa classe et son dossier d'archive.

Les facettes, à gauche, affinent le résultat et donnent le nombre d'objets pour chaque valeur. Quand le type **Charmes** est choisi, une ligne de sous-filtres sépare les petits, grands et géants charmes.

### Archiver un personnage

Faites glisser une ou plusieurs cartes (Maj+clic pour une plage) sur un dossier, ou utilisez « Déplacer vers… ». Pour remettre un personnage dans le jeu, déposez-le sur « Personnages actifs ». Les dossiers se créent, se renomment et se suppriment depuis la barre de gauche ; seul un dossier vide peut être supprimé.

Un personnage `Nom` est fait des fichiers `Nom.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… Ce sont eux qui sont déplacés. Les filtres de butin `.fltr`, communs à tous les personnages, restent en place.

### Copier les sauvegardes, avec git

Chaque copie va dans `<dossier des copies>/AAAAMMJJ`. Les copies d'une même journée mettent à jour le même dossier, et chaque fichier y est écrit en entier ou pas du tout. Les dossiers cachés (`.git`) sont ignorés.

Le dossier des sauvegardes peut être un dépôt git. Avec l'option git, ses changements sont alors commités après chaque copie automatique, puis poussés si la branche suit une branche distante.
- **Message du commit :** il est modifiable. `{date}`, `{time}` et `{trigger}` y sont remplacés.
- **Service Windows :** il tourne sous le compte système, qui n'a pas vos clés. Indiquez alors une **clé SSH** sans phrase de passe dans l'onglet.

Détails : [windows-service.md](doc/installation/windows-service.md#commit--push-des-sauvegardes-git).

### Scans

L'onglet **Scans** règle l'intervalle (0 à 1 440 minutes, 0 = désactivé) et le scan en continu pendant le jeu (0 à 3 600 secondes). Il affiche aussi l'historique des scans, et chaque ligne se déplie sur les personnages et coffres ajoutés, modifiés ou illisibles. Le bouton ⟳ relit les sauvegardes à la demande.

## Réglages et données

Les réglages faits dans l'interface sont enregistrés dans `settings.json` et l'emportent sur les variables d'environnement, qui ne donnent que les valeurs par défaut.

| Emplacement | Contenu |
|---|---|
| `~/.d2r-save-manager/` | lancement depuis les sources : `settings.json`, cache des sauvegardes analysées (`parse-cache.bin`), base H2 (`db/`) |
| `C:\ProgramData\D2RSaveManager\` | service Windows : mêmes fichiers, et les journaux |

Chacun de ces fichiers se supprime sans risque pour les sauvegardes :
- sans le cache, tout est relu au lancement suivant ;
- sans la base, les historiques repartent de zéro.

Le dossier des sauvegardes est choisi dans cet ordre :
1. `D2R_SAVES_DIR` ;
2. le réglage de ⚙ Réglages ;
3. la détection automatique.

| Variable | Rôle | Défaut |
|---|---|---|
| `D2R_SAVES_DIR` | dossier des sauvegardes | détecté |
| `D2R_LANGUAGE` / `D2R_ITEM_LANGUAGE` | langue de l'interface / des objets (`en` ou `fr`) | `fr` / `en` |
| `D2R_SCAN_INTERVAL` | intervalle des scans, en minutes (`0` = désactivé) | `10` |
| `D2R_LIVE_SCAN_SECONDS` | scan en continu pendant le jeu, en secondes (`0` = désactivé) | `2` |
| `D2R_MULE_REGEX` | motif des mules (insensible à la casse ; vide = pas de mules) | `^(Mule\|Toto)` |
| `D2R_BACKUP_ENABLED`, `D2R_BACKUP_DIR` | copie automatique, dossier des copies | `false`, vide |
| `D2R_BACKUP_ON_STARTUP` | copie au démarrage | `true` |
| `D2R_BACKUP_GAME_INTERVAL` | copie pendant le jeu, toutes les N minutes (`0` = aucune) | `30` |
| `D2R_BACKUP_DAILY_TIME` | heure de la copie quotidienne (`HH:mm`, vide = aucune) | `22:00` |
| `D2R_BACKUP_GIT`, `D2R_BACKUP_GIT_MESSAGE`, `D2R_GIT` | commit / push après la copie, modèle du message, exécutable git | `false`, voir [configuration.md](doc/technique/configuration.md), `git` |
| `D2R_DB_URL`, `D2R_DB_USER`, `D2R_DB_PASSWORD` | base de données (URL JDBC, identifiants) | H2 dans `~/.d2r-save-manager/db/d2r` |
| `D2R_H2_CONSOLE` | console web H2 | `false` |
| `PORT` / `FRONT_PORT` | ports du backend / du front (`start.sh`) | `8080` / `5173` |

Liste complète et détails : [configuration.md](doc/technique/configuration.md). Tables de la base : [database.md](doc/technique/database.md).

## Limites connues

- Sauvegardes `.d2s` des versions 97 à 105 (de D2R 1.0 à Reign of the Warlock) et coffres partagés `.d2i`.
- Les bonus des gemmes et des runes serties ne sont pas ajoutés aux propriétés de l'objet parent. Les objets sertis sont listés à part, et les mots runiques affichent bien leurs propres propriétés.
- Le niveau requis tient compte de la base, des uniques et des sets, pas des affixes magiques ou rares.
- `start.cmd` (Windows natif, depuis les sources) n'a pas été testé. Le setup Windows, lui, l'est.

## Développer

| Partie | Technologies |
|---|---|
| Backend | Java 27, Spring Boot 4.1 (Jackson 3, JPA), H2, Maven (wrapper) : lecture binaire des sauvegardes, description des objets, index en mémoire, archivage, copies, API REST |
| Front | Vue 3.5, TypeScript, Vite 8 : interface, glisser-déposer, i18n en / fr |
| Données du jeu | tables `.txt` et chaînes `.json` de D2R (objets, stats, affixes, uniques, sets, mots runiques, textes en / fr) |
| Setup Windows | Inno Setup 6, WinSW, Java réduit par jlink, MinGit |

```bash
cd backend && ./mvnw spring-boot:run      # API seule, sur http://127.0.0.1:8080/api
cd frontend && npm install && npm run dev  # front seul, sur :5173, /api relayé vers le backend
cd backend && ./mvnw verify               # tests, couverture, mutations et barrières
cd frontend && npm run test:coverage      # tests Vitest, couverture et barrière
```

Le projet est développé en **TDD strict**. Les barrières n'ont pas de seuil ; elles se comparent à des registres versionnés, aujourd'hui vides :
- 100 % des lignes et des branches couvertes (JaCoCo, Vitest) ;
- aucun mutant survivant (PIT).

La CI GitHub les lance à chaque push. Le push d'un tag de version construit le setup et publie la release. Détails : [development.md](doc/developpement/development.md) et [testing.md](doc/developpement/testing.md).

Ne lancez jamais l'application de développement sur vos vraies sauvegardes : utilisez-en une copie (voir [development.md](doc/developpement/development.md)).

## Migration vers Rust (en cours)

Le backend est en cours de réécriture en **Rust**, sur la branche `migration-langage`. Le front Vue est gardé et l'API ne change pas. Objectifs :
- un binaire natif, sans Java ;
- à terme, un client lourd Tauri avec zone de notification.

Les décisions déjà prises :
- **Architecture hexagonale :**
  - les crates `d2r-save` (lecture des sauvegardes) et `d2r-core` (description des objets, recherche) portent le domaine ;
  - `d2r-app` porte les cas d'usage et les ports ;
  - `d2r-infra` et `d2r-http` sont les adaptateurs.
- **Fidélité au Java :** le Rust est comparé au caractère près aux sorties figées du Java (`golden/`).
- **Mêmes barrières :** `cargo xtask verify` réunit le format, les lints, les tests, la couverture des lignes et des branches, les mutations (`cargo-mutants`) et les licences (`cargo deny`).
- **Plus de base de données :** l'application travaille sur un instantané en mémoire. Seuls les historiques des scans et des copies sont gardés, dans `history/scans.json` et `history/backups.json`.
- **Cache en mémoire seulement :** un scan complet de 91 fichiers prend 40 ms.

**État :**
- étapes 0 à 3 faites : golden, squelette et barrières, lecture des sauvegardes, description des objets ;
- étape 4 presque terminée : scan, cache, recherche et requêtes de lecture.

Détail, étapes et décisions : [plan de migration](doc/migration/plan-migration.md).

## Documentation

L'index de la documentation technique est [llm.md](llm.md). Les principaux documents :
- **Fonctionnel :**
  - [spécification fonctionnelle](doc/fonctionnel/specification-fonctionnelle.md) ;
  - [règles métier](doc/fonctionnel/business-rules.md) ;
  - [pistes d'amélioration](doc/fonctionnel/roadmap.md).
- **Technique :**
  - [vue d'ensemble](doc/technique/overview.md) ;
  - [architecture](doc/technique/architecture.md) ;
  - [API REST](doc/technique/api.md) et son [contrat OpenAPI](doc/technique/openapi.yaml) ;
  - [modèle de données](doc/technique/data-model.md) ;
  - [front](doc/technique/frontend.md) ;
  - [base de données](doc/technique/database.md) ;
  - [configuration](doc/technique/configuration.md).
- **Développement :**
  - [développement](doc/developpement/development.md) ;
  - [stratégie de test](doc/developpement/testing.md).
- **Installation :** [setup Windows et service](doc/installation/windows-service.md).
- **Migration :**
  - [plan de migration](doc/migration/plan-migration.md) ;
  - [correspondance exigences → tests](doc/migration/correspondance-exigences-tests.md).
- **Versions :** [historique complet des versions](doc/versions/historique-versions.md).

## Historique des versions

Les trois dernières versions. L'historique complet est dans [historique-versions.md](doc/versions/historique-versions.md).

### 0.17

- **Or.**
  - Fiche personnage : deux pastilles explicites, « Or sur le personnage » et « Or dans le coffre personnel », sur une ligne à part sous les pastilles d'état (Mule, Archivé…).
  - Coffre partagé : pastille « Or dans le coffre » (somme de l'or des onglets du `.d2i`).
- **Cartes des coffres partagés** : pastilles Runes, Gemmes, Matériaux (piles comptées par quantité), Uniques, Sets, Mots runiques et Or, masquées à 0.
- **Fiche personnage** : navigation au clavier (↑ / ↓) dans la liste des objets, comme dans l'onglet Objets, avec défilement pour garder l'objet visible.
- **Tests.** Backend : 234 tests (`GitSync` vérifié quelle que soit la machine, compteurs des coffres partagés sur une sauvegarde de référence). Front : 323 tests.

### 0.16

- **Git intégré au setup Windows.** Le setup embarque MinGit (Git for Windows portable) dans `{app}\git` ; le service l'utilise (`D2R_GIT`), sans git à installer. L'application passe `safe.directory` (dossier des sauvegardes appartenant à l'utilisateur, pas au compte système) et `core.autocrlf=false` (fichiers jamais transformés), et signe le commit « D2R Save Manager » si le dépôt n'a pas d'identité.
- **Clé SSH pour le push** : nouveau champ « Clé SSH (push) » dans l'onglet Sauvegardes (chemin d'une clé privée sans phrase de passe, `gitSshKey`), nécessaire au service Windows, qui n'a pas les clés de l'utilisateur.
- **Interface.**
  - Liste des personnages : boutons **Tout cocher** / **Tout décocher** encadrés, avec icône, regroupés sur leur propre ligne quand une fiche est ouverte.
  - Tous les boutons à texte sont encadrés (« Message par défaut », « Annuler », « Réinitialiser les filtres », exemples de recherche) ; le style discret est réservé aux boutons à icône.
  - Onglet Objets : avec ↑ / ↓, la liste défile pour garder l'objet sélectionné visible.
- **CI** : actions d'artefacts en Node 24 (`upload-artifact@v7`, `download-artifact@v8`).
- **Tests.** Backend : 222 tests ; `GitSync` couvert à 100 % et tous ses mutants tués, `ApiController` testé pour `/api/backup`. Front : 307 tests.

### 0.15.1

- **Release GitHub.** Le dépôt git est en SHA-256, que `actions/checkout` ne sait pas lire : chaque job récupère le code lui-même. `installer/windows/build.sh` sous Git Bash : `MSYS_NO_PATHCONV` ne s'applique plus qu'à l'appel d'Inno Setup (exporté pour tout le script, il empêchait Maven de démarrer). La 0.15 n'a pas eu de release GitHub ; la 0.15.1 est la première publiée par le workflow.

## Sources et licences

D2R Save Manager est distribué sous licence [Apache-2.0](LICENSE) (texte complet dans `LICENSE`, à la racine et dans le dossier d'installation). Les composants tiers gardent leur propre licence, ci-dessous.

Les tables de jeu (`backend/src/main/resources/gamedata`) proviennent de :

- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT) : tables Excel et chaînes de RotW ;
- [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT) : tables de décodage des anciennes versions ;
- [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel) : référence des tables Excel de D2R.

Les icônes des runes viennent de [JudgeHype](https://diablo2.judgehype.com/objets-magiques-runes1/) (converties en PNG à fond transparent), celles des gemmes et des matériaux de [diablo2.io](https://diablo2.io/misc/) (voir `frontend/src/assets/items/README.md`). Les images des armes, armures et objets divers viennent de [diablo2.io](https://diablo2.io/base/) (voir `frontend/src/assets/bases/README.md`), ainsi que celles des charmes, anneaux, amulettes et joyaux et les images propres des uniques et des objets de set (voir `frontend/src/assets/charms/README.md`, `frontend/src/assets/jewelry/README.md` et `frontend/src/assets/uniques/README.md`). Les portraits des classes sont ceux du jeu, repris de [Maxroll](https://maxroll.gg/d2) (`frontend/src/assets/classes/`).

Le setup Windows embarque [MinGit](https://github.com/git-for-windows/git) (Git for Windows portable, GPLv2 ; licence et sources : `{app}\git\LICENSE.txt` et le dépôt git-for-windows), pour le commit / push des sauvegardes.

Les licences sont incluses dans `gamedata/`. Diablo II: Resurrected est une marque de Blizzard Entertainment. Ce projet n'y est pas affilié.
