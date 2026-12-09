# Développement : construire, lancer, tester

[← Index](../../llm.md)

Commandes de build et de test, et procédure de test sans risque pour les vraies sauvegardes. Les consignes de travail pour Claude Code sont dans [CLAUDE.md](../../CLAUDE.md).

```bash
cd backend && ./mvnw -q -B package -DskipTests        # backend/target/d2r-save-manager.jar
cd backend && ./mvnw verify                            # tests et barrières (voir testing.md)
D2R_SAVES_DIR=/chemin ./mvnw test -Dtest=RealSavesTest # analyse de vraies sauvegardes (lecture seule)
cd frontend && npm run build                           # vue-tsc --noEmit puis vite build
installer/windows/build.sh                             # setup Windows (voir windows-service.md)
```

Référence de validation : 89 personnages et 3 412 objets réels, lus sans erreur.

## Tests

La stratégie (TDD, barrières de couverture et de mutations, registres, agents) est décrite dans [testing.md](testing.md).

```bash
cd backend && mvn -B test                       # tests unitaires (rapides)
cd backend && mvn -B clean verify               # + JaCoCo, PIT et barrières (quality/) : ce qui fait foi
cd backend && mvn -B test -Dtest='X' -Dsurefire.failIfNoSpecifiedTests=false   # une classe (avec test, pas verify)
cd frontend && npm test                         # tests Vitest
cd frontend && npm run test:coverage            # + couverture et barrière (coverage-ledger.txt)
```

Rapports : `backend/target/site/jacoco/index.html`, `backend/target/pit-reports/index.html`, `frontend/coverage/index.html`.

## Backend Rust (migration, branche `migration-langage`)

Le Rust se compile sous **Windows natif** (cible `x86_64-pc-windows-msvc`, décision 6 du [plan de migration](../migration/plan-migration.md)), depuis le clone Windows du dépôt `C:\dev\D2RSaveManager`. C'est le seul clone de travail de la migration ; le clone WSL `~/workspace/D2RSaveManager` est sur la branche `legacy` (le Java de `main`, gardé pour s'en resservir). Claude Code tourne dans WSL et lance `cargo.exe` par l'interopérabilité, en travaillant sur `/mnt/c/dev/D2RSaveManager`.

Outils installés sous Windows : rustup (chaîne stable épinglée dans `rust/rust-toolchain.toml`, nightly de mesure dans `rust/rust-toolchain-coverage.toml`), Visual Studio Build Tools 2022 (C++), Git for Windows, et `cargo install --locked cargo-llvm-cov cargo-mutants cargo-deny`.

```bash
export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
cd /mnt/c/dev/D2RSaveManager/rust
cargo.exe test --workspace            # tests
cargo.exe test -p xtask ledger        # une crate, un filtre
cargo.exe xtask verify                # toutes les barrières, lent (couverture et mutations, ~12 min) : ce qui fait foi (voir testing.md)
cargo.exe xtask verify --without-mutants  # toutes les barrières sauf les mutations
cargo.exe xtask mutants --shard 0/40  # une part des mutations (rapport : target/mutants-0/mutants.out/)
cargo.exe xtask mutants-check <outcomes.json>...  # total des parts et registre des survivants
```

Mesurer un scan réel (test ignoré par défaut, `rust/crates/d2r-infra/tests/measure_scan.rs`, en lecture seule) : il charge les tables du jeu, fait un scan à froid puis un scan à chaud du dossier donné, et affiche les durées, les nombres de personnages, de coffres et d'objets, et le bilan « relus / repris du cache ». Lancez-le sur une **copie** des sauvegardes, jamais sur les vraies :
```bash
D2R_SAVES_DIR='C:\chemin\vers\copie' WSLENV="D2R_SAVES_DIR:$WSLENV" \
  cargo.exe test --release -p d2r-infra --test measure_scan -- --ignored --nocapture
```
Mesure du 2026-12-09 (91 fichiers, 2 939 objets) : tables en 26 ms, scan à froid en 40 ms, à chaud en 15 ms.

Pièges :
- une variable d'environnement de WSL n'arrive à un programme Windows que si elle est listée dans `WSLENV` ; un chemin en argument se convertit avec `wslpath -w` ;
- un programme installé sous Windows après le démarrage de WSL (Git for Windows, par exemple) n'est pas dans le PATH que WSL transmet à `cargo.exe` avant un redémarrage de WSL. D'ici là, on lui passe un PATH fait des seuls dossiers Windows :
  ```bash
  WINPATH=$(echo "$PATH" | tr ':' '\n' | grep '^/mnt/c/' | paste -sd:)
  env PATH="/mnt/c/Users/Alexandre/.cargo/bin:/mnt/c/Program Files/Git/cmd:$WINPATH" WSLENV="PATH/l:$WSLENV" cargo.exe xtask verify
  ```
  `cargo deny` a besoin de `git` pour télécharger la base des avis de sécurité ;
