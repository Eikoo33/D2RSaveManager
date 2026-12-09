# Plan de migration : backend Rust, puis client lourd Tauri

[← Index](../../llm.md)

> Proposition du 2026-12-08, sur la branche `migration-langage`. Les décisions de cadrage sont prises (§ 7) ; les étapes 0 à 3 sont terminées, l'étape 4 est en cours. Ce plan détaille la piste « Plateforme » de la [roadmap](../fonctionnel/roadmap.md). Ce qui doit être repris est défini par la [spécification fonctionnelle](../fonctionnel/specification-fonctionnelle.md) : chaque exigence `EF-` / `RG-` / `ENF-` est reprise, ou abandonnée sur décision explicite.

## 1. Objectif et principes

Il s'agit de remplacer le backend Java / Spring Boot par un backend **Rust**, sans changer l'interface. On pourra ensuite, si on le décide, livrer l'application en **client lourd Tauri** (fenêtre native, zone de notification), avec une seule livraison Windows.

Principes :
- **Deux étapes séparées, chacune livrable** :
  1. le backend Rust sert la même API REST au front Vue actuel, inchangé ;
  2. le client lourd Tauri, éventuellement, réutilise le même front et le même cœur Rust.
- **Le contrat d'abord** : l'API REST actuelle (routes, JSON, format d'erreur `{ code, message }`) est figée et vérifiée par des tests de contrat, avant toute réécriture.
- **Équivalence prouvée et non supposée** : chaque couche Rust est comparée à la sortie Java sur les sauvegardes de référence (fichiers « golden »). La description d'un objet doit être identique au caractère près, en anglais et en français.
- **Même exigence de qualité** : TDD, 100 % de couverture des lignes et des branches, tests de mutation, registres sans seuil, agents développeurs et runners (voir [testing.md](../developpement/testing.md)).
- **Le Java reste la référence** jusqu'à la bascule. Il est retiré seulement quand le Rust passe toute la liste de contrôle.

## 2. Architecture cible (hexagonale)

Le code Rust sépare strictement trois zones :
- **le domaine**, qui contient les calculs et ne fait aucune entrée-sortie ;
- **l'application**, qui contient les cas d'usage et déclare ce dont elle a besoin sous forme de traits (les **ports**) ;
- **les adaptateurs**, qui relient ces ports au monde extérieur :
  - les adaptateurs **entrants** reçoivent les demandes de l'extérieur : HTTP, puis les commandes Tauri et la zone de notification ;
  - les adaptateurs **sortants** donnent accès aux données et au système : fichiers, base, git, processus du jeu, horloge.

Les dépendances vont toujours vers l'intérieur. Le domaine ne connaît ni HTTP, ni la base, ni Tauri.

```
                 adaptateurs entrants (interface vers l'extérieur)
        ┌──────────────────────┬──────────────────────┬─────────────────────┐
        │ d2r-http (axum)      │ d2r-desktop (Tauri)  │ planificateurs      │
        │ routes /api, JSON,   │ commandes, tray,     │ scan, scan continu, │
        │ erreurs {code,msg}   │ notifications        │ copies              │
        └──────────┬───────────┴──────────┬───────────┴──────────┬──────────┘
                   ▼                      ▼                      ▼
        ┌──────────────────────────────────────────────────────────────────┐
        │ d2r-app : cas d'usage (scanner, lister, chercher, archiver,      │
        │ copier, régler) + ports (traits) + DTO de l'API                  │
        └──────────┬───────────────────────────────────────────┬───────────┘
                   ▼                                           ▼
        ┌──────────────────────────┐        ┌──────────────────────────────┐
        │ d2r-core : domaine pur   │        │ d2r-infra : adaptateurs      │
        │ données du jeu,          │        │ sortants (implémentent les   │
        │ description, recherche,  │        │ ports) : fichiers, base,     │
        │ place libre, règles      │        │ cache, git, processus D2R,   │
        └──────────┬───────────────┘        │ horloge, réglages            │
                   ▼                        └──────────────────────────────┘
        ┌──────────────────────────┐
        │ d2r-save : format des    │
        │ sauvegardes .d2s / .d2i  │
        │ (lecture ; écriture      │
        │ conçue, non implémentée) │
        └──────────────────────────┘
```

### Découpage en crates (espace de travail Cargo)

| Crate | Rôle | Dépend de | Équivalent Java actuel |
|---|---|---|---|
| `d2r-save` | bibliothèque du format des sauvegardes, sans entrée-sortie (elle lit et produira des octets, pas des fichiers) : `BitReader`, Huffman, lecture des `.d2s` v97 à v105 et des `.d2i` (onglet matériaux compris), tables de codage nécessaires à la lecture (largeurs des stats, codes des objets). L'écriture est **conçue mais pas implémentée** (§ 2 bis) | rien (hors bibliothèques pures) | `parser/`, `gamedata/CodecTables` |
| `d2r-core` | domaine pur, sans entrée-sortie : tables du jeu embarquées (`include_bytes!`), description des objets, index et syntaxe de recherche, facettes, regroupement, place libre, règles des noms (mules, dossiers Windows) ; sérialisation `serde` de la fiche d'un objet | `d2r-save` | `gamedata/`, `describe/`, une partie de `library/` (`SaveLibrary` : index, recherche) |
| `d2r-app` | cas d'usage et **ports** (traits) : `SaveStore` (lister, lire, déplacer les fichiers), `HistoryStore` (historiques des scans et des copies, en fichier, § 6), `GameProcess`, `Clock`, `GitClient`, `SettingsStore`, `BackupTarget` ; DTO de l'API (`serde`) ; erreurs métier typées | `d2r-core` | `library/` (scan, archivage, instantané), `backup/` (logique), `config/AppSettings` (règles), `Models.java` |
| `d2r-infra` | adaptateurs sortants : système de fichiers (déplacement atomique, fichier temporaire puis renommage), fichier des historiques, processus `git`, détection de `D2R.exe` (API Windows, sans `tasklist`), horloge système, `settings.json` | `d2r-app` | `ArchiveService` / `SaveFiles` (entrées-sorties), `persistence/`, `GitSync`, `GameProcess`, `ParseCache` |
| `d2r-http` | adaptateur entrant HTTP (axum) : routes `/api/*`, paramètres, sérialisation, traduction des erreurs en `{ code, message }`, fichiers statiques du front | `d2r-app` | `web/ApiController`, `ApiExceptionHandler` |
| `d2r-server` | exécutable de l'étape 1 : lit la configuration, assemble les adaptateurs (injection par constructeur), lance les planificateurs et le serveur | tous | `D2rSaveManagerApplication`, `GameDataConfig` |
| `d2r-desktop` | (étape 9) application Tauri : fenêtre, zone de notification, notifications, instance unique, lancement à l'ouverture de session ; même assemblage que `d2r-server` | `d2r-app`, `d2r-infra` (et `d2r-http` selon l'option du § 5) | — |

### Règles d'architecture

- **Aucune logique dans les adaptateurs entrants.** Une route HTTP et une commande Tauri appellent le même cas d'usage. Ajouter Tauri ne demande donc aucune réécriture métier.
- **Les DTO de l'API vivent dans `d2r-app`**, et non dans `d2r-http`. Une commande Tauri les renvoie tels quels, et le front garde les mêmes types.
- **La langue est un paramètre et non un état global.** En Java, `Language.current` est une variable statique. En Rust, chaque cas d'usage reçoit les langues (`ui`, `items`) en argument.
- **L'instantané est immuable**, et on le remplace d'un bloc (`arc-swap` ou `RwLock<Arc<Snapshot>>`), comme `SaveLibrary.Snapshot`. Les lectures ne bloquent jamais un scan.
- **Les erreurs sont typées** dans le domaine et l'application : des `enum` qui portent leurs données, écrits à la main (pas de `thiserror`, décidé le 2026-12-08 : sa macro tire `unicode-ident`, sous licence `Unicode-3.0`, alors refusée ; `Unicode-3.0` est autorisée depuis le 2026-12-09, et `thiserror` peut servir aux nouvelles erreurs). Seuls les adaptateurs entrants les traduisent, en `{ code, message }` (HTTP) ou en erreur de commande (Tauri).
- **Les entrées-sorties restent derrière les ports.** Les tests du domaine et des cas d'usage n'utilisent que de faux ports écrits à la main, comme les faux actuels en Java (pas de bibliothèque de simulation).
- **L'asynchrone (tokio) ne sert qu'aux adaptateurs** : HTTP, planificateurs, processus. Le domaine reste synchrone, donc facile à tester.
- **Le format des sauvegardes est une bibliothèque à part** (`d2r-save`, décidé le 2026-12-08) : elle ne connaît ni l'application, ni la description des objets, ni le disque. Elle reçoit et rend des octets ; la lecture et l'écriture des fichiers restent dans `d2r-infra` (port `SaveStore`).
- On corrige au passage ce que le Java mélange. `SaveLibrary` fait à la fois le scan, l'index, la recherche et les libellés : en Rust, c'est un scanner dans `d2r-app`, puis un index et une recherche dans `d2r-core`.

