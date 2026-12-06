# D2R Save Manager — v1.0

Gestionnaire de sauvegardes local pour **Diablo II: Resurrected**. Un backend Java (Spring Boot) lit les fichiers de sauvegarde du jeu et expose une API REST. Une application web (Vue 3) l'interroge pour afficher les personnages, les archiver et rechercher dans tous leurs objets.

L'application tourne uniquement sur votre machine. Elle ne modifie jamais le contenu d'une sauvegarde : elle se contente de lire les fichiers et de les déplacer.

## Sommaire

- [Fonctionnalités](#fonctionnalités)
- [Démarrage](#démarrage)
- [Composition du projet](#composition-du-projet)
- [Structure du dépôt](#structure-du-dépôt)
- [Architecture et fonctionnement](#architecture-et-fonctionnement)
- [Langue](#langue)
- [Archivage : ce qui est déplacé](#archivage--ce-qui-est-déplacé)
- [Syntaxe de recherche des objets](#syntaxe-de-recherche-des-objets)
- [API REST](#api-rest)
- [Formats pris en charge et limites](#formats-pris-en-charge-et-limites)
- [Tests](#tests)
- [Sources et licences](#sources-et-licences)

## Fonctionnalités

**Personnages**
- Liste en cartes : classe, niveau, Hardcore (et mort), Ladder, Reign of the Warlock, nombre d'objets et date de dernière partie.
- Filtre par nom ou classe, tri par nom, niveau, classe ou date.
- Sélection multiple, avec Maj+clic pour sélectionner une plage.
- Panneau de détail : objets regroupés par emplacement (équipement, mercenaire, inventaire, ceinture, cube, coffre, cadavre, golem), infobulle complète, filtre local et fichiers associés.

**Archivage**
- Les dossiers d'archive sont les sous-dossiers du dossier des sauvegardes. Le jeu ne voit pas les personnages qu'ils contiennent.
- Pour déplacer un ou plusieurs personnages, faites-les glisser sur un dossier ou passez par le menu « Move to… ». La restauration se fait de la même façon, vers « Active characters ».
- Tous les fichiers d'un personnage sont déplacés ensemble.
- Les dossiers se créent, se renomment et se suppriment depuis l'interface (suppression des dossiers vides uniquement).
- Sécurités :
  - détection du processus `D2R.exe`, avec possibilité de forcer ;
  - aucun fichier n'est jamais écrasé ;
  - toutes les vérifications ont lieu avant le premier déplacement ;
  - en cas d'erreur, retour à l'état initial.

**Objets**
- Index de tous les objets de toutes les sauvegardes : personnages actifs et archivés, mercenaires, coffres partagés `.d2i`.
- Description identique au jeu : nom (unique, set, rare, magique, mot runique, inférieur, supérieur), type de base, palier (normal, exceptionnel, élite), défense, durabilité, quantité, niveau requis, propriétés, bonus d'ensemble, objets enchâssés, éthéré, sockets.
- Recherche plein texte avec ET, OU, exclusion et expression exacte. Les accents et les majuscules sont ignorés, et un mot recherché trouve les mots qui commencent par lui.
- Filtres à facettes, avec le nombre d'objets pour chaque valeur : qualité, type, emplacement (tous, actifs, archivés), éthéré, nombre minimal de sockets, propriétaire.
- Tri par nom, qualité, propriétaire ou niveau requis.
- Navigation au clavier (↑ ↓) et aperçu de l'objet sélectionné.

**Général**
- Interface en anglais (par défaut) ou en français. Les textes des objets viennent des fichiers de langue du jeu.
- Rafraîchissement automatique : l'interface recharge les données quand les sauvegardes changent sur le disque, par exemple après une partie.
- Indicateur « Game running » et bouton pour relire les sauvegardes.
- Le dossier des sauvegardes est détecté automatiquement (Windows ou WSL) et peut être changé dans les réglages.
- Un seul script lance le backend et le front, et les arrête tous les deux.

## Démarrage

```bash
./start.sh            # Linux / WSL
start.cmd             # Windows
```

Ouvrez ensuite http://localhost:5173. Au premier lancement, le script compile le backend et installe les dépendances du front. Aux lancements suivants, il ne recompile que si le code a changé. Ctrl+C arrête le backend et le front.

Prérequis : **Java 21** et **Node.js 20+**. Maven n'est pas nécessaire, grâce au wrapper `backend/mvnw`. `start.sh` utilise en priorité les outils installés dans `~/.local/opt` (JDK, Maven, Node), puis ceux du PATH.

| Variable | Rôle | Défaut |
|---|---|---|
| `D2R_SAVES_DIR` | Dossier des sauvegardes | auto-détecté |
| `D2R_LANGUAGE` | Langue par défaut (`en` ou `fr`) | `en` |
| `PORT` | Port du backend | 8080 |
| `FRONT_PORT` | Port du front | 5173 |
| `REBUILD=1` | Force la recompilation du backend | – |

Le dossier des sauvegardes est choisi dans cet ordre :

1. la variable `D2R_SAVES_DIR` ;
2. le chemin choisi dans l'écran ⚙ Settings, enregistré dans `~/.d2r-save-manager/settings.json` ;
3. la détection automatique de `%USERPROFILE%\Saved Games\Diablo II Resurrected` (sous WSL : `/mnt/c/Users/*/Saved Games/…`).

Pour développer, on peut lancer le backend et le front séparément :

```bash
cd backend && ./mvnw spring-boot:run      # API sur http://127.0.0.1:8080/api
cd frontend && npm install && npm run dev  # front sur :5173, /api relayé vers le backend
```

## Composition du projet

| Partie | Technologies | Rôle |
|---|---|---|
| **Backend** | Java 21, Spring Boot 4.1, Maven (wrapper 3.3) | Lecture binaire des sauvegardes, description des objets, index de recherche, archivage, API REST sur `127.0.0.1` |
| **Front** | Vue 3.5 (Composition API), TypeScript 5.9, Vite 8 | Interface web : personnages, glisser-déposer, recherche d'objets, réglages, traduction |
| **Données du jeu** | Tables Excel `.txt`, chaînes `.json` de D2R | Codes des objets, statistiques, affixes, uniques, sets, mots runiques, textes en anglais et en français |
| **Scripts** | Bash (`start.sh`), Batch (`start.cmd`) | Compilation à la demande, lancement, arrêt propre des deux processus |

Le front n'a qu'une dépendance d'exécution, Vue. Le backend ne dépend que de Spring Boot Web MVC (avec Jackson). Il n'utilise pas de base de données : tout l'index est gardé en mémoire.

## Structure du dépôt

```
D2RSaveManager/
├── start.sh / start.cmd            # lancement complet (backend + front)
├── README.md
├── backend/                        # application Spring Boot
│   ├── pom.xml, mvnw, mvnw.cmd, .mvn/
│   └── src/
│       ├── main/java/d2r/savemanager/
│       │   ├── D2rSaveManagerApplication.java
│       │   ├── config/             # AppSettings (dossier, langue, settings.json), GameDataConfig
│       │   ├── gamedata/           # chargement des tables du jeu
│       │   │   ├── TxtTable          lecteur des tables Excel tabulées
│       │   │   ├── StringTable       chaînes localisées (en / fr)
│       │   │   ├── CodecTables       tables de décodage propres à chaque version de sauvegarde
│       │   │   ├── GameData          bases, affixes, uniques, sets, mots runiques, stats
│       │   │   └── Language          langue courante (EN / FR)
│       │   ├── parser/             # lecture binaire des fichiers
│       │   │   ├── BitReader, Huffman    flux de bits, codes Huffman des objets
│       │   │   ├── D2sParser             personnages .d2s (v97 à v105)
│       │   │   ├── D2iParser             coffres partagés .d2i
│       │   │   └── ItemParser            objets (qualité, affixes, stats, sockets…)
│       │   ├── describe/           # texte des objets tel qu'affiché en jeu
│       │   │   ├── ItemDescriber         nom, propriétés, bonus de set, niveau requis
│       │   │   └── TextFormat            formats printf/positionnels, accords du français
│       │   ├── library/            # logique métier
│       │   │   ├── SaveLibrary           scan, cache, index et recherche
│       │   │   ├── ArchiveService        déplacement des personnages, gestion des dossiers
│       │   │   ├── SaveFiles             fichiers d'un personnage, validation des noms
│       │   │   ├── GameProcess           détection de D2R.exe (tasklist)
│       │   │   └── Models                DTO renvoyés par l'API
│       │   └── web/                # ApiController (REST), ApiExceptionHandler (erreurs { code, message })
│       ├── main/resources/
│       │   ├── application.properties
│       │   └── gamedata/           # excel/ (tables), strings/ (textes), codec/97, codec/99 (anciennes versions), licences
│       └── test/java/…             # tests unitaires, analyse des vraies sauvegardes
└── frontend/                       # application Vue 3
    ├── index.html, vite.config.ts (proxy /api), tsconfig.json, package.json
    └── src/
        ├── main.ts, App.vue        # en-tête, onglets, bandeaux, notifications, rafraîchissement auto
        ├── api.ts                  # client REST typé
        ├── store.ts                # état global (statut, révision, notifications)
        ├── i18n.ts                 # dictionnaires en / fr, formats de dates et de nombres
        ├── dialogs.ts              # dialogues de confirmation et de saisie, déplacement avec confirmation
        ├── style.css               # thème sombre et couleurs des qualités d'objets
        └── components/
            ├── CharactersView.vue      grille des personnages, sélection, glisser
            ├── FolderSidebar.vue       dossiers (cibles de dépôt), création, renommage, suppression
            ├── CharacterDetail.vue     panneau de détail d'un personnage
            ├── MoveMenu.vue            menu « Move to… »
            ├── ItemsView.vue           recherche, facettes, liste et aperçu des objets
            ├── ItemTooltip.vue         infobulle d'un objet, façon jeu
            ├── SettingsDialog.vue      dossier des sauvegardes et langue
            └── DialogHost.vue          rendu des dialogues
```

## Architecture et fonctionnement

```
 Navigateur (Vue, :5173) ──/api──▶ Vite (proxy) ──▶ Spring Boot (127.0.0.1:8080)
                                                     │
                     ┌───────────────────────────────┼──────────────────────────┐
                     ▼                               ▼                          ▼
               SaveLibrary                     ArchiveService              AppSettings
     scan ▶ parse ▶ describe ▶ index       vérifie ▶ déplace ▶ invalide   dossier + langue
                     │                               │
                     └────────── dossier des sauvegardes (.d2s, .d2i, sous-dossiers) ──┘
```

1. **Scan.** `SaveLibrary` parcourt le dossier racine et ses sous-dossiers directs. Il lit chaque `.d2s` avec `D2sParser` et `ItemParser`, chaque coffre partagé `.d2i` avec `D2iParser`.
2. **Description.** `ItemDescriber` transforme chaque objet en texte, dans la langue courante, à partir des tables du jeu.
3. **Index.** Les objets décrits sont normalisés (accents et majuscules retirés) et indexés en mémoire. Les recherches et les facettes se calculent sur cet instantané.
4. **Cache.** L'instantané est réutilisé pendant quelques secondes, puis le dossier est reparcouru. Seuls les fichiers dont la date ou la taille a changé sont relus ; les autres viennent d'un cache par fichier. Un déplacement, un changement de dossier ou de langue, ou le bouton ⟳ forcent un nouvel instantané. L'empreinte des `.d2s` et `.d2i` (chemin, date, taille) sert de numéro de révision.
5. **Synchronisation.** Le front interroge `/api/status` toutes les 10 secondes. Quand la révision change (par exemple après une partie), les vues se rechargent.
6. **Erreurs.** Toutes les erreurs sont renvoyées au format `{ code, message }`, avec un message dans la langue choisie. Une sauvegarde partiellement illisible reste affichée, avec un avertissement.

## Langue

L'application est en **anglais** par défaut. Pour passer en français : ⚙ Settings → Language → Français.

Ce réglage s'applique à :
- l'interface ;
- les noms et propriétés des objets, tirés des fichiers du jeu ;
- les emplacements ;
- les messages d'erreur.

Il est enregistré dans `~/.d2r-save-manager/settings.json` et l'emporte sur `D2R_LANGUAGE`.

La recherche porte sur les textes de la langue active. On cherchera par exemple `"all resistances"` en anglais et `"toutes les résistances"` en français.

## Archivage : ce qui est déplacé

Un personnage `Nom` est constitué des fichiers `Nom.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map` et `.ma0`, `.ma1`… Ce sont ces fichiers qui sont déplacés. Les filtres de butin `.fltr` sont communs à tous les personnages et restent en place.

Chaque sous-dossier direct du dossier des sauvegardes est un dossier d'archive. Les dossiers cachés, comme `.git`, sont ignorés.

Sécurités :

- Si **D2R.exe est lancé**, le déplacement est refusé, car le jeu pourrait réécrire les fichiers. L'interface propose alors de forcer.
- Aucun fichier n'est écrasé. Un conflit de nom, par exemple un personnage du même nom déjà actif, bloque toute l'opération.
- Toutes les vérifications ont lieu avant le premier déplacement. Si une erreur survient pendant le déplacement, les fichiers déjà déplacés sont remis à leur place.
- Seul un dossier vide peut être supprimé. Les noms de dossiers sont validés pour rester compatibles avec Windows.
- Le serveur n'écoute que sur `127.0.0.1`.

## Syntaxe de recherche des objets

| Exemple | Signification |
|---|---|
| `shako` | objets dont un mot commence par « shako » (accents et majuscules ignorés) |
| `fire resist` | les deux termes (ET) |
| `ber \| jah` | l'un ou l'autre (OU) |
| `ring -magic` | exclut « magic » |
| `"faster run/walk"` | expression exacte |

La recherche porte sur le nom, le type de base, les propriétés, les objets enchâssés et le propriétaire.

## API REST

| Méthode | Route | Description |
|---|---|---|
| GET | `/api/status` | état (dossier, langue, jeu lancé, compteurs, révision) |
| GET / PUT | `/api/settings` | dossier des sauvegardes, langue (`en` / `fr`) |
| POST | `/api/rescan` | relit les sauvegardes |
| GET / POST | `/api/folders` | liste / création des dossiers d'archive |
| PATCH / DELETE | `/api/folders/{nom}` | renommage / suppression (dossier vide) |
| GET | `/api/characters`, `/api/character?folder=&name=` | personnages, détail |
| POST | `/api/characters/move` | `{characters:[{folder,name}], target, createTarget, force}` |
| GET | `/api/stashes`, `/api/stash?id=` | coffres partagés |
| GET | `/api/items?q=&category=&quality=&scope=&owner=&ethereal=&minSockets=&sort=&page=&size=` | recherche d'objets paginée, avec facettes |

## Formats pris en charge et limites

- Sauvegardes `.d2s` des versions 97 à 105 (D2R 1.0 à Reign of the Warlock) et coffres partagés `.d2i`.
- Les bonus apportés par les gemmes et les runes enchâssées ne sont pas ajoutés aux propriétés de l'objet parent. Les objets enchâssés sont listés à part, et les mots runiques affichent bien leurs propres propriétés.
- Le niveau requis tient compte de la base, des uniques et des sets, mais pas des affixes magiques ou rares.
- Le démarrage sous Windows natif (`start.cmd`) n'a pas été testé. Le projet a été validé sous WSL.

## Tests

```bash
cd backend && ./mvnw test
D2R_SAVES_DIR=/chemin/vers/saves ./mvnw test -Dtest=RealSavesTest   # analyse toutes les sauvegardes réelles
```

La version 1.0 a été validée sur un jeu réel de 89 personnages et 3 412 objets, sans aucune erreur de lecture.

## Sources et licences

Les tables de jeu (`backend/src/main/resources/gamedata`) proviennent de :

- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT) : tables Excel et chaînes de RotW ;
- [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT) : tables de décodage des anciennes versions ;
- [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel) : référence des tables Excel de D2R.

Les licences sont incluses dans `gamedata/`. Diablo II: Resurrected est une marque de Blizzard Entertainment. Ce projet n'y est pas affilié.
