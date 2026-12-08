# Stratégie de test

[← Index](../../llm.md)

Comment on teste, ce qui bloque une modification, et qui fait quoi. Les commandes de build sont dans [development.md](development.md).

## Principes

1. **TDD strict** : tout développement suit rouge → vert → refactorisation, par petits incréments. On écrit d'abord un test qui échoue, puis le code minimal qui le fait passer, puis on nettoie. Du code qu'aucun test ne fait exister n'a pas de raison d'être : une branche défensive inatteignable se supprime, elle ne se couvre pas.
2. **100 % de couverture est un plancher** : lignes **et** branches, classe par classe (backend) et fichier par fichier (front). La couverture dit seulement que chaque ligne a tourné, pas qu'un test aurait remarqué un changement.
3. **Les mutations posent la seconde question** : sur le code qui écrit sur le disque de l'utilisateur et sur la lecture binaire des sauvegardes, PIT modifie le code (condition inversée, appel supprimé, valeur de retour changée) et vérifie qu'un test échoue. Exemple réel de ce dépôt, à l'inventaire initial : supprimer l'appel `library.invalidate()` d'`ArchiveService.move` ne faisait échouer aucun test, alors que la classe était couverte à 82 %. Après un archivage, l'application aurait continué d'afficher le personnage à son ancienne place. (Ce mutant est tué depuis.)
4. **Des ensembles exacts, pas de seuil** : aucune barrière n'a de pourcentage à baisser. Chacune compare un rapport à un registre versionné, ligne à ligne, dans les deux sens. Un nouvel écart fait échouer ; une ligne de registre devenue inutile aussi, pour qu'elle soit retirée. Un « le score a un peu baissé » ne peut donc pas passer inaperçu, et le registre ne peut que rétrécir.
5. **Déterminisme** : les barrières ne dépendent ni des vraies sauvegardes ni du réseau. Les tests sur vraies sauvegardes (`RealSavesTest`, `DescribeDumpTest`) se lancent à part et ne comptent pas dans la couverture.

## Les barrières

| Côté | Commande | Ce qui doit passer |
| --- | --- | --- |
| Backend | `cd backend && mvn -B clean verify` | tests unitaires, puis `CoverageLedgerTest` (JaCoCo), `PitSurvivorLedgerTest` (PIT) et `LedgerTest` |
| Front | `cd frontend && npm run test:coverage && npx vue-tsc --noEmit` | tests Vitest, `scripts/coverage-gate.mjs`, types |
| Backend Rust (migration) | `cd rust && cargo xtask verify` (sous Windows, voir [development.md](development.md)) | `cargo fmt --check`, `clippy -D warnings`, tests, couverture (`cargo llvm-cov --branch`), mutations (`cargo-mutants`), `cargo deny`, avec les registres `rust/quality/` |

Une étape n'est terminée que si ces commandes passent. Les constructions (`package -DskipTests`, `start.sh`, installeurs) ne lancent pas ces barrières. `mvn verify` prend une vingtaine de secondes, `npm run test:coverage` quelques secondes.

### Backend : couverture (JaCoCo)

- `jacoco-maven-plugin` instrumente les tests. Le rapport `target/site/jacoco/` (HTML et `jacoco.csv`) est produit dans `post-integration-test`.
- `quality/CoverageLedgerTest` (exécution surefire `quality-gates`, phase `verify`) lit `jacoco.csv`. Chaque classe, imbriquées comprises, doit avoir 0 ligne et 0 branche manquée, sauf si elle est inscrite dans `src/test/resources/quality/coverage-ledger.txt`.
- Le test échoue aussi si une classe inscrite est devenue complète (il faut la retirer), si une classe inscrite n'existe plus, ou si une ligne n'a pas de justification.

### Backend : mutations (PIT)

- **Cibles** :
  - le code qui crée, déplace, copie ou écrit des fichiers de l'utilisateur, soit `d2r.savemanager.backup.*`, `ArchiveService`, `SaveFiles` et `AppSettings` (qui écrit `settings.json`, relu par les installeurs) ;
  - les parseurs (`d2r.savemanager.parser.*`) : une erreur de lecture binaire fausse silencieusement tout ce qui suit (objets, propriétés, positions).
  Étendre la liste se décide (voir « Décisions ») ; les mutants des nouvelles cibles sont alors tués par des tests.
- `pitest-maven` (avec le plugin JUnit 5) s'exécute dans `post-integration-test`, sur 4 fils, et produit `target/pit-reports/` (`mutations.xml`, `index.html`). Aucun `mutationThreshold`.
- `quality/PitSurvivorLedgerTest` compare les mutants `SURVIVED` et `NO_COVERAGE` à `src/test/resources/quality/pit-survivors.txt`. La comparaison est un multi-ensemble : un même mutant peut apparaître plusieurs fois dans une méthode.
- La clé d'un mutant est `Classe#méthode | mutateur | description`, sans numéro de ligne, pour qu'une modification ailleurs dans le fichier ne change pas le registre.
- Un mutant survivant se règle de deux façons :
  - il est **tué par un nouveau test** (cas normal) ;
  - il est **inscrit avec une justification qu'un relecteur peut contester**. Par exemple : « mutant équivalent : la borne `>=` / `>` donne le même résultat car la valeur est toujours paire ». « Difficile à tester » n'est pas une justification.

### Front : couverture (Vitest)

