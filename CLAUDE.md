# CLAUDE.md

Consignes pour Claude Code dans ce dépôt. La documentation détaillée pour les humains est dans [README.md](README.md). La documentation technique est dans [doc/](doc/), avec un fichier par sujet, rangé par nature dans `fonctionnel/`, `technique/`, `developpement/`, `installation/`, `migration/` ou `versions/`, et indexé par [llm.md](llm.md). Leur mise à jour est une règle impérative (voir plus bas).

## Projet

D2R Save Manager est un gestionnaire local de sauvegardes de Diablo II: Resurrected.
- **Backend** : Java 27 et Spring Boot 4.1 (Jackson 3, JPA, H2). Il lit les `.d2s` et les `.d2i` en binaire, décrit les objets comme le jeu, les indexe en mémoire, archive les personnages et expose une API REST sur `127.0.0.1:8080`.
- **Front** : Vue 3.5, TypeScript et Vite 8, sur le port 5173. Le proxy `/api` relaie vers le backend.
- **Migration** (branche `migration-langage`, [plan](doc/migration/plan-migration.md)) : backend Rust en cours dans `rust/` (espace de travail Cargo, architecture hexagonale ; `d2r-save` est la bibliothèque du format des sauvegardes, écriture conçue mais non implémentée). Le Java reste la référence jusqu'à la bascule. Le Java de `main` est aussi gardé sur la branche `legacy`.
- **Clones** : le travail de la migration se fait dans le clone Windows `C:\dev\D2RSaveManager` (`/mnt/c/dev/D2RSaveManager` depuis WSL), où le Rust se compile par `cargo.exe`. Le clone WSL `~/workspace/D2RSaveManager` est sur `legacy` : n'y recopie rien.
- **Langues** :
  - le **code s'écrit en anglais** : identifiants, noms de fichiers et de tests, commentaires et rustdoc (décision de l'utilisateur, 2026-12-08). Le Rust de `rust/` est entièrement en anglais, et tout nouveau projet de code suit cette règle. Hors de `backend/` et de `frontend/`, tout commentaire **ajouté ou modifié** (workflows de `.github/`, scripts, installeurs, fichiers de configuration) s'écrit en anglais, même dans un fichier encore en français. Le Java (`backend/`) et le front (`frontend/`), voués à être remplacés ou repris par la migration, restent en français pour rester homogènes ;
  - restent en **français** : la documentation (README, `doc/`, `llm.md`, `CLAUDE.md`), l'interface (i18n en / fr), les messages de commit, les dossiers de données (`donnees/`) et le mot-clé `DETTE` des registres (jusqu'à la bascule : voir l'étape 8 du plan de migration). Les messages affichés par `xtask` sont en anglais (`GATES OK`). Réponds à l'utilisateur en français.

## Commandes

```bash
./start.sh                                   # backend + front (compile si besoin), http://localhost:5173
cd backend && mvn -q -B package -DskipTests  # jar : backend/target/d2r-save-manager.jar (ou ./mvnw)
cd backend && mvn -q -B test                 # tests unitaires (résultats : target/surefire-reports/)
cd backend && mvn -B clean verify            # + JaCoCo, PIT et barrières quality/ : ce qui fait foi (doc/developpement/testing.md)
cd frontend && npm run test:coverage         # Vitest + barrière de couverture (coverage-ledger.txt)
cd frontend && npm run build                 # vue-tsc --noEmit + vite build (c'est la vérification de types)
installer/windows/build.sh                   # setup Windows : installer/dist/D2RSaveManager-setup-<version>.exe (Inno Setup 6 requis)
cd rust && cargo.exe test --workspace        # Rust (PATH avec /mnt/c/Users/Alexandre/.cargo/bin)
cd rust && cargo.exe xtask verify            # Rust : fmt, clippy, tests, couverture, mutations, cargo deny : ce qui fait foi
```