- les fichiers de `rust/` sont en fins de ligne `\n` (`rustfmt.toml`, `rust/.gitattributes`).

## CI et release (GitHub Actions)

- `.github/workflows/ci.yml` : à chaque push sur `main` ou `migration-langage` et à chaque pull request, deux jobs Ubuntu et six jobs Windows. Le backend lance `mvn -B clean verify` (Temurin 27) ; en cas d'échec, les rapports surefire, JaCoCo et PIT sont joints au run (`backend-reports`). Le front lance `npm ci`, `npm run test:coverage` puis `npm run build` (Node 22). Le Rust (`windows-latest`) se répartit en trois jobs (2026-12-09) :
  - `rust` installe les deux chaînes lues dans `rust/rust-toolchain.toml` et `rust/rust-toolchain-coverage.toml`, puis cargo-llvm-cov et cargo-deny aux versions locales (`taiki-e/install-action`), et lance `cargo xtask verify --without-mutants` (format, clippy, tests, couverture, licences) ;
  - `rust-mutants`, une matrice de quatre parts lancées en parallèle : `cargo xtask mutants --shard k/4` (k de 0 à 3) lance cargo-mutants sur les fichiers de `rust/.cargo/mutants.toml`, deux mutants à la fois, avec une répartition tournante (`--sharding round-robin`), et écrit son rapport dans `rust/target/mutants-k/mutants.out/`. Chaque part publie son `outcomes.json` (artefact `rust-mutants-k`) et, en cas d'échec, tout son rapport (`rust-mutants-report-k`) ;
  - `rust-mutants-check`, après les quatre parts, télécharge leurs `outcomes.json` et lance `cargo xtask mutants-check` : total des mutants et comparaison des survivants au registre. Les quatre chemins sont écrits en clair : un artefact manquant fait échouer la vérification.

  Pour lancer une part en local : `cargo.exe xtask mutants --shard 0/40`, puis `cargo.exe xtask mutants-check target/mutants-0/mutants.out/outcomes.json`.
- `.github/workflows/release.yml` : au push d'un tag de version (`0.15`, ou `0.15.1`), ou à la main (*Run workflow*, avec un tag existant) :
  1. vérifie que le tag correspond à la version de `backend/pom.xml` (tag `X.Y` pour `X.Y.0`), sinon échec ;
  2. relance la CI complète (`ci.yml` appelé en `workflow_call`) ;
  3. construit le setup Windows (`installer/windows/build.sh` sous Git Bash sur `windows-latest` ; Inno Setup installé par Chocolatey s'il manque) ;
  4. crée la release GitHub du tag (titre « D2R Save Manager <tag> », notes générées) avec `D2RSaveManager-setup-<version>.exe`, ou remplace ce fichier si la release existe déjà.

Le workflow lancé à la main vérifie la CI sur `main`, mais construit le setup à partir du tag.

Le dépôt git est en **SHA-256** (`git rev-parse --show-object-format`). `actions/checkout` ne sait pas le lire (« couldn't find remote ref <sha> ») : chaque job récupère donc le code lui-même (`git init --object-format=sha256`, `git fetch --depth 1 origin <ref>` avec le jeton du workflow, `git checkout FETCH_HEAD`). N'y remets pas `actions/checkout`.

## Lancer

```bash
./start.sh                                   # backend (8080) + front (5173), compile si besoin
cd backend && ./mvnw spring-boot:run         # backend seul
cd frontend && npm install && npm run dev    # front seul, /api relayé vers le backend
```

## Tester sans toucher aux vraies sauvegardes

Pour tester, lance une copie du jar sur une copie des sauvegardes, avec une base et des réglages temporaires :

```bash
D2R_SAVES_DIR=<copie> PORT=18191 D2R_DB_URL=jdbc:h2:file:<tmp>/d2r \
  java -Dd2r.settings-file=<tmp>/settings.json -jar <copie-du-jar>
BACKEND_URL=http://127.0.0.1:18191 node node_modules/vite/bin/vite.js --port 5193 --strictPort
```

Pour tester la copie des sauvegardes, ajoute `D2R_BACKUP_ENABLED=true D2R_BACKUP_DIR=<tmp>/backups` (un dossier temporaire, hors de la copie des sauvegardes) : une copie `STARTUP` a lieu dès le démarrage. Pour vérifier la copie quotidienne sans attendre, règle `dailyTime` sur la minute suivante (`PUT /api/backup`). Les copies liées au jeu ne se testent qu'avec D2R.exe lancé.