## 2 bis. Écriture des sauvegardes : conçue, pas implémentée

Décidé le 2026-12-08 : `d2r-save` est une bibliothèque de **lecture et d'écriture** des `.d2s` et `.d2i`, mais seule la lecture est écrite pendant la migration. Pour l'écriture, il n'y a que cette conception, sans code (pas de fonction sans test, pas de `todo!()`) : la lecture garde, comme le Java, ce dont l'application a besoin, et le modèle sera complété le jour où l'écriture sera faite (piste « Copie d'objets entre personnages » de la [roadmap](../fonctionnel/roadmap.md)).

Ce que la conception impose dès maintenant :
- **API symétrique** : à `read_d2s(&[u8]) -> Result<Character, ReadError>` répondra `write_d2s(&Character) -> Result<Vec<u8>, WriteError>`, et de même pour les `.d2i`. La bibliothèque ne touche jamais au disque : l'écriture sûre (fichier temporaire, renommage, copie de secours, refus si le jeu tourne) est le travail de `d2r-infra` et des cas d'usage.
- **Bits symétriques** : `BitReader` aura un `BitWriter` de même découpage (largeur, ordre des bits), et la table de Huffman servira dans les deux sens. Les tables de codage (`CodecTables`) décrivent déjà les largeurs nécessaires à l'écriture des stats.
- **Somme de contrôle et tailles** : l'en-tête d'un `.d2s` (taille du fichier, somme de contrôle) et l'en-tête de chaque onglet d'un `.d2i` (taille) seront recalculés à l'écriture ; la lecture ne s'en sert pas pour décider du contenu.
- **Ce qui manquera au modèle** : tout ce que la lecture saute ou ne garde pas (sections du `.d2s` non interprétées : quêtes, points de passage, compétences, statistiques du personnage ; bits d'objet non décodés ; bourrage) devra être conservé, brut si besoin, pour une relecture identique. Le jour venu, le premier test sera l'aller-retour octet pour octet (`read` puis `write` redonne le fichier d'origine) sur toutes les sauvegardes de référence, puis les tests de mutation sur l'écrivain.
- **Types en conséquence** : les types de lecture ne doivent pas rendre l'écriture impossible plus tard (pas de champ calculé à la lecture qui remplacerait la donnée d'origine sans la garder, quand cette donnée est simple à garder).

## 3. Étapes

Chaque étape se termine par une vérification des runners et une mise à jour de la doc. Elle donne lieu à un commit sur `migration-langage`, jamais à une release tant que la bascule (étape 8) n'est pas faite.

### Étape 0 : figer la référence (en Java)
- **Suppression de la partie Linux** (décidée et faite le 2026-12-08), sur `migration-langage` :
  - `installer/linux/` (Containerfile, `install.sh`, `uninstall.sh`, `build.sh`), `.containerignore` ;
  - la construction de l'archive Linux dans `release.yml` ;
  - `doc/installation/linux-podman.md` et ses mentions (README, CLAUDE.md, `llm.md`, configuration, spécification) ;
  - la clé `MANAGED` d'`install.sh` dans la règle de format de `settings.json` ;
  - les textes de l'interface qui parlaient du conteneur (`backup.dirContainer`, fin de `scans.liveHint`).

  Le lancement depuis les sources sous Linux / WSL (`start.sh`) reste disponible jusqu'à la bascule : c'est l'environnement de développement du Java. Le Rust se développe sous Windows natif (décision 6).
- **Fichiers golden** produits par le Java actuel sur les sauvegardes de référence de `backend/src/test/resources/saves/`, dans [`golden/`](../../golden/README.md) à la racine (partagé par le Java et le Rust), par des tests qui les comparent à chaque `mvn test` et les réécrivent avec `-Dgolden.update=true` :
  - lecture brute de chaque sauvegarde et description complète de chaque objet, en EN et en FR : faites le 2026-12-08 (`GoldenFilesTest`, `golden/parse/` et `golden/describe/`). Aucune sauvegarde de référence n'a d'objet de mercenaire, de cadavre ou de golem : ces lectures se valideront en Rust par des tests unitaires ;
  - réponses JSON de chaque route `GET` (personnages, détail, coffres, recherches représentatives, sets, uniques), avec la mise en forme et l'ordre des champs, et réponses d'erreur : faites le 2026-12-08 (`ApiGoldenFilesTest`, vrai serveur Spring, `golden/api/en` et `golden/api/fr`, 94 requêtes par langue). Constats à reproduire ou à trancher en Rust :
    - deux formats d'erreur : `{ code, message }` pour l'application, `{ timestamp, status, error, path }` pour les erreurs traitées par Spring (paramètre absent, JSON mal formé, route inconnue, méthode non permise) ;
    - l'ordre `code` / `message` variait d'une JVM à l'autre (`Map.of`) : corrigé en Java le 2026-12-08, toujours `code` puis `message` ;
    - un paramètre mal typé renvoie le message de Java non traduit ; `GET /api/stash` sur un coffre inconnu renvoie `200 []`.
- **Contrat de l'API** décrit en OpenAPI à partir de [api.md](../technique/api.md) et [data-model.md](../technique/data-model.md). Le front et le Rust s'y valident. Fait le 2026-12-08 : [openapi.yaml](../technique/openapi.yaml), validé contre tous les golden de l'API par `OpenApiContractTest` (le front s'y validera plus tard). Chaque opération du contrat est exercée par au moins un golden (`POST /api/rescan` et le refus de `POST /api/backup/run` sans dossier des copies ajoutés le 2026-12-08). Le contrat est plus strict que le Java sur trois points, à appliquer en Rust :
  - `PUT /settings` n'admet que `en`, `fr` ou `null` (le Java ramène toute autre valeur à `en` ou `fr`) ;
  - corps séparés pour la création (`{ name }`) et le renommage (`{ newName, force? }`) d'un dossier ;
  - paramètres booléens limités à `true` / `false`.