- Vitest 5 tourne dans `happy-dom`, avec `@vue/test-utils` pour les composants. La couverture V8 porte sur **tous** les fichiers `src/**/*.{ts,vue}`, même ceux qu'aucun test n'importe.
- `scripts/coverage-gate.mjs` lit `coverage/coverage-summary.json` et applique la même règle d'ensemble exact avec `frontend/coverage-ledger.txt`.
- Il n'y a pas encore de test de mutation côté front. Ajouter Stryker est une décision à prendre (voir « Décisions »).

### Backend Rust : `cargo xtask verify`

L'outil des barrières est la crate `rust/xtask`, testée comme le reste (100 % des lignes et des branches, mutations). `cargo xtask verify` lance dans l'ordre :
1. `cargo fmt --all --check`, 2. `cargo clippy --workspace --all-targets -- -D warnings`, 3. `cargo test --workspace` : un échec arrête la vérification ;
4. **couverture** : `cargo +<nightly> llvm-cov --branch --workspace --json --summary-only`, avec la nightly épinglée de `rust/rust-toolchain-coverage.toml` (décision 2 du plan de migration : la mesure des branches n'existe qu'en nightly ; tout le reste utilise la stable de `rust/rust-toolchain.toml`). Chaque fichier doit avoir 0 ligne et 0 branche manquée, sauf s'il est inscrit dans `rust/quality/coverage-ledger.txt` (clé : chemin relatif à `rust/`, `xtask/src/ledger.rs`). Un binaire lancé par un test d'intégration (`env!("CARGO_BIN_EXE_…")`) est mesuré : c'est ainsi que les `main` sont couverts. Un `main` rend un `ExitCode` : `std::process::exit` empêche l'écriture des données de couverture sous Windows ;
5. **mutations** : `cargo mutants --workspace --output target`, sur le périmètre de `rust/.cargo/mutants.toml` (comme PIT : les parseurs de `d2r-save`, le code de `d2r-infra` qui écrit sur le disque, et `xtask`). Les mutants manqués (`MissedMutant`) et en délai dépassé (`Timeout`) sont comparés à `rust/quality/mutants-survivors.txt` (clé : `<fichier>: <description de cargo-mutants>`, sans ligne ni colonne). Les mutants non viables (qui ne compilent pas) sont ignorés. Le code de sortie de cargo-mutants ne compte pas, seul son rapport `outcomes.json` ;
6. `cargo deny check` (`rust/deny.toml`) : licences permises (aujourd'hui `MIT` et `Apache-2.0` ; une nouvelle licence est une décision), avis de sécurité RustSec (il faut `git` dans le PATH Windows), sources limitées à crates.io.

Les écarts des étapes 4 et 5 (et un registre absent ou illisible) n'arrêtent pas la suite : on voit tout d'un coup. La sortie se termine par `BARRIÈRES OK` (code 0) ou `<n> écart(s)` (code 1).

## Les registres

Format commun : une ligne par exception, `clé | justification`. Les lignes vides et `#…` sont ignorées.

| Registre | Clé |
| --- | --- |
| `backend/src/test/resources/quality/coverage-ledger.txt` | nom de classe JaCoCo (`d2r.savemanager.library.SaveLibrary.Snapshot`) |
| `backend/src/test/resources/quality/pit-survivors.txt` | `Classe#méthode \| mutateur \| description` |
| `frontend/coverage-ledger.txt` | chemin depuis `frontend/` (`src/components/ItemGrid.vue`) |
| `rust/quality/coverage-ledger.txt` | chemin depuis `rust/` (`xtask/src/main.rs`) |
| `rust/quality/mutants-survivors.txt` | `<fichier>: <description>` (`xtask/src/ledger.rs: replace > with >= in compare`) ; la clé est ce qui précède le **dernier** ` \| `, car une description peut en contenir un |

Les registres Rust démarrent vides (étape 1 de la migration) et n'ont jamais de ligne `DETTE` : `xtask` la refuse.

Les justifications qui commencent par **`DETTE`** forment l'inventaire du 2026-12-07 : le code écrit avant cette stratégie. Elles ne justifient rien, elles comptent ce qu'il reste à faire. Règles :

- on n'ajoute **jamais** de ligne `DETTE` ;
- une nouvelle ligne demande une vraie justification, et l'accord de l'utilisateur ;
- toucher une classe ou un fichier inscrit en `DETTE` est l'occasion de la couvrir et de retirer sa ligne. La barrière l'impose dès que la couverture atteint 100 %.

### État de départ (2026-12-07)

| | Couvert | Registre |
| --- | --- | --- |
| Backend, lignes / branches | 47 % / 42 % (1 453 / 3 071 lignes) | 74 classes |
| Backend, mutants PIT | 236 tués sur 375 | 139 lignes (41 survivants, 98 non couverts) |
| Front, lignes | 4,5 % | 32 fichiers sur 34 (seuls `freeSpace.ts` et `store.ts` sont complets) |

### État courant

| Date | Front | Backend |
| --- | --- | --- |
| 2026-12-07 | 66,4 % des lignes, 7 fichiers au registre (`App.vue`, `main.ts`, `BackupView`, `CharacterDetail`, `CharactersView`, `ItemsView`, `StashDetail`) : tous les modules TypeScript et 18 composants sont complets (dont `CharacterLayout`, `FolderSidebar`, `ScansView`) | paquet `parser` à 100 % (10 classes retirées du registre), tous ses mutants tués ; les 3 mutants équivalents ont disparu en simplifiant le code (`BitReader.readBits`, `ItemParser.readStatList` et `readComplete`). `ArchiveService`, `SaveFiles` et `AppSettings` à 100 %, tous leurs mutants tués (34 lignes retirées de `pit-survivors.txt`, 4 classes de `coverage-ledger.txt`) ; `GitSync` à 100 % et tous ses mutants tués (25 lignes retirées), `ApiController` testé pour `/api/backup` |
| 2026-12-08 | 89,6 % des lignes, 3 fichiers au registre (`BackupView`, `CharactersView`, `ItemsView`) : `App.vue`, `main.ts`, `CharacterDetail` et `StashDetail` complets (5 branches mortes de `StashDetail` supprimées) | paquet `persistence` à 100 % (10 classes retirées, plus `Models.CharacterInfo` couverte au passage) : `ScanStoreTest` sur H2 en mémoire sans Spring (`H2Jpa`), coutures `ScanStore.em` et `buildStamp(InputStream)`, branche morte de `ItemEntity.join` supprimée. Paquet `backup` à 100 % : `BackupRun`, `BackupService` (et `Copy`) et `BackupScheduler` retirés de `coverage-ledger.txt` (4 lignes), leurs 79 mutants tués : `pit-survivors.txt` est vide. Les mutants équivalents ont disparu en simplifiant le code (troncature sans comparaison de longueur, booléen `namesFull`, `gameWasRunning` remplacé par `lastGameBackup != null`, `setPoolSize(1)` redondant retiré). Coutures sans changement de comportement : déplacement atomique remplaçable (`BackupService.atomicMove`), horloge de l'ordonnanceur (`BackupScheduler.scheduler.getClock()`), `gameCheck` appelable par les tests |
| 2026-12-08 (suite) | **100 % des lignes et des branches, registre vide** (517 tests, 34 fichiers) : `ItemsView` (31 tests), `CharactersView` (50 tests) et `BackupView` (40 tests) complets. Simplifications : 10 dans `CharactersView` (assertions `!` sur des valeurs toujours présentes, `toggle(c, e: MouseEvent)`, `v-if` réduits) ; `CharacterDetail.hiddenCells` toujours renseigné (`api.ts` : `hiddenCells` obligatoire) ; 10 branches mortes de `BackupView` retirées (heure quotidienne et message git déjà validés par le backend, clé `backup.invalidTime` supprimée, libellé de déclencheur sans repli, règles CSS `.badge.trig.scheduled` / `.live` inutilisées). Les fonctions sont à 99,8 % (595 / 596) : la barrière ne compte que lignes et branches | `ApiController` à 100 % : `ApiControllerTest` réécrit (32 tests, vrais services sur une copie des sauvegardes de référence), 16 classes retirées de `coverage-ledger.txt` (`ApiController` et ses 4 corps de requête, 10 DTO de `Models`, `SaveLibrary.ItemQuery`, `ItemDescriber.SetMemberDef`) ; 337 tests. Reste 15 classes : paquet `library`, `gamedata`, `describe`, `GameDataConfig`, `D2rSaveManagerApplication` |
| 2026-12-08 (library, 1) | | `GameProcess`, `ScanScheduler` et `ParseCache` à 100 %, retirés de `coverage-ledger.txt` (12 lignes restantes) ; 381 tests, PIT : 661 mutants tous détectés. Nouveaux : `GameProcessTest` (7, un script du `@TempDir` tient lieu de `tasklist.exe`), `ScanSchedulerTest` (14, horloge de test, attentes bornées) ; `ParseCacheTest` +8 ; `SaveLibraryTest` +15 (cycle de scan : instantané, `invalidate`, écouteur en erreur, `refreshIfChanged`, dossiers illisibles). Coutures : `GameProcess.osName` / `wslTasklist` / `timeout` (champs, `detect()` non statique), `ScanScheduler.scheduler.getClock()` et `liveCheck` appelable par les tests, `ParseCache.codeStamp(Function<String, InputStream>)`. Changement : une classe d'analyse introuvable ou illisible fait échouer `codeStamp` (au lieu d'être ignorée). Reste dans `library` : `SaveLibrary` (scan, personnages, coffres, recherche) et `Models.OccupiedCells` |
| 2026-12-08 (library, 2) | | `SaveLibrary`, scan du dossier : `SaveLibraryTest` +5 (tri des dossiers d'archive sans casse, fichiers compagnons sans extension ni `.fltr`, `archiveCounts`, `character(null, …)`, personnage illisible archivé) ; 386 tests. Branches mortes supprimées : `else if d2i` devenu `else`, attributs du scan passés à `scanCharacter` / `scanStash` / `cached` / `addSource` (`modifiedOf` et ses ternaires supprimés), `parent == null` dans `logReload`, message `"Fichier illisible"` de repli, `setItemId != null` redondant dans `setInfo`. `SaveLibrary` : 38 lignes et 88 branches manquées (44 et 103 avant), reste au registre (personnages, coffres, recherche) |
| 2026-12-08 (gamedata) | | `GameDataConfig`, `Models.OccupiedCells` et le paquet `gamedata` à 100 % : 8 classes retirées de `coverage-ledger.txt` (`CodecTables`, `StringTable`, `StringTable.Entry`, `GameData`, `GameData.Lazy`, `TxtTable`, `GameDataConfig`, `Models.OccupiedCells`) ; 407 tests, PIT : 661 mutants tous détectés. Nouveaux : `GameDataConfigTest` (3, méthodes `@Bean` appelées directement, `CorsRegistry` réel, sans Spring), `StringTableTest` (3, `testdata/strings.json`), aide `parser/TestSaves.characterWithCompactItem` ; `GameDataTest` +9, `SaveLibraryTest` +1 (potion : `hiddenCells`). Simplifications, vérifiées sur les vraies tables du jeu : bornes d'identifiant de stat, code d'objet en double (`putIfAbsent`), catégorie par `type2`, `type.isEmpty()` de `is`, lignes « Expansion » de `sets.txt` non enregistrées, `continue` et défauts morts de `loadRunewords` / `loadSkills`, `StringTable.entry(int)` et `byId` inutilisés supprimés, `try` / `catch (IOException)` mort de `StringTable.load` retiré (Jackson 3 ferme le flux), `Entry.text` sans test `null`, `GameData.Lazy.get` `synchronized`. Couture : `TxtTable.read(InputStream)`. Reste 4 classes : `SaveLibrary` (35 lignes, 85 branches), `ItemDescriber` (23, 87), `TextFormat` (12, 24), `D2rSaveManagerApplication` (test de démarrage Spring, décidé par l'utilisateur) |
| 2026-12-08 (describe) | | Paquet `describe` à 100 % : `ItemDescriber` et `TextFormat` retirés de `coverage-ledger.txt` ; 436 tests, PIT : 661 mutants tous détectés. Nouveaux : `TextFormatTest` (13 : variantes et genres, `formatName`, `format`) et `ItemDescriberTest` (21, `ParsedItem` construits en test sur les vraies tables : valeurs permises par les champs binaires mais absentes des sauvegardes de référence, comme qualité 12, unique / set / mot runique inconnus, affixes vides, fonctions de description 11 à 28). Simplifications vérifiées par un vidage complet avant / après (stats 0 à 519 et tous les objets des sauvegardes de référence, en EN et en FR : aucune différence) et par script sur les tables : `TextFormat` n'accepte plus `null`, ne gère plus que les balises de genre en tête, `%%`, `%0..%9` et `[+]d/i/u/s` ; `ItemDescriber` lit la base par `data.item` (code inconnu : exception, comme le parseur), qualité par index, plus de replis de catégorie, de taille ≤ 0, de groupe vide, de `descstrneg` vide, ni de calcul par défaut hors fonction 19. Reste 2 classes : `SaveLibrary` (35 lignes, 85 branches) et `D2rSaveManagerApplication` |
| 2026-12-08 (library, 3) | | `SaveLibrary` à 100 % (566 lignes, 281 branches), retirée de `coverage-ledger.txt` : tout le paquet `library` est couvert ; 457 tests, PIT : 661 mutants tous détectés. `SaveLibraryTest` +8 (emplacements de tous les objets, mercenaire, cadavre et golem, classe et version du jeu, potions du cube et du coffre, noms des coffres, coffres archivés lisibles ou non, onglet illisible, piles sans taille) ; `SaveLibrarySearchTest` nouveau (13 : filtres, facettes, groupes d'exemplaires, pagination bornée, tris, requêtes particulières ; un scan par classe dans un `@TempDir` statique) ; nouvelles fabriques de `parser/TestSaves` (personnage complet, objets compacts, piles, onglets). Simplifications : champ `scanStats` supprimé (cache jamais utile), `classId >= 0`, replis `invWidth` / `invHeight` nuls, `normalize(null)`, `alt.length() > 1`. Branches gardées et testées, car permises par le format (sauvegarde abîmée) : emplacement porté 0 ou ≥ 13, page « autre », classe ≥ 8, version du jeu inconnue, qualité inconnue (en dernier dans les facettes et le tri), pile sans taille. Reste 1 classe : `D2rSaveManagerApplication` |
| 2026-12-08 (Spring) | | **Registre de couverture backend vide : 100 % des lignes et des branches sur les 93 classes.** `D2rSaveManagerApplicationTest` (1 test, ~2,5 s) appelle vraiment `main` (contexte récupéré par `SpringApplication.withHook`), puis attend le scan de démarrage par `GET /api/status` (port aléatoire) : beans, Tomcat, JPA / Hibernate sur H2, Jackson 3 et scan sont exercés. Isolation par arguments `--` (prioritaires sur les variables d'environnement) : port 0, base H2, `settings.json` (et donc `parse-cache.bin`) et copie des sauvegardes de référence dans le `@TempDir`, scans automatiques et copie désactivés ; `~/.d2r-save-manager` inchangé (dates vérifiées). Exclu de PIT (`excludedTestClasses`). 458 tests, PIT : 661 mutants tous détectés, `pit-survivors.txt` vide |
| 2026-12-08 (reanimate) | | Correction : la stat 155 `item_reanimate` (Tomb Reaver, Faith) nomme le monstre (« 10% Reanimate as: Returned » / « 10% ranimé(s) sous forme de : Ranimé ») au lieu d'un texte tronqué. `ItemDescriberTest` +2 (rouge vérifié : nom absent), table `ItemDescriber.MONSTERS` réduite à l'indice 1, `#<indice>` si inconnu ; 460 tests, PIT : 661 mutants tous détectés, registres vides |
| 2026-12-08 (sans Linux, branche `migration-langage`) | Textes du conteneur Podman retirés : clé `backup.dirContainer` supprimée (aide du dossier des copies), parenthèse Podman de `scans.liveHint` retirée ; `BackupView.test.ts` et `ScansView.test.ts` adaptés (rouge vérifié), texte FR de l'aide du scan en continu désormais testé. 517 tests, 100 % des lignes et des branches, registre vide | inchangé |
| 2026-12-08 (golden lecture et description, branche `migration-langage`) | | Étape 0 de la migration : `golden/GoldenFilesTest` (25 tests, ~0,7 s) fige la sortie Java sur les 8 sauvegardes de référence dans `golden/` à la racine (24 fichiers, 1,6 Mo) : lecture brute (`parse/`) et `DescribedItem` complets en EN et en FR (`describe/en`, `describe/fr`). Compare par défaut (rouge vérifié : 24 échecs « Fichier golden manquant »), réécrit avec `-Dgolden.update=true`, échoue sur un fichier orphelin. JSON à clés triées, format de `serde_json::to_string_pretty`. Aucun code de production changé ; 485 tests, PIT : 661 mutants tous détectés, registres vides |
| 2026-12-08 (golden de l'API, branche `migration-langage`) | | `golden/ApiGoldenFilesTest` (189 tests, ~7,5 s), 2e test Spring décidé par l'utilisateur : deux démarrages (interface et objets en `en`, puis en `fr`) sur une copie des sauvegardes de référence plus `Archive/Lydia.d2s`, 94 requêtes par langue figées dans `golden/api/` (188 fichiers, 3,4 Mo) : toutes les routes GET, 32 recherches, 15 erreurs GET et 22 erreurs des autres verbes refusées avant toute modification. Ordre des champs servi par Jackson conservé ; normalisations listées dans `golden/README.md` (`<SAVES_DIR>`, `<TIMESTAMP>`, `<DURATION>`, `<REVISION>`, ordre `code` puis `message`) ; dates des fichiers fixées, `GameProcess` remplacé par un jeu arrêté. Rouge vérifié (188 échecs), vert stable sur deux lancements. Utilitaires communs `TestApplication` (démarrage, attente du scan par `/api/scans`, requêtes), `golden/Golden` et `golden/GoldenJson` ; `D2rSaveManagerApplicationTest` passe par `TestApplication`. Exclu de PIT. 674 tests, PIT : 661 mutants tous détectés, registres vides |
| 2026-12-08 (ordre des erreurs, branche `migration-langage`) | | Correction révélée par les golden de l'API : `ApiExceptionHandler` servait `{ code, message }` par `Map.of`, dont l'ordre d'itération change d'une JVM à l'autre ; corps construit dans une `LinkedHashMap` (toujours `code` puis `message`). `ApiExceptionHandlerTest` vérifie un corps ordonné (`SequencedMap`) dans cet ordre (rouge vérifié : 4 échecs, déterministe) ; normalisation d'ordre retirée d'`ApiGoldenFilesTest`, golden inchangés. PIT : 661 mutants tous détectés, registres vides |
| 2026-12-08 (contrat OpenAPI, branche `migration-langage`) | | Contrat voulu [`doc/technique/openapi.yaml`](../technique/openapi.yaml) (OpenAPI 3.1, 22 opérations, `additionalProperties: false`, enums des valeurs fermées, deux formats d'erreur). `golden/OpenApiContractTest` (191 tests, sans Spring, exclu de PIT) valide chaque golden de l'API (requête, code HTTP, Content-Type, corps ; marqueurs remplacés par une valeur typée) et exige que chaque opération soit exercée, sauf la liste exacte `NOT_EXERCISED` (`POST /api/rescan`, `POST /api/backup/run`) ; mots-clés de schéma inconnus refusés. Rouge vérifié (contrat vide : 189 échecs). Bibliothèque `com.networknt:json-schema-validator` 3.0.9 en scope `test` (Jackson 3, absente du jar). 865 tests, PIT : 661 mutants tous détectés, registres vides |
| 2026-12-08 (fin de l'étape 0, branche `migration-langage`) | | `ApiGoldenFilesTest` : deux requêtes de plus, 96 par langue (192 fichiers dans `golden/api/`, 193 tests) : `error-backup-run-without-dir` (`POST /api/backup/run` sans dossier des copies, `400 BAD_REQUEST`, sans effet de bord) et `rescan` (`POST /api/rescan`, en dernière requête, `Status` avec le déclencheur `MANUAL`). Rouge vérifié (golden manquants), golden produits par `-Dgolden.update=true`, aucun golden existant modifié. `OpenApiContractTest` (194 tests) : chaque opération du contrat est exercée, liste `NOT_EXERCISED` et test `notExercisedListIsExact` supprimés (rouge vérifié : liste devenue fausse). `mvn -B clean verify` : 872 tests, PIT 661 mutants tous tués, registres conformes. |
| 2026-12-08 (étape 1 de la migration, branche `migration-langage`) | inchangé | Java inchangé. **Backend Rust** : espace de travail Cargo `rust/` (crates vides `d2r-save`, `d2r-core`, `d2r-app`, `d2r-infra`, `d2r-http`, binaire `d2r-server`) et barrières `cargo xtask verify` (63 tests : 61 dans `xtask` — `ledger` 12, `coverage` 9, `mutations` 10, `verify` 22, `command` 4, `cli` 4 —, `xtask/tests/usage.rs` et `d2r-server/tests/startup.rs`). Couverture : 100 % des lignes et des branches, `rust/quality/coverage-ledger.txt` vide ; mutations : 65 mutants, 61 pris, 4 non viables, 0 manqué, `rust/quality/mutants-survivors.txt` vide ; `cargo deny` sans écart. Les mutants équivalents ont disparu en simplifiant le code (`match … .cmp(&0)` dans `ledger::compare`) ; deux gardes de `mutations::gaps` tuées par des cas de format inattendu |
| 2026-12-08 (étape 2 de la migration, 1 : `TxtTable` et `BitReader`, branche `migration-langage`) | inchangé | Java inchangé. **Rust**, `d2r-save` : `txt_table` (10 tests, port de `TxtTable` : BOM, `\r`, colonnes sans casse et première gagnante, retrait des caractères ≤ U+0020 comme `String.trim`, entiers et booléens) et `bit_reader` (16 tests, port de `BitReader` et de `BitReaderTest` : bits de poids faible d'abord, 32 bits au plus, fin des données avec sa position, aperçu, alignement, chaînes fixes, 8 bits et 7 bits, UTF-8 invalide remplacé par U+FFFD), erreur typée `ReadError`. Rouge vérifié pour chaque incrément (`todo!()`, puis l'assertion du retrait des espaces). 89 tests dans l'espace de travail ; `cargo xtask verify` : 100 % des lignes et des branches, mutations de `d2r-save` 100 mutants (98 tués, 2 non viables, 0 manqué), registres vides, `cargo deny` sans écart. Les bits sont assemblés par `+` et non par `\|`, pour que le mutant `^` ne soit pas équivalent |
| 2026-12-08 (étape 2 de la migration, 2 : Huffman et tables de codage, branche `migration-langage`) | inchangé | Java inchangé. **Rust**, `d2r-save` : `huffman` (6 tests : aller-retour des 37 symboles par un `BitWriter` de test, partagé avec `bit_reader`, les 512 motifs de 9 bits dont un seul sans symbole, fin des données ; table recalculée à l'exécution, car la `const fn` n'est évaluée qu'à la compilation et échappait à la couverture) et `codec_tables` (10 tests sur les vraies tables 97, 99 et 105 et sur de petites tables : choix de la version, stats, `*ID` / `ID` / numéro de ligne, dernière ligne gagnante, bases d'objets, premier code gagnant, descendants par `Equiv1` / `Equiv2` avec cycle, erreurs `UnknownStat` et `UnknownItem`). Rouge vérifié pour chaque incrément. 105 tests dans l'espace de travail ; `cargo xtask verify` : 100 % des lignes et des branches, 0 mutant manqué, registres vides, `cargo deny` sans écart |
| 2026-12-08 (étape 2 de la migration, 3 : objet compact, branche `migration-langage`) | inchangé | Java inchangé. **Rust**, `d2r-save` : `item` (13 tests, octets construits par l'`BitWriter` de test, qui reçoit la table Huffman et l'écriture des codes et des noms 7 / 8 bits) : rune entière avec les valeurs par défaut du Java, drapeaux masqués, position rangée ou au sol, oreille, noms 7 bits jusqu'à v97, or, données de royaume, difficulté de quête et son Save Add, taille de pile selon la version (99, 100-101 par liste, 102 et après par bit), erreurs enveloppées avec code et position. Rouge vérifié. 118 tests dans l'espace de travail ; `cargo xtask verify` : 100 % des lignes et des branches, 0 mutant manqué, registres vides. Constantes de drapeaux combinées par `+` (cargo-mutants mute aussi les initialiseurs de `const`) |
| 2026-12-08 (étape 2 de la migration, 4 : objet complet, branche `migration-langage`) | inchangé | Java inchangé. **Rust**, `d2r-save`, `item` : 6a (20 tests : objet acheté au joueur, champs communs, données de chaque qualité, cas de la qualité normale, oreille et nom personnalisé 7 / 8 bits, royaume, défense et durabilité avec leur Save Add sur des tables de test, or, quantité selon la version, chasses, liste de stats, taille de pile, erreurs enveloppées ; test de l'erreur provisoire erreur provisoire retiré) et 6b (8 tests : stats appariées et leur Save Add, bonus de set par bit du masque, mot runique et objets sertis, sertis imbriqués, erreur d'un serti enveloppée une seule fois, chroniques compacte et complète plafonnée à 8, aucune chronique jusqu'à v99). Rouge vérifié pour 6a et 6b. 145 tests dans l'espace de travail (82 dans `d2r-save`) ; `cargo xtask verify` : 100 % des lignes et des branches, 0 mutant manqué, registres vides |
| 2026-12-08 (étape 2 de la migration, code Rust passé en anglais, branche `migration-langage`) | inchangé | Java inchangé. **Rust** : refactorisation sans changement de comportement. Identifiants, noms de fichiers (`git mv`) et de tests, commentaires et en-têtes des registres de `rust/quality/` passent en anglais (règle de `CLAUDE.md`), avec les noms du Java quand ils existent (`BitReader`, `TxtTable`, `CodecTables`, `Item`, `ReadError`). Les messages de `xtask` (`BARRIÈRES OK`…), le mot-clé `DETTE` et le dossier `donnees/` restent en français. Toujours 145 tests ; `cargo xtask verify` : 100 % des lignes et des branches, 0 mutant manqué, registres vides, `cargo deny` sans écart |

### Ordre de résorption proposé

1. Fait : tous les mutants survivants (paquet `backup`, `ArchiveService`, `SaveFiles`, `AppSettings`, `GitSync`).
2. Fait : `persistence/` (`ScanStore` et entités) sur H2 en mémoire, puis `ApiController` avec les vrais services sur une copie des sauvegardes de référence.
3. Fait : `library` (`SaveLibrary`, `GameProcess`, `ScanScheduler`, `ParseCache`), paquets `gamedata` et `describe`, `GameDataConfig`, avec les sauvegardes de référence de `src/test/resources/saves/` et des objets construits en test.
4. Fait : `D2rSaveManagerApplication`, par un test de démarrage Spring (seul écart à la règle « pas de Spring dans les tests », accepté par l'utilisateur le 2026-12-08). Les deux registres de couverture et celui des survivants PIT sont vides.
5. Front : modules TypeScript, puis composants, du plus petit au plus gros. Fait : registre front vide depuis le 2026-12-08.

## Niveaux de test

| Niveau | Où | Rôle |
| --- | --- | --- |
| Unitaire backend | `backend/src/test/java/…` (par paquet) | logique pure et services, avec de faux collaborateurs et des fichiers dans un `@TempDir` |
| Unitaire front | `frontend/src/**/*.test.ts` | modules et composants, API simulée par `vi.spyOn(api, …)` |
| Barrières | `quality/` (backend), `scripts/coverage-gate.mjs` (front) | couverture et mutations, voir plus haut |
| Golden (migration) | `golden/GoldenFilesTest`, `golden/ApiGoldenFilesTest` et `golden/OpenApiContractTest` (contrat), fichiers dans [`golden/`](../../golden/README.md) | sortie Java figée (lecture brute, description EN / FR, réponses de l'API en / fr) à laquelle le futur backend Rust est comparé au caractère près ; dans `mvn test` et `verify` |
| Vraies sauvegardes | `RealSavesTest` (`D2R_SAVES_DIR=… mvn test -Dtest=RealSavesTest`) | non-régression de lecture sur un vrai jeu, en lecture seule, hors barrière |
| Vérification visuelle | page temporaire `zz-shot.html` et Edge headless (voir CLAUDE.md) | rendu d'un changement d'interface, ponctuel |

Conventions des tests backend :
- JUnit 5 sans Spring ni Mockito. Deux exceptions, décidées par l'utilisateur le 2026-12-08 et exclues de PIT : `D2rSaveManagerApplicationTest`, test de démarrage qui détecte les ruptures des montées de version de Java / Spring Boot / Hibernate, et `golden/ApiGoldenFilesTest`, qui fige les réponses HTTP réelles pour la migration. Tous deux démarrent l'application par `TestApplication` (arguments `--` vers un `@TempDir`) ; n'en ajoute pas d'autre sans accord. Mockito affiche un avertissement d'auto-attachement d'agent sur les JDK récents ; on écrit donc de petits faux à la main : sous-classe de `GameProcess`, `SaveLibrary` construite avec des dépendances `null` quand seul `invalidate()` sert, `Proxy` pour un dépôt. Quand une erreur d'entrée-sortie ne peut pas être provoquée sur un vrai disque, la classe isole l'appel système dans une méthode package-private qu'un test redéfinit (`ArchiveService.moveFile`).
- Persistance (`persistence/`) : `H2Jpa` (dans `src/test/java/d2r/savemanager/persistence/`) démarre Hibernate sans Spring, par `jakarta.persistence.PersistenceConfiguration` (JPA 3.2), sur une base H2 en mémoire propre à chaque test (`jdbc:h2:mem:<uuid>;DB_CLOSE_DELAY=-1`, `hbm2ddl.auto=create-drop`, nommage `CamelCaseToUnderscoresNamingStrategy` comme Spring Boot). `@Transactional` ne s'applique pas sans Spring : le test ouvre et valide lui-même la transaction (`H2Jpa.inTransaction`). Le dépôt `ScanRunRepository` est un `Proxy` adossé à l'EntityManager (les requêtes que Spring Data déduirait des noms de méthodes). Le test fournit l'EntityManager par le champ package-private `ScanStore.em` ; la version de l'application se teste par `ScanStore.buildStamp(InputStream)`. `ScanStoreTest` alimente `ScanStore` avec un vrai scan de `SaveLibrary` sur une copie des sauvegardes de référence, ou avec un `ScanResult` construit à la main pour les cas d'erreur.
- Ordonnanceurs (`BackupScheduler`, `ScanScheduler`) : le test pose l'horloge de `scheduler` et appelle directement la vérification périodique (`gameCheck`, `liveCheck`) ; les attentes sont bornées. Pour lire le journal depuis plusieurs fils, utilise un appender adossé à une `CopyOnWriteArrayList` (un `ListAppender` lève `ConcurrentModificationException`).
- `Language.current` est global : remets-le à `EN` dans un `@AfterEach` (le constructeur d'`AppSettings` le change).
- Les données de test vont dans `src/test/resources/testdata/`.
- Fichiers golden (`golden/`, à la racine, partagés avec le futur Rust) : on ne les régénère (`-Dgolden.update=true`) qu'après un changement **voulu** du Java, et le diff se relit avant le commit ; une différence inattendue est un bogue, pas une raison de régénérer (voir [`golden/README.md`](../../golden/README.md)).
- Sauvegardes de référence : `src/test/resources/saves/`. Ce sont des copies de vraies sauvegardes de l'utilisateur, versionnées avec son accord :
  - les fichiers : Lydia, Eikar, Mule-OneHand et TotoI en version 105, MuleItemIII en 99, MuleItemVI en 98, MuleItemV en 97, et le coffre `ModernSharedStashSoftCoreV2.d2i` ;
  - elles ont été choisies de façon gloutonne : chaque fichier ajoute le plus de lignes et de branches des parseurs non encore couvertes. Ensemble, elles couvrent tout ce que couvrent les 91 sauvegardes réelles ;
  - les cas qu'aucune vraie sauvegarde n'atteint (erreurs, données tronquées) se testent avec des octets construits en test ou une copie altérée en mémoire. On ne modifie jamais les fichiers de référence.
- Outils de test des parseurs (`src/test/java/d2r/savemanager/parser/`) :
  - `BitWriter` (dans `BitReaderTest`) écrit des bits ;
  - `ItemBits` écrit un objet champ par champ (table Huffman complète, listes « JM ») ;
  - la classe `D2s` de `D2sParserTest` construit un `.d2s` minimal ;
  - `Fixtures` charge les sauvegardes de référence (copie neuve à chaque appel) et partage une instance de `GameData` ;
  - `gamedata/TestCodecTables` construit des `CodecTables` à partir des petites tables de `src/test/resources/testdata/codec/`. Ces tables ont des valeurs que les tables du jeu n'ont pas, comme des Save Add non nuls.

Conventions des tests front : un fichier `<module>.test.ts` à côté du module, `vi.useFakeTimers()` pour les délais. On teste ce que voit ou reçoit l'utilisateur (rendu, événements, appels d'API), pas l'état interne.

## Organisation du travail : orchestrateur et agents

La session principale de Claude Code est l'**orchestrateur**. Elle n'écrit pas elle-même le code des fonctionnalités : elle découpe la demande en incréments, délègue, contrôle, et pose une question à l'utilisateur quand une décision n'est couverte ni par `doc/` ni par la demande.

| Agent (`.claude/agents/`) | Modèle | Rôle |
| --- | --- | --- |
| `backend-developer` | Opus | un incrément backend : test rouge, code minimal, refactorisation |
| `frontend-developer` | Opus | idem pour le front |
| `backend-test-runner` | Haiku 5.5 (`claude-haiku-5-5`) | lance les tests du backend et rend compte ; ne modifie aucun fichier |
| `frontend-test-runner` | Haiku 5.5 (`claude-haiku-5-5`) | lance les tests du front et rend compte ; ne modifie aucun fichier |
| `rust-developer` | Opus | un incrément du backend Rust (migration), dans le clone Windows `C:\dev\D2RSaveManager`, par `cargo.exe` |
| `rust-test-runner` | Haiku 5.5 (`claude-haiku-5-5`) | lance les tests et `cargo xtask verify` du backend Rust et rend compte ; ne modifie aucun fichier |

Le projet n'a pas d'application mobile, donc pas d'agent mobile.

Pour chaque incrément :
1. l'orchestrateur décrit au développeur le comportement attendu ;
2. le développeur écrit le test, et le runner confirme **ROUGE** (échec sur une assertion) ;
3. le développeur écrit le code minimal, et le runner confirme **VERT** ;
4. le développeur refactorise, et le runner confirme **BARRIÈRES OK** (`mvn verify`, `npm run test:coverage` et `vue-tsc`, ou `cargo xtask verify`) ;
5. l'incrément suivant ne commence qu'à ce moment-là.

Le développeur peut lancer les tests lui-même pour itérer vite, mais seul le rapport du runner fait foi. La documentation est mise à jour par l'orchestrateur à la fin de la tâche, comme l'exige CLAUDE.md.

## Décisions

Décisions prises (2026-12-07) :
- On garde un registre de dette plutôt que de bloquer `verify` jusqu'à 100 % réel ;
- PIT porte sur le code qui écrit sur le disque et sur les parseurs. Les mutants des parseurs sont tués par des tests sur des copies de vraies sauvegardes, pas inscrits en `DETTE` ;
- les tests sur vraies sauvegardes sont exclus des barrières ;
- (2026-12-08) un seul test de démarrage Spring, `D2rSaveManagerApplicationTest`, isolé dans un `@TempDir` et exclu de PIT ;
- (2026-12-08, migration) Rust : mêmes barrières qu'en Java (100 % des lignes et des branches, mutations sur les parseurs et le code qui écrit sur le disque, registres exacts et vides au départ), plus `clippy -D warnings`, `rustfmt` et `cargo deny` ; l'outil des barrières (`xtask`) est lui-même dans le périmètre des mutations ;
- (2026-12-08, migration) un second test Spring, `golden/ApiGoldenFilesTest`, pour figer les réponses HTTP réelles (golden de l'API), lui aussi isolé et exclu de PIT.

Décisions ouvertes, à demander à l'utilisateur le moment venu :
- étendre PIT à `ItemDescriber` ;
- ajouter Stryker (mutations) au front ;
- ajouter des tests de bout en bout (navigateur) ;
- lancer les barrières dans une CI GitHub Actions.