GitHub Actions : `.github/workflows/ci.yml` (verify + test:coverage + build à chaque push sur `main` ou `migration-langage` / PR, et, sur `windows-latest`, `cargo xtask verify --without-mutants` plus les mutations en quatre parts `cargo xtask mutants --shard k/4` regroupées par `cargo xtask mutants-check`) et `release.yml` (au push d'un tag : le tag doit correspondre à la version du pom, `0.15` ↔ `0.15.0` ; construit le setup Windows et publie la release ; la livraison Linux a été supprimée sur la branche `migration-langage`). Pousser un tag publie donc une release : bumpe d'abord tous les `pom`/`package.json`. Le dépôt est en SHA-256 : `actions/checkout` n'y marche pas, les jobs font leur propre `git fetch` (voir `doc/developpement/development.md`). `gh` est dans `~/.local/opt/gh/bin` (connecté au compte du dépôt) pour lire les runs.

`start.sh` prend en priorité les outils installés dans `~/.local/opt` (`jdk-<java.version du pom>.*`, apache-maven-*, node-v*). Le JDK 21 y est encore, mais le projet se compile en Java 27 (`jdk-27.0.1.1+4`). Si `npm` ou `java` est introuvable dans le shell, ajoute ces dossiers au PATH.

## Règles impératives

- **TDD strict et délégation** (détail : [doc/developpement/testing.md](doc/developpement/testing.md)) :
  - tout développement suit rouge → vert → refactorisation, par petits incréments. Le plancher est 100 % de couverture des lignes et des branches, et les barrières de `mvn verify` / `npm run test:coverage` / `cargo xtask verify` doivent passer. Du code qu'aucun test ne fait exister n'a pas lieu d'être ;
  - la session principale est l'**orchestrateur** : elle n'écrit pas le code des fonctionnalités. Elle découpe en incréments et délègue le code à `backend-developer` / `frontend-developer` / `rust-developer` (Opus, `.claude/agents/`), un incrément à la fois. Les vérifications rouge, verte et après refactorisation sont confiées à `backend-test-runner` / `frontend-test-runner` / `rust-test-runner` (Haiku 5.5, `claude-haiku-5-5`, lecture seule) : seul leur rapport permet de passer à l'incrément suivant. Toute exécution de tests passe par eux, y compris la vérification complète avant une release ;
  - pose une question à l'utilisateur dès qu'une décision n'est couverte ni par `doc/` ni par la demande ;
  - registres (`backend/src/test/resources/quality/*.txt`, `frontend/coverage-ledger.txt`, `rust/quality/*.txt`) : ensembles exacts, sans seuil. N'y ajoute jamais de ligne `DETTE`. Une nouvelle ligne demande une justification contestable et l'accord de l'utilisateur. Retire une ligne dès qu'elle est résorbée (la barrière l'exige).
- **Ne jamais modifier les vraies sauvegardes** (`/mnt/c/Users/*/Saved Games/Diablo II Resurrected`). Pour tester, utilise une copie des sauvegardes, une base H2 et un `settings.json` temporaires (et, pour la copie des sauvegardes, un `D2R_BACKUP_DIR` temporaire hors de la copie) :
  ```bash
  D2R_SAVES_DIR=<copie> PORT=18191 D2R_DB_URL=jdbc:h2:file:<tmp>/d2r \
    java -Dd2r.settings-file=<tmp>/settings.json -jar <copie-du-jar>
  BACKEND_URL=http://127.0.0.1:18191 node node_modules/vite/bin/vite.js --port 5193 --strictPort
  ```
  Lance une **copie** du jar, pour qu'une recompilation ne perturbe pas le processus.
- **Ne tue que les processus que tu as lancés.** Note leurs PID ; l'utilisateur peut avoir l'application ouverte sur 8080/5173.
- **Mets à jour la documentation à la fin de chaque tâche, sans attendre qu'on te le demande**, dès que le changement la rend incomplète ou fausse. Relis les passages concernés et corrige-les dans la même tâche :
  - `README.md` : guide de l'utilisateur (fonctionnalités visibles, installation, premiers pas, utilisation, réglages et variables, limites), état de la migration Rust, liens vers `doc/` ; les trois dernières versions de l'historique, mises à jour à chaque release. La structure des fichiers, l'architecture, la base et l'API sont dans `doc/`, pas dans le README (refonte du 2026-12-09, ancienne version dans `README.md.back`) ;
  - `doc/` : le fichier du sujet touché, selon l'index [llm.md](llm.md) (un nouveau document va dans le sous-dossier de sa nature, et les liens relatifs partent de ce sous-dossier) :
    - `api.md` et `openapi.yaml` pour une route, un paramètre ou un code d'erreur (le contrat est validé contre `golden/api/` : une route ou un champ nouveau demande golden et contrat à jour) ;
    - `data-model.md` et `openapi.yaml` pour un DTO ou un champ ;
    - `database.md` pour une table ou une colonne ;
    - `business-rules.md` pour une règle métier ;
    - `frontend.md` pour une vue, un composant ou l'i18n ;
    - `configuration.md` pour une variable ou un réglage ;
    - `architecture.md` pour une classe, un fichier ou le cycle de scan ;
    - `development.md` pour la construction ou les tests ;
    - `testing.md` à chaque tâche qui crée, modifie ou supprime des tests, une fois la tâche terminée et validée par le runner (jamais d'état « en cours ») : tableau « État courant » (tests, fichiers / classes sortis des registres, simplifications), ordre de résorption, conventions de test ;
    - `specification-fonctionnelle.md` pour un comportement visible de l'utilisateur ajouté, modifié ou retiré (exigence `EF-` / `RG-` / `ENF-` à créer ou corriger, sans renuméroter les autres). Les autres documents citent ces identifiants entre parenthèses (`RG-ARC-02`) à côté du passage qui les détaille : garde ces renvois justes ;
    - `migration/plan-migration.md` : étapes et décisions de la migration (branche `migration-langage`) ;
    - `migration/correspondance-exigences-tests.md` : la ligne d'une exigence ajoutée, modifiée ou retirée, et les tests qui la vérifient ;
    - `roadmap.md` : coche une piste livrée, ajoute celles que l'utilisateur retient ;
  - `llm.md` quand un fichier de `doc/` est ajouté, renommé ou change de sujet ;
  - `CLAUDE.md` quand une convention, un piège ou une commande change.

  Si rien n'est à mettre à jour, vérifie-le quand même. Dans le compte rendu, indique les documents modifiés.
- **Messages de commit** : en-tête de type suivi de « : » (`feat:`, `fix:`, `update:`, `add:`, `docs:`, `ci:`, `test:`, `refactor:`, `release:`) puis la description ; dans le corps, une puce par élément du commit (interface, corrections, CI / installeurs, tests, documents modifiés).
- **Release** (demande « release X.Y »), dans cet ordre :
  1. contrôle et mise à jour de `README.md`, `doc/`, `llm.md` et `CLAUDE.md` :
     - titre du README à la nouvelle version ;
     - entrée de l'historique des versions, qui résume tous les commits depuis le tag précédent : ajoutée en tête de `doc/versions/historique-versions.md` (historique complet) et du README, qui ne garde que les trois dernières versions ;
     - pistes livrées de `doc/fonctionnel/roadmap.md` cochées, puis retirées ;
  2. seules les tâches terminées (vert final confirmé par le runner) entrent dans la release. Le travail en cours en reste exclu et est signalé à l'utilisateur ;
  3. version bumpée partout : `pom.xml`, `frontend/package.json` et `package-lock.json`, `info.version` de `doc/technique/openapi.yaml`, et toute autre version de l'application (installeurs) ;
  4. vérification complète confiée aux runners (`mvn -B clean verify`, puis `npm run test:coverage`, `vue-tsc` et `npm run build`). Leur rapport vert est obligatoire : on ne lance jamais ces tests soi-même ;
  5. commit `release: D2R Save Manager vX.Y`, tag `X.Y`, push de `main` et du tag. Le push d'un tag publie la release : il ne se fait que si la demande est explicite ;
  6. suivi du workflow `release.yml` avec `gh`, puis compte rendu avec le lien de la release et les documents modifiés.
- **Ne commite et ne pousse que sur demande.** Un commit commence toujours par le contrôle de `README.md`, `doc/`, `llm.md` et `CLAUDE.md`, avec leur mise à jour si besoin. Il ne contient ensuite que les tâches terminées (vert final confirmé par le runner) ; le travail en cours en reste exclu. Le push passe par SSH : `git push git@github.com:Eikoo33/D2RSaveManager.git main <tag>`, car l'HTTPS n'a pas d'identifiants. Les versions sont taguées `0.1`, `0.2`, `0.3`… (les anciens tags `1.x` ont été renommés en `0.x`, `1.0` supprimé) et le titre du README porte la version.

## Architecture (repères)

- `backend/.../parser/` : lecture binaire (`D2sParser` v97–v105, `D2iParser`, `ItemParser`, Huffman).
- `backend/.../describe/ItemDescriber` : un objet analysé devient un `DescribedItem` (nom, propriétés, set, unique, taille d'inventaire…) dans la langue courante.
- `backend/.../library/SaveLibrary` : scan (cache par fichier), instantané immuable `Snapshot`, index de recherche, regroupement des exemplaires, infos des sets et des uniques. `Models.java` contient tous les DTO de l'API.
- `backend/.../persistence/ScanStore` : recopie chaque scan en base.
- `backend/.../web/ApiController` : routes `/api/*`. Les erreurs de l'application sont renvoyées au format `{ code, message }` (celles que Spring traite lui-même gardent le sien, voir `doc/technique/api.md`).
- `frontend/src/` :
  - `api.ts` : types et client REST ;
  - `store.ts` : statut, révision, navigation `openOwner`, `isMule` ;
  - `i18n.ts` : `t()` et les dictionnaires en / fr typés ;
  - `components/` : les vues.

## Conventions et pièges

- **i18n** : chaque clé doit exister en `en` **et** en `fr` (dictionnaires typés, sinon vue-tsc échoue). Utilise `t('clé', { param })`.
- **Deux langues** :
  - `language` (interface) : textes du site (`t()`, `lang`), emplacements, onglets, classes, erreurs (`Language.current`) ;
  - `itemLanguage` (objets) : tout ce que produit `ItemDescriber`, le texte cherché (`itemLang` côté front) et les libellés de la fiche d'un objet (`ItemTooltip` : `tItem()` au lieu de `t()`).
  Dans `SaveLibrary.scan`, `lang` libelle et `itemLang` décrit ; ne les mélange pas.
- **Positions des objets** (`ItemRecord.x/y`) :
  - pour un objet équipé (`location: 'equipped'`), `x` est le numéro d'emplacement : 1 tête, 2 cou, 3 torse, 4 main droite, 5 main gauche, 6 et 7 anneaux, 8 ceinture, 9 pieds, 10 gants, 11 et 12 armes secondaires ;
  - ailleurs, `x/y` sont la colonne et la ligne dans la grille : inventaire 10×4, coffre personnel 10×10, cube 3×4.
- **Potions** (catégorie `poti`, `HIDDEN_CATEGORIES`) : elles ne sont jamais listées ni comptées. Leurs cases occupées sont renvoyées à part, dans `CharacterDetail.hiddenCells`.
- **Mules** : un nom qui correspond à `muleRegex` (réglage, insensible à la casse, `^(Mule|Toto)` par défaut). Côté front, utilise `isMule(name)` / `muleRegex()` de `store.ts`.
- **Clés de regroupement des résultats** : `unique:<id>`, `set:<id>`, `runeword:<nom>`, `item:<id>`.
- **Icônes** :
  - icônes d'état : une règle de plus dans `itemBadges.ts` ;
  - icônes de type : `itemTypeIcons.ts` (vraies images : `assets/items/<code>.png` pour les runes, gemmes et matériaux, `assets/bases/` + `index.json` pour les armes, armures et objets divers, `assets/charms/` et `assets/jewelry/` pour les charmes, anneaux, amulettes et joyaux (variante `DescribedItem.graphic`, liste `VARIANTS` de `itemIcons.ts`, image propre des uniques par `uniqueId` dans `index.json`), `assets/uniques/` pour l'image propre des uniques et pièces de set (`uniqueId` / `setItemId`, uniquement ceux dont `invfile` est renseigné dans le jeu) ; sinon pictogramme par catégorie).
- **`settings.json`** : écrit par Jackson, une clé par ligne, non ASCII échappé (`ESCAPE_NON_ASCII`). Les installeurs le relisent ligne à ligne pour garder les clés qu'ils ne posent pas (réglages de copie) : ne change pas ce format, et ajoute une clé posée par un installeur à sa liste (`IsSetupKey` du `.iss`).
- **Réécriture complète de la base** : seulement si le dossier, une langue ou `FORMAT-version` change (`ScanStore.buildStamp`). Ne la fonde pas sur la date ou le contenu des classes : VS Code recompile aussi dans `target/classes`, et ses classes diffèrent de celles de Maven. Si ce qui est écrit en base change, incrémente `ScanStore.FORMAT`.
- **Chemins saisis** : passe par `AppSettings.localPath()`, pas `Path.of()` : sous WSL, `F:\…` n'est pas absolu pour Java et doit devenir `/mnt/f/…`.
- **Git des sauvegardes** (`GitSync`) : la copie de test `saves-copy` contient le `.git` des vraies sauvegardes, dont l'`origin` est le vrai dépôt GitHub de l'utilisateur. **Ne lance jamais de commit / push sur une copie qui a encore ce remote** : clone-la depuis un dépôt nu local (`git clone --bare <copie> <tmp>/remote.git && git clone <tmp>/remote.git <tmp>/saves`) et vérifie `git remote -v`. `GitSyncTest` crée son propre dépôt et son dépôt nu.
- **Copie des sauvegardes** (`backup/`) : le dossier des copies ne doit jamais être dans le dossier des sauvegardes (le scan y verrait des dossiers d'archive) ; la copie ne supprime rien ; les dossiers cachés (le vrai dossier des sauvegardes contient un `.git`) sont ignorés.
- **Tests** :
  - backend : JUnit 5 sans Spring ni Mockito (faux écrits à la main ; seules exceptions, le test de démarrage `D2rSaveManagerApplicationTest` et les golden de l'API `golden/ApiGoldenFilesTest`, lancés par `TestApplication` avec des arguments `--` vers un `@TempDir`, exclus de PIT), fichiers dans un `@TempDir`, données dans `src/test/resources/testdata/`. Remets `Language.current` à `EN` dans un `@AfterEach` (le constructeur d'`AppSettings` le change). `RealSavesTest` et `DescribeDumpTest` sont exclus par défaut (`-Dtest=RealSavesTest` pour les lancer) ;
  - fichiers golden (`golden/`, migration Rust) : ne les régénère (`-Dgolden.update=true`) qu'après un changement voulu du Java, et relis le diff ; une différence inattendue est un bogue (voir `golden/README.md`) ;
  - sauvegardes de référence dans `backend/src/test/resources/saves/` (copies de vraies sauvegardes, versionnées avec l'accord de l'utilisateur) : ne les modifie pas, altère une copie en mémoire ;
  - PIT exécute le code muté dans le dossier courant (`backend/`) : un test ne doit laisser aucun mutant écrire hors de son `@TempDir` (ex. un dossier cible vide devient le dossier courant ; pour tester un refus, rends l'étape suivante impossible, comme un dossier des sauvegardes absent) ;
  - `-Dtest=…` s'utilise avec `mvn test`, pas `verify` : il filtrerait aussi l'exécution `quality-gates` ;
  - front : Vitest (`happy-dom`), fichiers `src/**/<module>.test.ts`, API simulée par `vi.spyOn(api, …)`. Les fichiers de test sont aussi vérifiés par `vue-tsc`. Sous Vitest, une URL absolue d'un template (`<img src="/favicon.svg">`) devient un import, intégré en `data:` : compare-la à `import x from '/favicon.svg'`, pas à la chaîne.
- **Texte d'erreur** : classe globale `.error-text` (`var(--error)`, dans `style.css`), pas de rouge local ; `--red` sert aux bordures et au rouge du jeu.
- **Boutons** : un bouton à texte est encadré (style `button` de `style.css`, `small` si compact) ; `ghost` est réservé aux boutons à icône seule (✎, 🗑, ✕, ⟳, ⚙, armes I/II).
- **Templates Vue** : la compression des espaces supprime l'espace entre deux éléments inline sur des lignes séparées. Mets `{{ ' ' }}` quand il faut un espace.
- **Setup Windows** (`installer/windows/`, voir `doc/installation/windows-service.md`) :
  - depuis Java 24 (JEP 493), les JDK Temurin n'ont plus de `jmods` : le jlink Linux ne sait plus produire le runtime Windows. `build.sh` lance donc le `jlink.exe` du JDK Windows (complet, dans `installer/.cache/jdk-win-<version>/`, de la version exacte du JDK local), par WSL, avec des chemins `wslpath -w` ;
  - en changeant de version de Java : `java.version` du pom, JDK de `~/.local/opt` et JDK Windows de `installer/.cache/`, `java-version` des workflows `ci.yml` et `release.yml`, et vérifie que Spring / Hibernate démarrent : `D2rSaveManagerApplicationTest` le contrôle sur la JVM de build, mais pas le runtime jlink du setup Windows ;
  - un module Java manquant ne se voit qu'à l'exécution : après avoir ajouté une dépendance, teste le runtime (`installer/build/stage/runtime/bin/java.exe`) ;
  - dans le `.iss`, un commentaire `{ … }` s'arrête à la première accolade fermante ; utilise `//` ;
  - ne lance pas le setup sur la machine de l'utilisateur sans son accord : il crée un vrai service, sur le port 8080 par défaut ;
  - depuis WSL, `curl` n'atteint pas le `127.0.0.1` de Windows : utilise `/mnt/c/Windows/System32/curl.exe`.
- **Rust depuis WSL** (`cargo.exe`, voir `doc/developpement/development.md`) :
  - une variable de WSL n'arrive au processus Windows que par `WSLENV` ; un chemin en argument passe par `wslpath -w` ;
  - un outil Windows installé après le démarrage de WSL (Git for Windows, dont `cargo deny` a besoin) n'est pas dans le PATH transmis avant un redémarrage de WSL : passe `env PATH="<dossiers /mnt/c/… seulement, Git compris>" WSLENV="PATH/l:$WSLENV" cargo.exe …` ;
  - si `cargo deny` ne trouve toujours pas `git` avec ce PATH, lance `cargo.exe xtask verify` par `cmd.exe /c` avec un `set PATH=` Windows seul (`.cargo\bin`, `Program Files\Git\cmd`, `System32`, `Windows`) ;
  - cargo-mutants hors de `xtask verify` : jamais `--in-place`, et `--output` vers un dossier temporaire Windows hors du dépôt (`%TEMP%`, par ex. `C:\Users\Alexandre\AppData\Local\Temp\…`) : un dossier de WSL (`\\wsl.localhost\…`) bloque cargo-mutants sur son `lock.json` ;
  - un `main` Rust rend un `ExitCode` (`std::process::exit` perd les données de couverture sous Windows) ;
  - fins de ligne `\n` dans `rust/` (`rustfmt.toml`, `rust/.gitattributes`), sauf les données du jeu (`crates/*/donnees/**`) et les fichiers de test (`testdata/**`), en `-text` ;
  - données du jeu **copiées** dans `rust/crates/d2r-save/donnees/` et `rust/crates/d2r-core/donnees/` (octet pour octet, voir l'étape 2 du plan de migration) : jusqu'à la bascule, une modification de `backend/src/main/resources/gamedata/` se reporte dans ces copies (vérifie avec `cmp`) ;
  - cargo-mutants teste dans une copie de `rust/` seul : un test Rust ne lit jamais un fichier hors de `rust/`. Les sauvegardes de référence sont donc **copiées** dans `rust/testdata/saves/` (et les golden dans `rust/testdata/golden/parse/` et `rust/testdata/golden/describe/`, stats comprises) : jusqu'à la bascule, une modification de `backend/src/test/resources/saves/` ou de `golden/` se reporte dans ces copies (vérifie avec `cmp`) ;
  - dépendances : licences permises par `rust/deny.toml`, toutes permissives et compatibles avec Apache-2.0 (et avec l'AGPL-3.0) : `MIT`, `Apache-2.0`, puis `Unicode-3.0`, `Zlib`, `ISC`, `BSD-3-Clause` et `CDLA-Permissive-2.0` (autorisées par l'utilisateur le 2026-12-09). Toute autre licence est une décision de l'utilisateur ; leurs textes devront être livrés avec l'installeur du backend Rust. Les crates à macro procédurale (`thiserror`, `serde` `derive`) sont donc permises ; les erreurs déjà écrites à la main restent telles quelles.
- **Scripts shell** :
  - n'écris jamais un script contenant un heredoc dans un heredoc de même délimiteur : le premier `EOF` ferme le heredoc externe et bash exécute la suite ; passe par un fichier écrit avec Write ;
- **Vérification visuelle** : une page temporaire `frontend/public/zz-shot.html` affiche l'application dans une iframe et clique dans l'interface, puis Edge headless prend la capture (`--headless=new --screenshot=… --virtual-time-budget=…`). Supprime cette page ensuite. Les transitions CSS restent figées en headless. Pièges :
  - Vite refuse un second serveur sur le projet si l'utilisateur a le sien (`Found another Vite dev process`) : ne le contourne pas, fais servir le front compilé par le backend de test (`SPRING_WEB_RESOURCES_STATIC_LOCATIONS=file:<copie de dist>/`, la page `zz-shot.html` comprise) ;
  - Edge (Windows) n'atteint pas un backend WSL lié à `127.0.0.1` : lance-le avec `SERVER_ADDRESS=::1` ; supprime l'ancienne capture avant d'en prendre une, sinon un échec d'Edge passe inaperçu.