- **Table de correspondance** exigence → test (faite le 2026-12-08, voir [correspondance-exigences-tests.md](correspondance-exigences-tests.md)) : on vérifie que chaque exigence de la spécification est couverte par au moins un test Java ou front, qui sera transposé en Rust. Sur 74 exigences, 64 sont couvertes, 7 partiellement, 2 n'ont aucun test (ENF-02, ENF-05) et 1 est abandonnée (EF-BD-02).
- **Fin de l'étape 0** (2026-12-08), points retenus par l'utilisateur :
  - golden `rescan` (`POST /api/rescan`, en dernière requête, `Status` avec le déclencheur `MANUAL`) et `error-backup-run-without-dir` (`POST /api/backup/run` refusé en `400 BAD_REQUEST` sans dossier des copies) ajoutés à `ApiGoldenFilesTest` ; la liste `NOT_EXERCISED` d'`OpenApiContractTest` a disparu ;
  - EF-BD-02 (console H2 désactivable) est **abandonnée** pour le Rust (décision de l'utilisateur) ; sans objet depuis l'abandon de la base (2026-12-09, § 6).

### Étape 1 : squelette et barrières
- Espace de travail Cargo avec les crates du § 2 (dont `d2r-save`), vides, et `rust-toolchain.toml` (version épinglée).
- Barrières équivalentes à l'existant :

  | Rôle | Java actuel | Rust |
  |---|---|---|
  | couverture des lignes et des branches | JaCoCo | `cargo llvm-cov --branch`, avec une nightly épinglée réservée à la mesure (décision 2 du § 7) |
  | mutations | PIT | `cargo-mutants` |
  | qualité du code | — | `clippy -D warnings`, `rustfmt` |
  | dépendances (licences, failles) | — | `cargo deny` |

  Les registres restent des ensembles exacts, et ils démarrent vides.
- Le job CI Rust s'ajoute aux jobs Java et front, sans les remplacer.
- Les agents `rust-developer` et `rust-test-runner` sont créés sur le modèle des agents actuels.
- **Fait le 2026-12-08** :
  - outils installés sous Windows : rustup, stable 1.100.1 (`rust/rust-toolchain.toml`), nightly-2026-12-01 réservée à la mesure (`rust/rust-toolchain-coverage.toml`), Visual Studio Build Tools 2022 (MSVC 14.44), Git for Windows, cargo-llvm-cov 0.9.4, cargo-mutants 27.1.0, cargo-deny 0.22.3 ;
  - clone de travail Windows `C:\dev\D2RSaveManager` (décision 6) ; le clone WSL est sur la branche `legacy`, créée depuis `main` et poussée sur GitHub pour garder le Java ;
  - espace de travail `rust/` (version 0.17.0, edition 2024, `unsafe_code` interdit) : crates vides `d2r-save` (ajoutée le 2026-12-08, § 2 bis), `d2r-core`, `d2r-app`, `d2r-infra`, `d2r-http` et binaire `d2r-server`, avec les dépendances du § 2 ;
  - barrières dans la crate `xtask`, écrite en TDD (`cargo xtask verify`, voir [testing.md](../developpement/testing.md)) : registres `rust/quality/coverage-ledger.txt` et `mutants-survivors.txt` vides, périmètre des mutations `rust/.cargo/mutants.toml`, `rust/deny.toml` ; 63 tests, 100 % des lignes et des branches, 0 mutant manqué ;
  - job CI `rust` sur `windows-latest` dans `ci.yml`, qui se déclenche aussi aux push sur `migration-langage`.

### Étape 2 : bibliothèque de lecture (`d2r-save`), tables du jeu (`d2r-core`)
`BitReader`, Huffman, `.d2s` v97 à v105, `.d2i` (dont l'onglet matériaux) dans `d2r-save` ; tables du jeu et chaînes dans `d2r-core`. On valide sur les golden de lecture brute, puis on lance les tests de mutation sur les parseurs. L'écriture n'est pas écrite (§ 2 bis).
- **Décisions** (2026-12-08) :
  - les données du jeu sont **copiées dans `rust/`**, octet pour octet, et embarquées par `include_str!` : `crates/d2r-save/donnees/codec/{97,99,105}/` (tables de codage ; `105` reprend les cinq fichiers `armor`, `itemstatcost`, `itemtypes`, `misc` et `weapons` de `gamedata/excel/`), puis `crates/d2r-core/donnees/` (le reste d'`excel/` et `strings/`), avec les `LICENSE-*.txt`. `d2r-core` lit les cinq fichiers partagés par `d2r-save`, pour n'en avoir qu'une copie dans `rust/`. Jusqu'à la bascule, une modification de `backend/src/main/resources/gamedata/` se reporte dans ces copies. Leurs fins de ligne (souvent CRLF) sont gardées (`-text` dans `rust/.gitattributes`) ;
  - les 8 sauvegardes de référence sont **copiées** dans `rust/testdata/saves/`, et les golden dans `rust/testdata/golden/` (`parse/` à l'incrément 9, `describe/` et `describe/stats/` à l'étape 3), car cargo-mutants teste dans une copie de `rust/` seul (décision de l'utilisateur, 2026-12-08). Jusqu'à la bascule, une modification de `backend/src/test/resources/saves/` ou de `golden/parse/` et `golden/describe/` se reporte dans ces copies ;
  - périmètre des mutations : `d2r-core` y est ajouté (`rust/.cargo/mutants.toml`), au-delà de PIT côté Java qui exclut `gamedata` (décision de l'utilisateur, 2026-12-08) ;
  - dépendances : `serde_json` seul, sans `derive` (en test dans `d2r-save` pour les golden, dans `d2r-core` pour les chaînes) ; ni `thiserror` ni `serde` `derive` (licence `Unicode-3.0` de `unicode-ident`, tirée par toute macro procédurale ; refus confirmé par l'utilisateur le 2026-12-08, après le choix d'Apache-2.0 pour le projet). **Révisé le 2026-12-09** : `Unicode-3.0`, permissive et compatible avec Apache-2.0, est autorisée par l'utilisateur ; ces crates sont donc permises, et le code déjà écrit reste tel quel. `serde` `derive` est dans `d2r-app` (DTO) et, depuis l'incrément 2b de l'étape 4 (décision du 2026-12-09), dans `d2r-core` (`DescribedItem`, `Category`, `Tier`) ;
  - fidélité au Java : `TxtTable` retire les caractères ≤ U+0020 comme `String.trim` (le `trim` de Rust retirerait aussi l'espace insécable) ; l'UTF-8 invalide est remplacé par U+FFFD (`String::from_utf8_lossy`) ; seule la détection d'une ligne blanche suit le `trim` de Rust (écart sans effet sur les fichiers du jeu).
- **Incréments** : chacun suit rouge → vert → refactorisation, chaque étape confirmée par `rust-test-runner` ; `cargo xtask verify` complet aux jalons. Le commit se fait sur demande de l'utilisateur.

  | # | Incrément | Crate | État |
  |---|---|---|---|
  | 1 | Copie des tables de codage du jeu dans `rust/` ; `TxtTable` (lecteur des tables tabulées, port du `TxtTable` Java) | `d2r-save` | fait |
  | 2 | `BitReader` (port du `BitReader` Java) et erreur typée `ReadError` | `d2r-save` | fait |
  | 3 | Décodage Huffman des codes d'objets (table calculée à la compilation par une `const fn`, qu'un test recalcule à l'exécution pour la couverture) | `d2r-save` | fait |
  | 4 | Tables de codage par version (`CodecTables::for_version` : ≤ 98 → 97, ≤ 103 → 99, sinon 105), limitées à la lecture (largeurs des stats, nature des objets), analysées au premier usage ; descendants des types en un nombre fixe de passes (une sortie anticipée donnait un mutant sans fin). **Jalon** `cargo xtask verify` | `d2r-save` | fait |
  | 5 | Objet compact (runes, gemmes, potions, oreilles, or, objets de quête, taille de pile selon la version) et type `Item` avec tous les champs de `ParsedItem` ; branches du Java mortes pour v ≥ 97 non portées (marqueur « JM » par objet, code ASCII, version de format sur 10 bits, données de royaume de 2 ou 3 mots) ; erreur enveloppée `UnreadableItem { code, bit, cause }` ; objet complet refusé par une erreur provisoire jusqu'à l'incrément 6 | `d2r-save` | fait |
  | 6a | Objet complet, en-tête et corps : objet acheté au joueur, niveau, qualités et leurs affixes (qualité normale : charme, partie du corps, parchemin ou livre), oreille ou nom personnalisé, défense, durabilité, or, quantité selon la version, chatons, liste de stats simple, taille de pile ; fin de l'erreur provisoire | `d2r-save` | fait |
  | 6b | Objet complet, listes et sertis : stats appariées, masque et bonus de set, mot runique et sa liste, chronique, objets sertis imbriqués (erreur d'un serti enveloppée une seule fois, comme en Java) ; masque de set lu par une boucle bornée sur ses 5 bits (la forme Java `m &= m - 1` laissait des mutants sans fin) | `d2r-save` | fait |
  | 7 | Personnage `.d2s` v97 à v105 : en-tête, section du personnage (deux formats selon la version), quêtes, points de passage, PNJ, statistiques (or), compétences, objets, cadavres, mercenaire, golem, erreur d'objets | `d2r-save` | fait |
  | 8 | Coffre partagé `.d2i` : onglets, onglet matériaux, onglet chronique sans objets, erreur par onglet | `d2r-save` | fait |
  | 9 | Comparaison aux golden `golden/parse/` (8 sauvegardes de référence, au caractère près). **Jalon** `cargo xtask verify` (mutations des parseurs) | `d2r-save` | fait |
  | 10 | Chaînes localisées en / fr (port de `StringTable`) ; `serde_json` en dépendance | `d2r-core` | fait |
  | 11a | Tables de codage complètes de la version 105 (port de `CodecTables` côté description) : stats avec leurs champs de description et groupes de description, bases d'objets avec nom, types, catégorie (ordre de priorité de `GameData.CATEGORIES`), gamme (normal / exceptionnel / élite), niveau requis et taille d'inventaire. `d2r-core` relit les cinq fichiers partagés de `d2r-save` et son `TxtTable` | `d2r-core` | fait |
  | 11b | Uniques, objets de set, noms des sets et membres d'un set, mots runiques (par identifiant de chaîne, repli sur l'index de ligne), affixes magiques, rares et de basse qualité ; copie du reste d'`excel/` dans `crates/d2r-core/donnees/` | `d2r-core` | fait |
  | 11c | Compétences (nom par `skilldesc`, classe), classes (`charstats`) et catégories d'objets. **Jalon final** `cargo xtask verify` | `d2r-core` | fait |

### Étape 3 : description des objets (`d2r-core`)
Port d'`ItemDescriber` et de `TextFormat`. La sortie doit être **identique au caractère près** aux golden, en EN et en FR, stats 0 à 519 comprises : on réutilise la méthode du vidage complet de 2026-12-08.

- **Incréments** (ajustés le 2026-12-08 au début de l'étape, d'après `ItemDescriber` et `TextFormat` ; même cycle et mêmes vérifications qu'à l'étape 2). Module `describe` de `d2r-core`, qui décrit un `d2r_save::Item` à partir des tables de l'étape 2, la langue passée en argument ; aucune nouvelle dépendance (les expressions régulières de `TextFormat` deviennent un parcours écrit à la main) :

  | # | Incrément | Crate | État |
  |---|---|---|---|
  | 1 | `TextFormat` : variantes et genres (`[ms]…[fs]…`), règle d'accord en tête (`a0n1:`), codes de couleur `ÿc`, `%%`, `%0..%9`, `%+d` / `%d` / `%i` / `%u` / `%s`, `plain`, `format`, `formatName` | `d2r-core` | fait |
  | 2 | Nom d'un objet (`buildName`) : base, mot runique, unique, set, magique (préfixe, suffixe, les deux), rare / artisanal / trempé, inférieur, supérieur, charme de qualité normale, oreille ; repli sur le nom de base | `d2r-core` | fait |
  | 3a | Texte d'une stat sans paramètre (`describe`) : fonctions 5, 10, 11, 12, 17, 18, 19 (défaut), 29 et texte second (`descStr2`), texte positif / négatif, stats « par niveau » (`perlevel`, `opParam`) | `d2r-core` | fait |
  | 3b | Texte d'une stat à paramètre : fonctions 13, 14 (classes et onglets de compétences), 15, 16, 24, 27, 28 (compétences, repli `#id`), 22, 23 (monstres, table `MONSTERS`) | `d2r-core` | fait |
  | 4 | Liste des propriétés (`describeStats`) : fusion des stats identiques (objet + mot runique), dégâts améliorés, dégâts min / max primaires et secondaires, dégâts élémentaires, poison, groupes de description (`dgrp`), tri stable par priorité décroissante | `d2r-core` | fait |
  | 5 | Fiche complète (`DescribedItem`) : catégorie, qualité et libellés, gamme, niveau requis (base, unique, set), quantité (pile), défense, durabilité, chatons et objets sertis dans l'ordre des chatons, bonus de set, set / unique, taille d'inventaire, variante d'image ; `setName`, `setMembers` | `d2r-core` | fait |
  | 6 | Comparaison aux golden `golden/describe/en|fr/` (copiés dans `rust/testdata/golden/describe/`), puis vidage complet des stats 0 à 519 : le vidage de 2026-12-08 n'a laissé aucune référence dans le dépôt, il devient un golden produit par le Java (décision de l'utilisateur, 2026-12-08), `golden/describe/stats/en|fr.json` écrit par `GoldenFilesTest` (chaque stat 0 à 519 seule : valeurs 1, 7, 100 et -5, niveaux 1, 50 et 99 pour les stats « par niveau », couches représentatives des stats à paramètre ; combinaisons de dégâts, poison et groupes ; les identifiants 368 à 519 sont inconnus du jeu et donnent une liste vide), copié dans `rust/testdata/golden/describe/stats/` et comparé par un test Rust (taille, environ 410 Ko par langue, acceptée par l'utilisateur le 2026-12-08). **Jalon** `cargo xtask verify` | `d2r-core` | fait |

### Étape 4 : bibliothèque et recherche (`d2r-core`, `d2r-app`)
- Scan et cache par fichier, instantané et révision.
- Index normalisé, syntaxe de recherche, facettes, regroupement des exemplaires, tri, pagination.
- Sets et uniques, place libre (`hiddenCells`).

On compare sur les golden des réponses de l'API.

- **Incréments prévus** (prévisionnels, ajustés au début de l'étape ; même cycle et mêmes vérifications qu'à l'étape 2) :

  | # | Incrément | Crate | État |
  |---|---|---|---|
  | 1a | Règles pures des fichiers des sauvegardes (partie sans entrée-sortie de `SaveFiles`) : nom de base et extension, extensions propres à un personnage, nom qui ne peut pas être un dossier d'archive, validation d'un nom de dossier (erreur typée ; traduction du message par l'adaptateur entrant). Lancé le 2026-12-08 en parallèle de l'étape 3, car indépendant de la description | `d2r-core` | fait |
  | 1b | Port de lecture des fichiers (`SaveStore`, trait : listage d'un dossier, fichier régulier, dossier) et, par ce port, listage des fichiers d'un personnage (`characterFiles` : nom comparé comme `equalsIgnoreCase`, tri des `Path` Java sous Linux, c'est-à-dire par octets), test « dossier d'archive » (`isArchiveFolder`, sans accès au port si la règle pure refuse) et résolution d'un dossier (`resolveFolder`, blanc au sens de `isBlank` Java) ; testés avec un faux écrit à la main (l'adaptateur `d2r-infra` vient avec l'incrément 3). `d2r-app` entre dans le périmètre des mutations. Les DTO de `Models.java`, sans logique, sont créés par l'incrément qui s'en sert (2 : personnages, coffres, objets, cases masquées ; 5 : page, groupes, facettes ; 6 : sets, uniques, dossiers ; étape 6 : statut), sans sérialisation avant l'étape 6. Lancé le 2026-12-08 | `d2r-app` | fait |
  | 2a | Libellés purs du scan (partie statique de `SaveLibrary`), module `scan_labels` : `Location` (équipé avec le numéro de l'emplacement, ceinture, curseur, inventaire, cube, coffre, autre, onglets runes / gemmes / matériaux de l'onglet matériaux, mercenaire, cadavre, golem, onglet N d'un coffre partagé), avec sa clé de l'API et son libellé en / fr ; `character_location` (`characterLocation`), `materials_location`, `game_version_label`, `stash_name`. L'emplacement `socketed`, écrit seulement par `ScanStore`, vient avec l'historique en base (étape 5). Lancé le 2026-12-09 | `d2r-core` | fait |
  | 2b | Scan d'un personnage (`scanCharacter`) : `.d2s` lu (ou son erreur), `CharacterInfo` (nom de classe par les chaînes, version du jeu, fichiers du personnage sauf `.fltr`), `ItemRecord` de chaque objet (identifiant `<propriétaire>#<n>`, emplacement de 2a, position ou numéro d'emplacement si équipé, description au niveau du personnage), objets du mercenaire, du cadavre et du golem, potions masquées (`hiddenCells`) puis retirées de la liste. Le port `SaveStore` gagne la date et la taille d'un fichier et la lecture de ses octets. Premiers DTO (`CharacterInfo`, `ItemRecord`, `CharacterDetail`, `OccupiedCells`), avec `serde` `derive` (licence autorisée le 2026-12-09). Décisions du 2026-12-09 : `serde` `derive` aussi dans `d2r-core` (`DescribedItem`, `Category`, `Tier`…, forme JSON exacte vérifiée en 6b) ; `CharacterInfo.error` garde l'erreur typée (`ReadError` ou erreur du port), son texte identique au Java vient avec la traduction des erreurs (étape 6, incrément 2) ou en 6b. Livré : `character_scan::scan_character` (date et taille passées par le parcours, comme le Java ; fichiers du personnage filtrés dans l'ordre reçu, tri en 2d), `models` (`CharacterInfo.error` sérialisé en variante seule, `"store"` ou `"format"`, en attendant le texte), `Category` écrite par sa clé du jeu, `Tier` en minuscules | `d2r-app` | fait |
  | 2c | Scan d'un coffre partagé (`scanStash`) : onglets normaux numérotés, onglet matériaux (une pile par type, quantité = taille de pile, piles vides gardées pour la base mais non listées), compteurs du `StashInfo` (runes, gemmes, matériaux, uniques, sets, mots runiques ; une pile compte sa quantité), or, erreur d'onglet. Livré : `stash_scan::scan_stash` → `ScannedStash { stash, items, empty_stacks }` (résultat interne, non sérialisé), DTO `StashInfo` ; module `scan` partagé par les deux scans (`Languages`, `SaveError`, ex-`CharacterError`, toujours sérialisée `"store"` / `"format"`, constructeur d'`ItemRecord`). `StashInfo` et objets du coffre de référence identiques aux golden de l'API en / fr. **À trancher à l'étape 5** : le Java garde pour la base tout objet non listé (piles vides et potions) ; le Rust garde les piles vides (`empty_stacks`) mais jette les potions, ici comme en 2b (piste : tous les objets avec un drapeau « listé », comme `addSource`) | `d2r-app` | fait |
  | 2d | Parcours et instantané : racine puis dossiers d'archive (triés par nom en minuscules), `.d2s` et `.d2i` seulement, `FolderInfo` (personnages actifs / dossier), instantané immuable partagé entre fils (`Arc`), empreinte (révision) et déclencheur du dernier scan (STARTUP, SCHEDULED, MANUAL, CHANGE), invalidation ; journal du scan (`tracing`, § 8). Livré : `snapshot::scan_saves` → `Snapshot` immuable (sans l'index ni les sources ; dossiers triés comme `String.compareTo`, fichiers comme les chemins Java, empreinte de même formule en `i64` qui déborde, sauf le hash du chemin qui suit les octets du chemin de la plateforme, la révision étant masquée dans les golden), `library::SaveLibrary` (`Mutex` + `Arc<Snapshot>`, `ScanTrigger`, `ScanSettings` passés en argument jusqu'aux réglages de l'étape 5, `current` / `refresh` / `invalidate` ; `invalidate` attend un scan en cours, là où le `volatile` Java pouvait être écrasé), port `Clock`, DTO `FolderInfo` ; `tracing` 0.1 sans fonctionnalités par défaut (pas de macro procédurale), messages du Java gardés en français (§ 8). Reportés : journaux de relecture par fichier et bilan « repris du cache » (3), `refreshIfChanged`, empreinte rapide, LIVE et écouteurs vers la base (étape 5), `itemsByOwner` (6) | `d2r-app` | fait |
  | 3a | Cache des fichiers analysés (`ParseCache`), **en mémoire seulement** (décision du 2026-12-09, confirmée après la mesure de 3b : pas de cache sur disque ni de port `ParseCacheStore`) : entrée réutilisée tant que la date et la taille n'ont pas changé, retrouvée par son nom (même date, même taille) après un déplacement, fichiers non vus pendant un scan oubliés à sa fin, erreurs d'analyse gardées comme résultat ; scan « à froid » (cache vide au début du scan) ; journaux de relecture par fichier (INFO pour une sauvegarde modifiée ou nouvelle, DEBUG à froid, WARN si illisible) et bilan « N fichiers relus, M repris du cache » du journal du scan, comme le Java. Livré : `parse_cache` (`ParseCache<T>` générique, `SaveCache` = un cache des personnages, erreur d'analyse gardée, et un des coffres ; à froid si les deux sont vides), `cached_read` (lecture et analyse seulement sur un défaut de cache, journaux, durées par le port `Clock`) ; `scan_saves` reçoit le cache, qui vit dans `SaveLibrary` sous le même `Mutex` ; les scans d'un personnage et d'un coffre reçoivent l'analyse au lieu de lire par le port ; `Clone` sur les erreurs gardées. Écarts au Java : clé = chemin donné par le parcours (et non le chemin absolu normalisé) ; deux caches typés au lieu d'un cache d'`Object` ; raison d'« illisible » provisoire (`Debug` de `ReadError`) jusqu'au texte des erreurs (étape 6) ; date du journal en UTC, **à passer en heure locale (3c)** | `d2r-app` | fait |
  | 3b | Adaptateurs du système de fichiers dans `d2r-infra` : `SaveStore` sur les vrais fichiers (listage, fichier régulier, dossier, date, taille, octets), horloge système (`Clock`), testés dans un dossier temporaire ; puis mesure, par le runner, de la durée d'un scan Rust à froid et à chaud sur une copie des vraies sauvegardes, pour décider du cache sur disque avec l'utilisateur. Livré : `FsSaveStore` (`std::fs`, liens suivis), `SystemClock` (millisecondes arrondies par défaut comme `FileTime.toMillis`), dossier temporaire de test écrit à la main (sans `tempfile`), test `#[ignore]` `tests/measure_scan.rs` (lecture seule, dossier dans `D2R_SAVES_DIR`). Mesure du 2026-12-09 sur une copie des vraies sauvegardes (89 personnages, 2 coffres, 2 939 objets, 91 fichiers, `--release`) : tables en 26 ms, scan à froid en 40 ms, à chaud en 15 ms ; l'utilisateur garde le cache en mémoire seulement | `d2r-infra` | fait |
  | 3c | Date du journal de relecture (« modifié le … ») en **heure locale**, comme le Java (décision de l'utilisateur, 2026-12-09, au lieu de l'UTC livré en 3a) : décalage du fuseau fourni par un port (l'horloge ou un port à part), testé avec un faux ; adaptateur dans `d2r-infra` par une crate qui connaît le fuseau de la machine (à choisir, sous réserve de `cargo deny`). Livré : méthode `utc_offset_seconds(millis)` du port `Clock` (décalage à l'instant du fichier, donc heure d'été respectée ; `FakeClock::in_zone`), `SystemClock::local()` / `in_zone` sur `jiff` 1.1.1 (`Unlicense OR MIT`, sans fonctionnalités par défaut : `std`, `tz-system`, `tzdb-bundle-platform`, `tzdb-zoneinfo` ; base IANA intégrée sous Windows, aucune macro procédurale compilée), instant hors de la plage de `jiff` ramené à sa borne ; doc-commentaires de `d2r-app` et `d2r-infra` sans `ParseCacheStore` ni base | `d2r-app`, `d2r-infra` | fait |
  | 4a | Recherche texte, sans la description : normalisation (`normalize` : décomposition NFD, marques retirées, minuscules, apostrophe et espace insécable), réduction en mots (`words`), analyse de la requête (`parseQuery` : mots tous requis, expressions entre guillemets, alternatives `\|`, exclusion `-mot`, recherche en début de mot) et correspondance (`matches`). Dépendance `unicode-normalization` (MIT / Apache-2.0) pour la NFD du `Normalizer` Java, acceptée par l'utilisateur le 2026-12-08. Lancé le 2026-12-08 en parallèle de l'étape 3 ; version épinglée à 0.1.25 tant que la licence `Unicode-3.0` était refusée, puis 0.1.26 depuis son autorisation (2026-12-09) | `d2r-core` | fait |
  | 4b | Index de recherche : texte cherché d'un objet (`searchText`, `appendItem` : nom, base, code, catégorie, qualité, éthéré, châsses, propriétés, bonus de set, objets sertis, propriétaire, emplacement, classe, dossier d'archive) et filtres de la requête (`ItemQuery` : portée, propriétaire, éthéré, chatons minimum, texte). Livré : `search_index` (`search_text` dans l'ordre et avec les séparateurs du Java, objets sertis décrits récursivement ; `IndexedItem` gardé dans `Snapshot.items`, comme en Java ; `ItemQuery { q, scope, owner, ethereal, min_sockets }` et `matching`, requête analysée une fois). Écarts : portée en `enum Scope { All, Active, Archived }` (l'adaptateur HTTP ramène toute autre chaîne à `All`, comme le Java) ; « blanc » au sens de `str::trim`. Catégorie, code, qualité, tri et pagination : incrément 5 | `d2r-app` | fait |
  | 5 | Facettes (catégories, qualités, propriétaires, types de base d'une catégorie, calculées avant les filtres catégorie / qualité / code), regroupement des exemplaires (`unique:` / `set:` / `runeword:` / `item:`), tri (nom, propriétaire, qualité, niveau) et pagination bornée (1 à 1000, 100 par défaut). Fidélité : comparaison des chaînes comme `String.compareTo` de Java (unités UTF-16, et non l'ordre des `str` de Rust), tri stable Livré : `item_search::search_items` → `ItemPage` (filtres catégorie, qualité et code après `matching`, codes découpés comme `String.split(",")` ; facettes catégories dans l'ordre de `Category::PRIORITY`, qualités dans l'ordre du Java, inconnues en dernier, propriétaires par nombre décroissant, libellé `Nom (dossier)` si archivé, types de base de la catégorie choisie ; groupe à la place de son premier exemplaire, actifs d'abord puis nom normalisé puis emplacement ; `enum Sort` ; page négative → 0, taille ≤ 0 → 100, plafond 1000), DTO `ItemPage`, `ItemGroup`, `Facet` ; utilitaire `java_key` (ordre de `String.compareTo`) partagé avec le tri des dossiers. Écarts : `page * size` sans débordement (page vide là où le Java renvoie une erreur 500), code demandé en double accepté (le Java lève une exception), tri inconnu ramené à `Name` par l'adaptateur HTTP | `d2r-app` | fait |
  | 6 | Requêtes de lecture : personnages (filtre par dossier), détail d'un personnage (nom sans casse), objets d'un coffre, uniques et sets (exemplaires possédés, actifs d'abord puis par propriétaire), dossiers et nombre de personnages par dossier ; erreurs typées « introuvable » (message traduit par l'adaptateur entrant). Les mules (`muleRegex`) ne sont qu'un réglage, lu par le front : elles vont à l'étape 5 (réglages) Livré : `read_queries` (`characters`, `character` sans casse, `owner_items`, `unique_info`, `set_info` dans la langue des objets de l'instantané, `character_counts` ; `folders` = `snapshot.folders`), `enum NotFound { Character, Unique, Set }`, DTO `SetInfo`, `SetMember`, `UniqueInfo`, `SetOwner`. `itemsByOwner` non ajouté : `owner_items` filtre les objets de l'instantané (même contenu et même ordre que la map Java) | `d2r-app` | fait |
  | 6b | Sérialisation JSON des DTO de lecture (`serde` `derive`, `camelCase`), identique à Jackson : ordre des composants des records, `null` explicites, nombres et booléens ; test unitaire sur un DTO de chaque type | `d2r-app` | fait |
  | 7 | Comparaison aux golden `golden/api/` (copiés dans `rust/testdata/golden/api/`) des réponses réussies des routes de lecture, sans HTTP : personnages, détail, coffres, objets d'un coffre, recherche d'objets (toutes les requêtes de l'index), uniques, sets, dossiers ; marqueurs (`<TIMESTAMP>`, `<REVISION>`…) remplacés comme côté Java. Les erreurs, `/api/status` (réglages, jeu lancé, planificateur) et les routes d'écriture viennent aux étapes 5 et 6. **Jalon** `cargo xtask verify` | `d2r-app` | fait |

### Étape 5 : écritures et système (`d2r-app`, `d2r-infra`)
- Archivage sans perte (`RG-ARC-…`), dossiers d'archive.
- Copie des sauvegardes (`RG-COP-…`) et git (`EF-GIT-…`).
- Détection de D2R, planificateurs (scan, scan en continu, copies).
- Réglages (`settings.json`, même format et mêmes priorités `RG-REG-…`).
- Historiques des scans et des copies, un fichier JSON chacun dans `history/` (plus de base, § 6).

Les tests de mutation portent sur tout ce qui écrit sur le disque.

- **Base de données abandonnée** (décision de l'utilisateur, 2026-12-09) : la vérification des licences de `sqlx` (2026-12-08 et 2026-12-09) n'a plus d'objet, ni `sqlx`, ni `rusqlite`, ni migrations (voir § 6).

- **Incréments prévus** (prévisionnels, ajustés au début de l'étape ; même cycle et mêmes vérifications qu'à l'étape 2) :

  | # | Incrément | Crate | État |
  |---|---|---|---|
  | 1 | Réglages : `settings.json` (même format, une clé par ligne, non ASCII échappé), priorités `RG-REG-…`, chemins Windows, langues, intervalles, `muleRegex`. Fidélité à trancher : le Java valide `muleRegex` avec `java.util.regex`, et le front l'emploie en expression JavaScript ; la crate `regex` de Rust n'a pas la même syntaxe (pas de lookaround, par exemple). **Décision de l'utilisateur (2026-12-09)** : validation par la crate `regex` (MIT ou Apache-2.0, temps linéaire) ; écart documenté : une expression avec lookaround ou référence arrière, acceptée par le Java, est refusée Livré : cas d'usage `settings::AppSettings` et port `SettingsStore` (`d2r-app`), adaptateur `JsonSettingsStore` (`d2r-infra`), `Language::parse`. Écarts au Java : écriture dans `settings.json.tmp` puis renommage (le Java écrivait directement) ; clés inconnues non gardées, comme le Java ; fins de ligne du système, comme Jackson (`\r\n` sous Windows) ; pas de langue courante globale ; texte de `InvalidMuleRegex` repris de `regex::Error` ; un `.` au milieu d'un chemin est retiré ; un fichier de réglages sans dossier parent s'écrit dans le dossier courant (le Java levait une NPE) ; un nombre hors des limites d'un double (`1e400`) rend le fichier illisible, un entier au-delà de u64 sature. Restent pour l'étape 6.4 (`d2r-server`) : syntaxe des arguments (`--d2r.saves-dir=…`, `-Dd2r.settings-file=…` passés par le setup), variable `D2R_SETTINGS_FILE`, valeurs invalides des variables (Spring refusait de démarrer et acceptait `yes` / `on` / `1`), emplacement par défaut et appel de `detect_saves_dir`. Pour l'incrément 4 : `updateBackup`, `Backup.active()`, `gitActive()`, `daily()` | `d2r-app`, `d2r-infra` | fait |
  | 2 | Détection de D2R par l'API Windows (sans `tasklist`, voir § 2), planificateur du scan et scan en continu | `d2r-infra` | à faire |
  | 3 | Archivage sans perte (`RG-ARC-…`) : déplacement sécurisé, retour arrière, refus si le jeu tourne ; dossiers d'archive | `d2r-app` | à faire |
  | 4 | Copie des sauvegardes (`RG-COP-…`) et son planificateur | `d2r-infra` | à faire |
  | 5 | git des sauvegardes (`EF-GIT-…`), testé sur un dépôt nu local | `d2r-infra` | à faire |
  | 6 | Historiques des scans et des copies (port `HistoryStore`, `history/scans.json` et `history/backups.json` du dossier de données (§ 6), chacun écrit dans un fichier temporaire puis renommé, bornés comme en Java : RG-BD-02 pour les scans, `HISTORY` de `BackupService` pour les copies ; illisible → historique vide et avertissement), routes `/api/scans` et historique / dernière copie. **Jalon** `cargo xtask verify` (mutations sur tout ce qui écrit) | `d2r-infra` | à faire |

### Étape 6 : API HTTP (`d2r-http`, `d2r-server`)
- Routes axum identiques et front compilé servi par le backend.
- Les tests de contrat rejouent les golden de l'étape 0.
- Le front Vue actuel fonctionne sans aucune modification : `BACKEND_URL` pointe vers le serveur Rust.

- **Incréments prévus** (prévisionnels, ajustés au début de l'étape ; même cycle et mêmes vérifications qu'à l'étape 2) :

  | # | Incrément | Crate | État |
  |---|---|---|---|
  | 1 | **Contrat d'abord** : `openapi.yaml` copié dans `rust/testdata/` (cargo-mutants ne voit que `rust/`), test qui compare les routes du routeur aux opérations du contrat (aucune route manquante ni en trop), et validation d'une réponse JSON contre les schémas du contrat (validateur écrit à la main pour le sous-ensemble d'OpenAPI utilisé, sans génération de code : pas de macro procédurale) | `d2r-http` | à faire |
  | 2 | Serveur axum, routes de lecture et `/api/status` ; erreurs `{ code, message }` (ordre `code` puis `message`) avec traduction en / fr des erreurs typées du domaine dans la langue de l'interface, et format de Spring `{ timestamp, status, error, path }` reproduit pour les erreurs que Spring traitait lui-même (route inconnue, méthode non permise, JSON mal formé, paramètre requis absent ou mal typé) | `d2r-http` | à faire |
  | 3 | Routes d'écriture (réglages, archivage, dossiers, copies, rescan) | `d2r-http` | à faire |
  | 4 | Front compilé servi par le backend, assemblage et cycle de vie dans `d2r-server` | `d2r-server` | à faire |
  | 5 | Tests de contrat : rejeu des golden `golden/api/` (en / fr), chaque réponse validée aussi contre `openapi.yaml`. **Jalon** `cargo xtask verify` | `d2r-server` | à faire |

### Étape 7 : fonctionnement en parallèle
- Le Java et le Rust tournent sur des **copies** des sauvegardes, avec deux ports.
- Un script compare leurs réponses sur toutes les routes (y compris après un archivage ou une copie sur une copie de test).
- On mesure le temps de démarrage, la durée d'un scan et la mémoire.

- **Incréments prévus** (prévisionnels, ajustés au début de l'étape ; même cycle et mêmes vérifications qu'à l'étape 2) :

  | # | Incrément | Crate | État |
  |---|---|---|---|
  | 1 | Script de comparaison Java / Rust sur des copies des sauvegardes, deux ports, toutes les routes | `outils` | à faire |
  | 2 | Comparaison après écritures (archivage, copie) sur des copies de test | `outils` | à faire |
  | 3 | Mesures : démarrage, durée d'un scan, mémoire | `outils` | à faire |

### Étape 8 : bascule et livraison Windows
- Installeur Windows du binaire Rust (Inno Setup gardé, ou MSI), sans Java embarqué.
- **Licences des dépendances livrées** (relevé le 2026-12-09) : l'installeur joint les textes et avis de licence des crates embarquées (MIT, Apache-2.0, Unicode-3.0, Zlib, ISC, BSD-3-Clause, CDLA-Permissive-2.0), générés par un outil comme `cargo about`, et la section Licence du README les mentionne.
- Reprise des réglages de l'installation existante (`settings.json`). L'historique repart de zéro (§ 6).
- **Lancement à l'ouverture de session** (décidé le 2026-12-08) à la place du service Windows. L'installeur inscrit le programme au démarrage de la session de l'utilisateur (clé `Run` de `HKCU` ou raccourci du dossier Démarrage) et supprime l'ancien service WinSW. Le programme tourne alors avec le compte de l'utilisateur : ses clés SSH, sa configuration git, son dossier « Saved Games » et ses lecteurs réseau sont accessibles sans réglage particulier. Il s'arrête à la fermeture de la session, et une seule instance tourne à la fois.
- **Garder le service en tête** : rien dans le code ne doit supposer une session interactive (pas de fenêtre ni de boîte de dialogue hors des adaptateurs entrants, chemins de données passés par la configuration et non déduits du profil). Le cycle de vie (démarrage, arrêt propre, signal d'arrêt) est isolé dans `d2r-server`, pour qu'un adaptateur « service Windows » (crate `windows-service`) puisse l'envelopper plus tard sans toucher au reste. Le dossier de données reste configurable (`C:\ProgramData\…` pour un service, profil de l'utilisateur pour la session).
- Version majeure (par exemple 1.0) et suppression du backend Java. La partie Linux a déjà disparu à l'étape 0.
- **Passe globale sur la documentation** (demande de l'utilisateur, 2026-12-08), en fin de migration : `README.md`, tout `doc/`, `llm.md`, `CLAUDE.md` et `.claude/agents/` sont relus en entier pour décrire le seul backend Rust. Il faut supprimer le Java (commandes Maven, JaCoCo, PIT, Spring, registres de `backend/`, agents `backend-*`), récrire l'architecture (crates, ports et adaptateurs à la place des paquets Java), et mettre à jour l'installation, la configuration, la base (SQLite), les tests et barrières (`cargo xtask verify` seul), la CI et la release. Il faut aussi retirer les copies devenues inutiles et leurs consignes de synchronisation (`gamedata/` et `rust/testdata/` contre `backend/`), et relire les renvois aux exigences `EF-` / `RG-` / `ENF-`. Le plan de migration lui-même passe alors en historique.
- **Mot-clé `DETTE` en anglais** (demande de l'utilisateur, 2026-12-08) : une fois le Java supprimé, le mot-clé refusé dans les registres passe en anglais (par exemple `DEBT`) à la fois dans `rust/xtask` (`ledger.rs`, ses tests et ses messages), dans le registre du front (en-tête de `frontend/coverage-ledger.txt` ; `frontend/scripts/coverage-gate.mjs` ne contrôle pas le mot-clé aujourd'hui) et dans les en-têtes de `rust/quality/*.txt`, puis dans `CLAUDE.md` et `doc/developpement/testing.md`. Jusque-là, il reste `DETTE` partout, règle commune au Java, au front et au Rust.

### Étape 9 (éventuelle) : client lourd Tauri
- **Préalable** : revue d'ergonomie du front Vue (piste « Interface » de la [roadmap](../fonctionnel/roadmap.md)).
- `d2r-desktop` : fenêtre native WebView2 avec le front Vue, zone de notification (ouvrir, copier maintenant, rescanner, état, quitter), notifications Windows, instance unique, lancement à l'ouverture de session au lieu du service.
- Côté front, un seul changement : le transport de `api.ts` (§ 5).
- Mise à jour automatique (décision 8) : `tauri-plugin-updater`, signée par une paire de clés gratuite du projet. `release.yml` publie l'installeur et le manifeste de mise à jour (`latest.json`) dans la release GitHub, et l'application propose la mise à jour au démarrage ou depuis la zone de notification.

## 4. Le front pendant la migration

- **Étape 1 à 8** : aucune modification. Le contrat de l'API est le même. Tout le front passe par `frontend/src/api.ts` (client `fetch` unique), ce qui facilite l'étape 9.
- **Préparation de l'étape 9**, possible dès maintenant en TDD côté front : isoler dans `api.ts` une interface de transport, avec `httpTransport` (`fetch`, actuel) et plus tard `tauriTransport` (`invoke`). Les vues ne changent pas.

## 5. Tauri : deux options d'intégration

| Option | Principe | Avantages | Inconvénients |
|---|---|---|---|
| A. HTTP local embarqué | l'application Tauri lance `d2r-http` sur `127.0.0.1` (port libre), et la fenêtre charge le front depuis ce serveur | aucun changement du front ; l'API reste disponible pour un navigateur ou des scripts | un port ouvert sur la machine ; deux chemins (fenêtre et navigateur) à garder cohérents |
| B. Commandes Tauri (`invoke`) | chaque route devient une commande Tauri qui appelle le même cas d'usage de `d2r-app` | pas de port réseau, sécurité Tauri (capabilities) ; plus rapide | transport `tauriTransport` à écrire côté front ; l'API REST disparaît, sauf si on garde aussi l'option A |

Recommandation : **A d'abord**, qui est immédiat et ne change rien au front. On passe à **B** si on veut supprimer le port. L'architecture du § 2 permet les deux sans toucher au métier.

## 6. Données et compatibilité

- **`settings.json`** : il est relu tel quel. Mêmes clés, même format : une clé par ligne, non ASCII échappé. Les installeurs le relisent ligne à ligne.
- **`parse-cache.bin`** : il n'est pas repris. Le cache Rust reste en mémoire et se reconstruit à chaque démarrage (mesure de l'incrément 3b de l'étape 4 : 40 ms pour 91 fichiers).
- **Base : abandonnée** (décision de l'utilisateur, 2026-12-09, qui remplace celle du 2026-12-08 : SQLite par défaut et base externe possible). En Java, la base H2 n'est relue que pour l'historique des scans (`/api/scans`) et celui des copies (dont la dernière copie) ; la recopie complète de chaque scan (personnages, coffres, objets, propriétés) n'est relue nulle part, l'application travaillant sur l'instantané en mémoire. Le Rust :
  - ne recopie plus les scans (EF-BD-01 et RG-BD-01 abandonnées pour le Rust) ;
  - garde les deux historiques, bornés comme aujourd'hui (RG-BD-02), par le port `HistoryStore` de `d2r-app`, **un fichier par usage**, rangés par nature dans le dossier de données (demande de l'utilisateur, 2026-12-09) :
    ```
    <dossier de données>/        ~/.d2r-save-manager, ou C:\ProgramData\D2RSaveManager pour le service
      settings.json              réglages (inchangé : format et emplacement relus par les installeurs)
      known_hosts                empreinte des serveurs git (inchangé)
      history/
        scans.json               historique des scans
        backups.json             historique des copies
    ```
    chaque fichier est écrit dans un fichier temporaire du même dossier puis renommé ; il est indépendant des autres (un fichier illisible donne un historique vide et un avertissement, sans toucher aux autres) et peut être supprimé sans risque ; un champ de version en tête permet de faire évoluer son format ;
  - n'a plus de `D2R_DB_URL`, de pilote ni de migrations, et le setup Windows perd le choix de la base ;
  - la question des objets non listés gardés pour la base (potions, piles vides, emplacement `socketed`, incréments 2a et 2c de l'étape 4) disparaît avec elle.
- **Historique : on repart de zéro** (décidé le 2026-12-08). Les historiques des scans et des copies de la base H2 ne sont pas repris, et le fichier des historiques commence vide. Le contenu des sauvegardes est relu au premier scan, et les dossiers de copies datés `AAAAMMJJ` restent sur le disque. L'ancienne base H2 n'est pas supprimée par l'installeur.
- **API REST** : le contrat est figé jusqu'à l'étape 8. Toute évolution passe d'abord par la spécification et le contrat.

## 7. Décisions (toutes prises avec l'utilisateur le 2026-12-08)

1. ~~**Langage**~~ : décidé le 2026-12-08, **Rust**. Tauri est en Rust, et le même cœur sert au serveur et au client lourd. Le binaire est natif, sans environnement d'exécution, et le front Vue est gardé. Points d'attention : courbe d'apprentissage (propriété, durées de vie, asynchrone), couverture des branches en nightly (décision 2). C# / .NET aurait facilité le service Windows et le registre, mais obligerait à garder une WebView2 ou à refaire l'interface.
2. ~~**Couverture des branches en Rust**~~ : décidé le 2026-12-08, **la règle actuelle est gardée** (100 % des lignes et des branches). Une chaîne nightly **épinglée** (date fixe, dans un `rust-toolchain` dédié à la mesure) sert uniquement à `cargo llvm-cov --branch`. La compilation, les tests ordinaires, `cargo-mutants` et la livraison utilisent la chaîne stable de `rust-toolchain.toml`. La nightly est mise à jour volontairement, par un commit, quand la mesure des branches passe en stable ou quand un outil l'exige.
3. ~~**Base de données**~~ : décidé le 2026-12-08 (SQLite par défaut, base externe possible, SQL Server abandonné), puis **remplacé le 2026-12-09 : plus de base**, historiques des scans et des copies dans `history/scans.json` et `history/backups.json` (§ 6).
4. ~~**Historique**~~ : décidé le 2026-12-08, on repart de zéro (§ 6).
5. ~~**Linux**~~ : décidé le 2026-12-08, suppression directe, au début de la migration (étape 0).
6. ~~**Environnement de développement**~~ : décidé le 2026-12-08, **Windows natif** pour le Rust (chaîne `x86_64-pc-windows-msvc`, Visual Studio Build Tools). La détection de `D2R.exe`, les chemins Windows, la zone de notification et WebView2 se testent alors pour de vrai. Conséquences :
   - le dépôt Rust est compilé depuis un dossier Windows (par exemple `C:\dev\D2RSaveManager`) : compiler sur `\\wsl$` est lent et peu fiable ;
   - Claude Code et ses agents tournent dans WSL et appellent `cargo.exe` par l'interopérabilité (comme `jlink.exe` aujourd'hui), avec des chemins `wslpath -w` (tranché le 2026-12-08, au lancement de l'étape 1). Ils travaillent dans le clone Windows `C:\dev\D2RSaveManager` (`/mnt/c/dev/D2RSaveManager`) ;
   - la CI ajoute un job `windows-latest` pour le Rust ;
   - le Java reste développé comme aujourd'hui, sous WSL, jusqu'à la bascule.
7. ~~**Service Windows ou lancement à l'ouverture de session**~~ : décidé le 2026-12-08, **lancement à l'ouverture de session**, dès l'étape 8. Le retour à un service reste possible (voir l'étape 8).
8. ~~**Signature et mise à jour automatique**~~ : décidé le 2026-12-08, **pas de signature Authenticode** (certificat payant). L'exécutable et l'installeur ne sont pas signés, comme aujourd'hui : Windows SmartScreen affiche un avertissement au premier lancement, et le README l'explique. **Mise à jour automatique avec Tauri, à l'étape 9** (pas avant) : `tauri-plugin-updater` vérifie chaque mise à jour avec une paire de clés gratuite générée par le projet, sans certificat payant, et les mises à jour sont publiées dans les releases GitHub. La clé privée reste hors du dépôt : elle est fournie à `release.yml` par un secret GitHub.

## 8. Autres éléments proposés

- **Outillage** (2026-12-09) : mutations de la CI réparties sur 4 runners (`cargo xtask verify --without-mutants`, `cargo xtask mutants --shard k/n`, `mutants-check`), livré ; ensuite, lecture des arguments de `xtask` par `clap` (`derive`, permis depuis l'autorisation d'`Unicode-3.0`).
- **Journalisation** : `tracing`, avec les mêmes messages qu'aujourd'hui (« Personnage X relu… », bilan du scan) et un fichier tournant dans le dossier de données.
- **Configuration** : un seul point d'entrée (réglages, puis variables `D2R_*`, puis défauts), avec les mêmes priorités. La configuration est testée sans démarrer le serveur.
- **Données du jeu** : embarquées dans le binaire (`include_bytes!`) et analysées au premier usage. Leurs licences (`LICENSE-*.txt`) restent livrées.
- **Performances** : objectifs mesurés à l'étape 7. Démarrage en moins d'une seconde, scan complet et scan en continu au moins aussi rapides que le Java, mémoire réduite, puisqu'il n'y a plus de JVM.
- **Sécurité** : écoute sur `127.0.0.1` uniquement. Avec Tauri : CSP stricte, capabilities limitées aux commandes de l'application, aucune ressource distante.
- **Robustesse des écritures** : fichier temporaire puis renommage, et retour arrière pour l'archivage. Ces règles serviront aussi au futur écrivain binaire de la copie d'objets (roadmap), conçu au § 2 bis dans `d2r-save`. Le port `SaveStore` est pensé dès maintenant pour l'accueillir.
- **Documentation** : à la bascule, une section « technique » Rust remplace la section Java ([architecture.md](../technique/architecture.md), [development.md](../developpement/development.md), [testing.md](../developpement/testing.md)). La spécification fonctionnelle reste inchangée : c'est le contrat.
- **Retour arrière** : jusqu'à l'étape 8, la branche `main` (Java) reste livrable. La première version Rust garde le même dossier de données, sans rien supprimer, pour pouvoir réinstaller la version Java si besoin.
- **Suivi** : une case à cocher par étape, ajoutée dans la [roadmap](../fonctionnel/roadmap.md) une fois le plan validé.
