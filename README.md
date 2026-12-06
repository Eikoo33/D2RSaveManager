# D2R Save Manager — v1.4

Gestionnaire de sauvegardes local pour **Diablo II: Resurrected**. Un backend Java (Spring Boot) lit les fichiers de sauvegarde du jeu et expose une API REST. Une application web (Vue 3) l'interroge pour afficher les personnages, les archiver et rechercher dans tous leurs objets.

L'application tourne uniquement sur votre machine. Elle ne modifie jamais le contenu d'une sauvegarde : elle se contente de lire les fichiers et de les déplacer.

## Sommaire

- [Fonctionnalités](#fonctionnalités)
- [Démarrage](#démarrage)
- [Composition du projet](#composition-du-projet)
- [Structure du dépôt](#structure-du-dépôt)
- [Architecture et fonctionnement](#architecture-et-fonctionnement)
- [Base de données](#base-de-données)
- [Scan automatique](#scan-automatique)
- [Langue](#langue)
- [Archivage : ce qui est déplacé](#archivage--ce-qui-est-déplacé)
- [Syntaxe de recherche des objets](#syntaxe-de-recherche-des-objets)
- [API REST](#api-rest)
- [Formats pris en charge et limites](#formats-pris-en-charge-et-limites)
- [Tests](#tests)
- [Historique des versions](#historique-des-versions)
- [Sources et licences](#sources-et-licences)

## Fonctionnalités

**Personnages**
- Liste en cartes avec une icône de tête par classe : classe, niveau, Hardcore (et mort), Ladder, Reign of the Warlock, nombre d'objets et date de dernière partie.
- Filtre par classe (toutes ou une seule) et par nom, tri par nom, niveau ou date.
- Dans « Active characters », deux sections : **Played characters** et **Mules**. Une mule est reconnue à son nom par une expression régulière insensible à la casse, `^(Mule|Toto)` par défaut, soit les noms qui commencent par « Mule » ou « Toto » (⚙ Settings → *Mule pattern*, ou `D2R_MULE_REGEX`). Un motif vide désactive la séparation.
- Menu de gauche : sous « Active characters », les entrées **Played characters** et **Mules** (avec leur nombre) n'affichent que l'une des deux catégories, suivies de **Shared stash**. Déposer un personnage archivé sur l'une d'elles le remet dans le jeu. Un clic n'importe où sur « Active characters » affiche la liste complète et replie ou déplie ces sous-entrées (indiqué par ▾). Ce choix est mémorisé dans le navigateur.
- Sélection multiple, avec Maj+clic pour sélectionner une plage.
- Entrée « Shared stash », sous « Active characters » : tous les coffres partagés (`.d2i`), y compris ceux des dossiers d'archive, signalés par un badge. Un clic ouvre leur contenu, avec un filtre par onglet (tous les onglets sont affichés, même vides, et numérotés comme dans le jeu), une recherche et l'infobulle de chaque objet. Dans le coffre moderne (Reign of the Warlock), l'onglet matériaux est présenté en trois onglets **Runes**, **Gems** et **Materials**, avec l'icône et la quantité de chaque type d'objet et le total de chaque onglet. Les runes sont classées de El à Zod. Les gemmes sont regroupées par sous-catégorie (améthyste, topaze, saphir, émeraude, rubis, diamant, crâne), puis classées par qualité. Les matériaux sont eux aussi regroupés par sous-catégorie (clés, organes, essences et jeton, éclats de Pierre-Monde, statues des Colossaux). Chaque sous-catégorie affiche son propre total. Les piles vides sont ignorées.
- Panneau de détail : objets regroupés par emplacement (équipement, mercenaire, inventaire, ceinture, cube, coffre, cadavre, golem), infobulle complète, filtre local et fichiers associés. Un clic sur le titre d'un emplacement le replie, pour n'afficher que son nom et son nombre d'objets. La ceinture est repliée par défaut, les choix sont mémorisés dans le navigateur, et tout se déplie pendant une recherche.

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
- Les potions (catégorie `poti`) ne sont jamais listées : ni dans le détail des personnages, ni dans les coffres, ni dans la recherche, ni dans les nombres d'objets.
- Description identique au jeu : nom (unique, set, rare, magique, mot runique, inférieur, supérieur), type de base, palier (normal, exceptionnel, élite), défense, durabilité, quantité, niveau requis, propriétés, bonus d'ensemble, objets enchâssés, éthéré, sockets. Pour un mot runique, les icônes des runes s'affichent sous le nom, dans l'ordre des sockets. Sous la fiche de chaque objet (onglet Items, détail d'un personnage, coffre partagé), sa taille dans l'inventaire est indiquée en cases (par exemple « Inventory size: 2 × 4 cells »).
- Objets de set : sous la description de l'objet sélectionné (onglet Items, détail d'un personnage ou d'un coffre), un encadré liste tous les objets du set, avec le nombre d'objets possédés (par exemple « 5 sur 5 possédés »). Pour chaque objet, il indique les personnages ou coffres qui en ont un exemplaire et l'emplacement (équipé, inventaire, coffre, mercenaire…), y compris dans les dossiers d'archive. La composition des sets vient des tables du jeu (`sets.txt`, `setitems.txt`).
- Objets uniques : sous la description de l'objet sélectionné, un encadré liste tous les exemplaires de cet unique (par exemple « 16 copies »), avec le personnage ou coffre qui le détient et l'emplacement, y compris dans les dossiers d'archive. L'exemplaire sélectionné est mis en évidence.
- Recherche plein texte avec ET, OU, exclusion et expression exacte. Les accents et les majuscules sont ignorés, et un mot recherché trouve les mots qui commencent par lui.
- Dans la liste des résultats, les exemplaires d'un même objet unique, d'un même objet de set ou d'un même mot runique (quelle que soit sa base) forment un seul bandeau. Le type de base n'y figure que s'il est commun à tous les exemplaires. Il affiche le nombre d'exemplaires (par exemple « ×5 copies ») et les premiers propriétaires. Un clic sur le bandeau le déplie, montre chaque exemplaire avec son propriétaire et son emplacement, et sélectionne le premier. Un nouveau clic le replie.
- Partout où des objets sont listés (onglet Items, détail d'un personnage, coffre partagé, encadrés des sets et des uniques), chaque objet est précédé de l'icône de son type, teintée selon sa qualité, et suivi de ses icônes d'état. Les runes, gemmes et matériaux ont leur vraie icône. Les autres objets ont un pictogramme original par catégorie (casque, armure, bouclier, gants, bottes, ceinture, arme, anneau, amulette, charme, joyau…), défini dans `frontend/src/itemTypeIcons.ts`. Les petits, grands et charmes géants ont chacun le leur, dont la hauteur suit leur taille dans l'inventaire (1, 2 ou 3 cases).
- Les lignes de résultats n'affichent pas les statistiques des objets, qui restent dans l'aperçu à droite. Elles affichent des icônes d'état : spectre pour un objet éthéré, socket et nombre de sockets quand l'objet en a (le survol indique combien sont remplis). Pour un grand charme, la ligne affiche sa propriété « +1 to … Skills (Classe Only) ». Les bandeaux n'en affichent pas. Ces icônes sont définies comme une liste de règles dans `frontend/src/itemBadges.ts` : une règle de plus suffit pour en ajouter une.
- Noms cliquables : partout où apparaît le nom d'un personnage (lignes et aperçu de l'onglet Items, bandeaux regroupés, encadré des sets), un clic ouvre sa fiche dans l'onglet Characters. Le bon dossier est sélectionné, sa carte est amenée à l'écran et son détail s'ouvre, y compris pour un personnage archivé. Un nom de coffre partagé ouvre de la même façon le coffre. Depuis une ligne de résultats, l'aperçu ou les encadrés des sets et des uniques, le lien (nom et emplacement, par exemple « Shared stash SC · Tab 1 ») sélectionne aussi l'objet. Le coffre s'ouvre sur le bon onglet, et la fiche d'un personnage déplie l'emplacement de l'objet.
- Fiche ouverte : quand on clique sur un personnage ou un coffre partagé, la liste passe sur une seule colonne étroite (300 px) et la fiche occupe tout le reste de la largeur. Fermer la fiche rend la grille de cartes sur plusieurs colonnes.
- Disposition dans la fiche d'un personnage : en haut de la fiche, sur toute sa largeur (au-dessus de la liste des objets et de l'aperçu), un bloc repliable « Layout » reproduit la disposition du jeu en trois panneaux côte à côte, aux cases de même taille. **Equipment** est une poupée d'équipement : tête, amulette, armure, deux mains, gants, anneaux, ceinture, bottes ; les emplacements vides restent visibles sous forme de cadres vides, et des boutons I / II basculent entre les deux jeux d'armes quand le personnage en a un second. **Inventory** est la grille de 10 × 4 cases et **Personal stash** le coffre personnel de 10 × 10 cases. Chaque objet occupe sa taille réelle à sa position réelle, avec l'icône de son type teintée selon sa qualité. Un clic le sélectionne et affiche sa fiche, comme dans la liste.
- Mules : un personnage dont le nom correspond au motif des mules (réglage `muleRegex`) porte un badge **Mule** sur sa carte et dans sa fiche. Au-dessus du layout, un bandeau indique sa place libre : le nombre de cases libres sur 140, réparti entre l'inventaire (sur 40) et le coffre personnel (sur 100), puis le nombre d'objets de chaque taille courante (1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4) qu'on peut encore y ranger. Ce nombre tient compte de la taille réelle et de la position de chaque objet ; chaque taille est comptée seule, par un rangement depuis le coin en haut à gauche. Les potions, jamais listées, occupent quand même leurs cases : elles apparaissent hachurées dans le layout et sont comptées comme prises (champ `hiddenCells` de `GET /api/character`).
- Filtres à facettes, avec le nombre d'objets pour chaque valeur : qualité, type, emplacement (tous, actifs, archivés), éthéré, nombre minimal de sockets, propriétaire.
- Tri par nom, qualité, propriétaire ou niveau requis.
- Navigation au clavier (↑ ↓) et aperçu de l'objet sélectionné.

**Général**
- Interface et objets en français ou en anglais, avec deux réglages indépendants. Par défaut, l'interface est en français et les objets en anglais, comme dans le jeu. Les textes des objets viennent des fichiers de langue du jeu.
- Scan automatique des sauvegardes au démarrage puis toutes les 10 minutes (intervalle réglable, 0 = désactivé). L'interface se recharge d'elle-même quand un scan détecte un changement.
- Chaque scan est enregistré en base de données (H2 embarquée par défaut, autre base configurable), avec un historique des scans.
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
| `D2R_LANGUAGE` | Langue de l'interface par défaut (`en` ou `fr`) | `fr` |
| `D2R_ITEM_LANGUAGE` | Langue des objets par défaut (`en` ou `fr`) | `en` |
| `D2R_SCAN_INTERVAL` | Intervalle du scan automatique en minutes (`0` = désactivé) | `10` |
| `D2R_MULE_REGEX` | Expression régulière (insensible à la casse) qui reconnaît les mules par leur nom ; vide = pas de section Mules. Le réglage enregistré dans `settings.json` l'emporte | `^(Mule\|Toto)` |
| `D2R_DB_URL` | URL JDBC de la base | H2 fichier `~/.d2r-save-manager/db/d2r` |
| `D2R_DB_USER` / `D2R_DB_PASSWORD` | Identifiants de la base | `sa` / vide |
| `D2R_DB_DDL` | Gestion du schéma par Hibernate (`update`, `validate`, `none`…) | `update` |
| `D2R_H2_CONSOLE` | Active la console web H2 | `false` |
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
| **Backend** | Java 21, Spring Boot 4.1, Spring Data JPA (Hibernate), Maven (wrapper 3.3) | Lecture binaire des sauvegardes, description des objets, index de recherche, archivage, scan planifié, API REST sur `127.0.0.1` |
| **Base de données** | H2 2.4 (fichier) par défaut, toute base JDBC possible | Enregistrement des personnages, coffres et objets du dernier scan, historique des scans |
| **Front** | Vue 3.5 (Composition API), TypeScript 5.9, Vite 8 | Interface web : personnages, glisser-déposer, recherche d'objets, réglages, traduction |
| **Données du jeu** | Tables Excel `.txt`, chaînes `.json` de D2R | Codes des objets, statistiques, affixes, uniques, sets, mots runiques, textes en anglais et en français |
| **Scripts** | Bash (`start.sh`), Batch (`start.cmd`) | Compilation à la demande, lancement, arrêt propre des deux processus |

Le front n'a qu'une dépendance d'exécution, Vue. Le backend dépend de Spring Boot Web MVC (avec Jackson), de Spring Data JPA et du pilote H2. La recherche s'appuie sur un index en mémoire, et chaque scan est recopié en base.

## Structure du dépôt

```
D2RSaveManager/
├── start.sh / start.cmd            # lancement complet (backend + front)
├── README.md
├── CLAUDE.md                       # consignes pour Claude Code (commandes, règles, pièges)
├── llm.md                          # index de la documentation technique (pour LLM)
├── doc/                            # documentation technique, un fichier par sujet
│   ├── overview.md, architecture.md, data-model.md, api.md
│   └── business-rules.md, frontend.md, database.md, configuration.md, development.md
├── backend/                        # application Spring Boot
│   ├── pom.xml, mvnw, mvnw.cmd, .mvn/
│   └── src/
│       ├── main/java/d2r/savemanager/
│       │   ├── D2rSaveManagerApplication.java
│       │   ├── config/             # AppSettings (dossier, langue de l'interface, langue des objets, settings.json), GameDataConfig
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
│       │   │   ├── ScanScheduler         scan au démarrage et périodique (intervalle réglable à chaud)
│       │   │   ├── ScanResult, ScanListener   résultat d'un scan et abonnés (persistance)
│       │   │   ├── ArchiveService        déplacement des personnages, gestion des dossiers
│       │   │   ├── SaveFiles             fichiers d'un personnage, validation des noms
│       │   │   ├── GameProcess           détection de D2R.exe (tasklist)
│       │   │   └── Models                DTO renvoyés par l'API
│       │   ├── persistence/        # base de données (JPA)
│       │   │   ├── ScanStore             enregistre chaque scan, réécrit les données si elles ont changé
│       │   │   ├── ScanRun               historique des scans
│       │   │   ├── CharacterEntity, StashEntity, ItemEntity   personnages, coffres, objets
│       │   │   └── ScanRunRepository     requêtes Spring Data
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
        ├── itemIcons.ts            # icônes des runes, gemmes et matériaux par code d'objet
        ├── itemBadges.ts           # icônes d'état des objets (éthéré, sockets…), une règle par icône
        ├── freeSpace.ts            # place libre de l'inventaire et du coffre personnel (cases, objets rangeables)
        ├── itemTypeIcons.ts        # icône du type d'objet : image réelle ou pictogramme de catégorie
        ├── style.css               # thème sombre et couleurs des qualités d'objets
        ├── assets/classes/         # icônes SVG des 8 classes (têtes stylisées, remplaçables)
        ├── assets/items/           # icônes des runes, gemmes et matériaux (nommées par code d'objet)
        └── components/
            ├── CharactersView.vue      grille des personnages, sélection, glisser
            ├── FolderSidebar.vue       dossiers (cibles de dépôt), création, renommage, suppression
            ├── CharacterDetail.vue     panneau de détail d'un personnage
            ├── CharacterLayout.vue     disposition équipement / inventaire / coffre personnel
            ├── FreeSpacePanel.vue      place libre d'une mule (cases et objets qu'on peut encore ranger)
            ├── StashDetail.vue         contenu d'un coffre partagé, par onglet
            ├── MoveMenu.vue            menu « Move to… »
            ├── ItemsView.vue           recherche, facettes, liste et aperçu des objets
            ├── ItemTooltip.vue         infobulle d'un objet, façon jeu (runes des mots runiques)
            ├── SetPanel.vue            objets du set de l'objet affiché et leurs propriétaires
            ├── UniquePanel.vue         exemplaires de l'objet unique affiché et leurs propriétaires
            ├── OwnerLink.vue           nom de personnage ou de coffre cliquable (ouvre sa fiche)
            ├── ItemBadges.vue          icônes d'état d'un objet dans les listes
            ├── ItemTypeIcon.vue        icône du type d'objet, dans toutes les listes d'objets
            ├── ItemSize.vue            taille de l'objet dans l'inventaire, sous sa fiche
            ├── SettingsDialog.vue      dossier des sauvegardes, langues (interface, objets), intervalle du scan, motif des mules
            └── DialogHost.vue          rendu des dialogues
```

## Architecture et fonctionnement

```
 Navigateur (Vue, :5173) ──/api──▶ Vite (proxy) ──▶ Spring Boot (127.0.0.1:8080)
                                                     │
        ┌────────────────────┬───────────────────┼──────────────────────────┐
        ▼                    ▼                   ▼                          ▼
  ScanScheduler ──▶    SaveLibrary          ArchiveService              AppSettings
  (démarrage,   scan ▶ parse ▶ describe   vérifie ▶ déplace ▶ invalide  dossier, langue,
   toutes les N min)     ▶ index               │                        intervalle
                       │        │              │
                       │        └──▶ ScanStore ──▶ base H2 / JDBC (JPA)
                       └────────── dossier des sauvegardes (.d2s, .d2i, sous-dossiers) ──┘
```

1. **Scan.** `SaveLibrary` parcourt le dossier racine et ses sous-dossiers directs. Il lit chaque `.d2s` avec `D2sParser` et `ItemParser`, chaque coffre partagé `.d2i` avec `D2iParser`.
2. **Description.** `ItemDescriber` transforme chaque objet en texte, dans la langue des objets, à partir des tables du jeu. Les emplacements et les onglets sont libellés dans la langue de l'interface.
3. **Index.** Les objets décrits sont normalisés (accents et majuscules retirés) et indexés en mémoire. Les recherches et les facettes se calculent sur cet instantané.
4. **Déclenchement.** Un scan a lieu au démarrage (`STARTUP`), toutes les N minutes (`SCHEDULED`, 10 par défaut), sur le bouton ⟳ (`MANUAL`), et après un déplacement ou un changement de dossier ou de langue (`CHANGE`). Entre deux scans, l'API sert l'instantané en mémoire. Seuls les fichiers dont la date ou la taille a changé sont relus ; les autres viennent d'un cache par fichier. L'empreinte des `.d2s` et `.d2i` (chemin, date, taille) sert de numéro de révision.
5. **Persistance.** `ScanStore` enregistre chaque scan dans `scan_run`. Si l'empreinte, le dossier ou la langue diffèrent du dernier enregistrement, les tables `save_character`, `shared_stash` et `item` sont entièrement remplacées dans une même transaction. Sinon, rien n'est réécrit. Une erreur de base est journalisée sans bloquer l'application.
6. **Synchronisation.** Le front interroge `/api/status` toutes les 10 secondes. Quand un scan change la révision (par exemple après une partie), les vues se rechargent.
7. **Erreurs.** Toutes les erreurs sont renvoyées au format `{ code, message }`, avec un message dans la langue choisie. Une sauvegarde partiellement illisible reste affichée, avec un avertissement.

## Base de données

Par défaut, les données sont enregistrées dans une base **H2 embarquée** : `~/.d2r-save-manager/db/d2r.mv.db`. Le schéma est créé et mis à jour automatiquement par Hibernate.

| Table | Contenu |
|---|---|
| `scan_run` | un enregistrement par scan : date, durée, déclencheur, dossier, langue, empreinte, `changed`, nombre de personnages, coffres, objets et erreurs. Seuls les 2 000 derniers scans sans changement sont conservés. |
| `save_character` | personnages du dernier scan ayant changé quelque chose : dossier, classe, niveau, HC, ladder, version, or, fichiers, erreur |
| `shared_stash` | coffres partagés `.d2i` |
| `item` | objets : propriétaire, emplacement, code, nom, base, qualité, éthéré, sockets, niveau requis, propriétés (une par ligne), et description complète en JSON. Les noms et propriétés sont dans la langue active au moment du scan. |

Consulter la base : lancez avec `D2R_H2_CONSOLE=true ./start.sh`, puis ouvrez http://localhost:8080/h2-console. Elle est désactivée par défaut, car elle permet d'exécuter n'importe quelle requête depuis le navigateur. Elle demande l'URL JDBC `jdbc:h2:file:~/.d2r-save-manager/db/d2r` (avec le chemin complet si `~` n'est pas reconnu), l'utilisateur `sa` et un mot de passe vide. Comme H2 en mode fichier n'accepte qu'un processus à la fois, utilisez la console intégrée tant que l'application tourne. L'historique des scans est aussi exposé par `GET /api/scans`.

Utiliser une autre base, par exemple PostgreSQL :

1. ajoutez son pilote JDBC dans `backend/pom.xml`, par exemple `org.postgresql:postgresql` en scope `runtime` ;
2. lancez avec `D2R_DB_URL=jdbc:postgresql://localhost:5432/d2r`, `D2R_DB_USER=…` et `D2R_DB_PASSWORD=…`.

Tous les réglages `spring.datasource.*` et `spring.jpa.*` de Spring Boot sont utilisables (fichier `application.properties`, variables d'environnement, `--spring.datasource.url=…`).

## Scan automatique

L'intervalle se règle dans ⚙ Settings → *Automatic scan of the saves*, de 0 à 1 440 minutes, 0 désactivant le scan automatique. Le changement s'applique immédiatement, sans redémarrage. Il est enregistré dans `settings.json`, qui l'emporte sur `D2R_SCAN_INTERVAL`. Le survol du bouton ⟳ affiche la date du dernier scan et celle du prochain.

## Langue

Par défaut, l'interface est en **français** et les objets en **anglais**. Deux réglages indépendants, dans ⚙ Réglages, choisissent le français ou l'anglais.

- **Interface language** (langue de l'interface) s'applique :
  - aux textes du site ;
  - aux emplacements, aux onglets des coffres et aux noms de classes ;
  - aux messages d'erreur.
- **Item language** (langue des objets) s'applique aux noms, types, propriétés et bonus de set des objets, tirés des fichiers de langue du jeu. Elle s'applique aussi au texte sur lequel porte la recherche.

On peut ainsi garder les noms d'objets anglais, ceux du jeu et des sites de référence, avec une interface en français, ou tout passer dans la même langue.

Les deux réglages sont enregistrés dans `~/.d2r-save-manager/settings.json` (`language` et `itemLanguage`). Ils l'emportent sur `D2R_LANGUAGE` et `D2R_ITEM_LANGUAGE`. Sans langue des objets enregistrée, par exemple avec d'anciens réglages, les objets sont en anglais.

La recherche porte sur les textes de la langue des objets. On cherchera par exemple `"all resistances"` en anglais et `"toutes les résistances"` en français. Les exemples proposés dans l'onglet Items suivent cette langue.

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
| GET | `/api/status` | état (dossier, `language`, `itemLanguage`, jeu lancé, compteurs, révision, dernier et prochain scan) |
| GET / PUT | `/api/settings` | dossier des sauvegardes, `language` (interface) et `itemLanguage` (objets), `en` ou `fr`, `scanIntervalMinutes`, `muleRegex` |
| POST | `/api/rescan` | relit les sauvegardes et enregistre le scan |
| GET | `/api/scans` | historique des 50 derniers scans |
| GET / POST | `/api/folders` | liste / création des dossiers d'archive |
| PATCH / DELETE | `/api/folders/{nom}` | renommage / suppression (dossier vide) |
| GET | `/api/characters`, `/api/character?folder=&name=` | personnages, détail (objets ; pour les objets équipés, `x` = numéro d'emplacement ; `hiddenCells` = cases prises par les potions) |
| POST | `/api/characters/move` | `{characters:[{folder,name}], target, createTarget, force}` |
| GET | `/api/stashes`, `/api/stash?id=` | coffres partagés |
| GET | `/api/set?key=` | objets d'un set (`setKey` d'un objet) et leurs propriétaires |
| GET | `/api/unique?id=` | exemplaires d'un objet unique (`uniqueId` d'un objet) et leurs propriétaires |
| GET | `/api/items?q=&category=&quality=&scope=&owner=&ethereal=&minSockets=&sort=&page=&size=` | recherche d'objets paginée, avec facettes ; `entries` regroupe les exemplaires d'un même unique, objet de set ou mot runique, `total` compte les objets et `entryTotal` les lignes |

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

## Historique des versions

### 1.4

- **Fiche d'un personnage.**
  - Elle prend toute la largeur disponible ; la liste des personnages passe alors sur une seule colonne.
  - En haut de la fiche, un bloc repliable **Layout** montre la disposition exacte du jeu : poupée d'équipement avec bascule I / II des jeux d'armes, inventaire (10 × 4) et coffre personnel (10 × 10). Chaque objet est dessiné à sa taille et à sa position réelles, et un clic le sélectionne.
  - Les objets équipés renvoient désormais leur numéro d'emplacement dans `x`.
- **Mules.**
  - Badge **Mule** sur la carte et dans la fiche.
  - Bandeau de place libre : cases libres sur 140, réparties entre l'inventaire et le coffre personnel, et nombre d'objets rangeables par taille (1×1 à 2×4).
  - Les potions, jamais listées, comptent quand même comme cases prises et apparaissent hachurées. Nouveau champ `hiddenCells` de `GET /api/character`.
- **Objets uniques.** Sous la description d'un unique, un encadré liste tous ses exemplaires et leurs propriétaires. Nouvelle route `GET /api/unique?id=`.
- **Regroupement.** Les mots runiques sont regroupés comme les uniques et les objets de set. Les bandeaux n'affichent plus de statistiques.
- **Icônes.**
  - Icône du type d'objet partout où des objets sont listés, avec des icônes distinctes pour les petits, grands et charmes géants.
  - Icônes d'état extensibles par règles : éthéré, nombre de sockets, compétence « +1 to … » des charmes géants.
- **Taille dans l'inventaire.** Elle s'affiche sous la fiche de chaque objet.
- **Liens vers les coffres.** « Shared stash · Tab N » est cliquable et ouvre le bon onglet, avec l'objet sélectionné.
- **Langues séparées.** La langue de l'interface (`language`) et celle des objets (`itemLanguage`, qui sert aussi à la recherche) se règlent séparément. Par défaut, l'interface est en français et les objets en anglais. Nouvelle variable `D2R_ITEM_LANGUAGE`.
- **Documentation.**
  - `CLAUDE.md` : consignes pour Claude Code.
  - `llm.md` : index de la documentation technique.
  - `doc/` : un fichier par sujet (architecture, modèle de données, API, règles métier, front, base, configuration, développement).

### 1.3

- **Mules.** Dans « Active characters », les personnages sont répartis en deux sections, **Played characters** et **Mules**.
  - Une mule est reconnue à son nom par une expression régulière insensible à la casse : `^(Mule|Toto)` par défaut.
  - Le motif se règle dans ⚙ Settings → *Mule pattern* ou avec `D2R_MULE_REGEX`. Il est vérifié avant d'être enregistré, et un motif vide désactive la séparation.
- **Menu de gauche.** Sous « Active characters » : **Played characters**, **Mules** (avec leur nombre) et **Shared stash** (anciennement « Stash »).
  - Déposer un personnage archivé sur Played characters ou Mules le remet dans le jeu.
  - Un clic n'importe où sur « Active characters » replie ou déplie ces sous-entrées, et ce choix est mémorisé.
- **Objets de set.** Sous la description d'un objet de set, un encadré liste tous les objets du set, le nombre possédé et, pour chacun, les personnages ou coffres qui l'ont, avec l'emplacement. Nouvelle route `GET /api/set?key=`.
- **Résultats regroupés.** Dans l'onglet Items, les exemplaires d'un même unique ou d'un même objet de set forment un seul bandeau (« ×N copies »), qui se déplie d'un clic. Le regroupement est fait côté serveur : `/api/items` renvoie `entries`, `total` et `entryTotal`.
- **Noms cliquables.** Un nom de personnage, dans l'onglet Items ou l'encadré des sets, ouvre sa fiche dans Characters, archivés compris. Un nom de coffre partagé ouvre le coffre.
- **Mots runiques.** Les icônes des runes s'affichent sous le nom, dans l'ordre des sockets. Les objets sertis sont désormais triés par socket.
- **Détail d'un personnage.** Les emplacements se replient d'un clic sur leur titre. La ceinture est repliée par défaut, et tout se déplie pendant une recherche.
- **Potions.** Elles ne sont plus listées nulle part : détail, coffres, recherche et nombres d'objets.
- **Icônes des runes.** Elles sont converties en PNG à fond transparent.

### 1.2

- **Coffres partagés dans « Characters ».** Une entrée « Stash », sous « Active characters », liste tous les coffres partagés (`.d2i`), actifs et archivés.
  - Un clic ouvre le contenu du coffre dans le panneau de détail : une pastille par onglet avec son nombre d'objets, une recherche et l'infobulle de chaque objet.
  - Tous les onglets sont affichés, même vides, et les onglets normaux sont numérotés comme dans le jeu (la chronique et l'onglet matériaux ne décalent plus la numérotation).
- **Onglets Runes, Gems et Materials.** L'onglet matériaux du coffre moderne (Reign of the Warlock) est lu (une pile par type d'objet) et présenté en trois onglets, avec l'icône, la quantité de chaque type et les totaux.
  - Runes classées de El à Zod.
  - Gemmes regroupées par sous-catégorie (améthyste, topaze, saphir, émeraude, rubis, diamant, crâne), puis classées par qualité.
  - Matériaux regroupés par sous-catégorie : clés, organes, essences et jeton, éclats de Pierre-Monde, statues des Colossaux, potions.
  - Ces lignes ne sont pas cliquables. Les piles vides sont ignorées.
- **Icônes d'objets.** 91 icônes de runes, gemmes et matériaux sont intégrées au projet (`frontend/src/assets/items/`, sources dans son `README.md`).
- **API.** `/api/stashes` indique pour chaque coffre le nombre d'onglets normaux (`normalTabs`) et la présence de l'onglet matériaux (`materialsTab`). `tabCount` compte désormais les onglets affichés.
- **Démarrage.** `start.sh` lance une copie du jar (`.run/`) : recompiler pendant que l'application tourne ne provoque plus d'erreur à l'arrêt.

### 1.1

- **Base de données.** Chaque scan est enregistré via Spring Data JPA, dans une base H2 embarquée par défaut (`~/.d2r-save-manager/db/d2r.mv.db`).
  - Tables : `scan_run`, `save_character`, `shared_stash` et `item`.
  - Les données ne sont réécrites que si les sauvegardes, le dossier ou la langue ont changé, et ce remplacement se fait dans une seule transaction.
  - Toute base JDBC peut remplacer H2 (`D2R_DB_URL`, `D2R_DB_USER`, `D2R_DB_PASSWORD`).
  - Une console H2 est disponible en option (`D2R_H2_CONSOLE=true`).
- **Scan planifié.** Les sauvegardes sont scannées au démarrage, puis toutes les 10 minutes.
  - L'intervalle se règle dans ⚙ Settings, de 0 à 1 440 minutes (0 = désactivé), et s'applique sans redémarrage. Il peut aussi être fixé par `D2R_SCAN_INTERVAL`.
  - Le scan ne se relance plus à chaque requête. Il a lieu au démarrage, à l'intervalle choisi, sur ⟳, et après un déplacement ou un changement de réglage.
  - Nouvelle route `GET /api/scans` (historique des scans). `/api/status` indique désormais le dernier et le prochain scan, affichés au survol de ⟳.
- **Filtre par classe.** Un sélecteur « toutes les classes » ou « une seule classe » affiche le nombre de personnages de chaque classe. Le tri par classe est supprimé et le filtre texte ne porte plus que sur le nom.
- **Icônes de classe.** Huit têtes stylisées en SVG, dessinées pour le projet, sont intégrées au build (`frontend/src/assets/classes/`). Chacune est remplaçable par un fichier du même nom.

### 1.0

Première version :
- liste et détail des personnages ;
- archivage par glisser-déposer, avec ses sécurités ;
- index et recherche plein texte de tous les objets ;
- lecture des `.d2s` v97 à v105 et des `.d2i` ;
- interface en anglais (par défaut) ou en français ;
- lancement en une commande.

## Sources et licences

Les tables de jeu (`backend/src/main/resources/gamedata`) proviennent de :

- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT) : tables Excel et chaînes de RotW ;
- [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT) : tables de décodage des anciennes versions ;
- [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel) : référence des tables Excel de D2R.

Les icônes des runes viennent de [JudgeHype](https://diablo2.judgehype.com/objets-magiques-runes1/) (converties en PNG à fond transparent), celles des gemmes et des matériaux de [diablo2.io](https://diablo2.io/misc/) (voir `frontend/src/assets/items/README.md`).

Les licences sont incluses dans `gamedata/`. Diablo II: Resurrected est une marque de Blizzard Entertainment. Ce projet n'y est pas affilié.
