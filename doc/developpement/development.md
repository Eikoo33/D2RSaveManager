# Développement : construire, lancer, tester

[← Index](../../llm.md)

Commandes de build et de test, et procédure de test sans risque pour les vraies sauvegardes. Les consignes de travail pour Claude Code sont dans [CLAUDE.md](../../CLAUDE.md).

```bash
cd backend && ./mvnw -q -B package -DskipTests        # backend/target/d2r-save-manager.jar
cd backend && ./mvnw verify                            # tests et barrières (voir testing.md)
D2R_SAVES_DIR=/chemin ./mvnw test -Dtest=RealSavesTest # analyse de vraies sauvegardes (lecture seule)
cd frontend && npm run build                           # vue-tsc --noEmit puis vite build
installer/windows/build.sh                             # setup Windows (voir windows-service.md)
installer/linux/build.sh                               # archive Linux Podman (voir linux-podman.md)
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

## CI et release (GitHub Actions)

- `.github/workflows/ci.yml` : à chaque push sur `main` et à chaque pull request, deux jobs Ubuntu. Le backend lance `mvn -B clean verify` (Temurin 27) ; en cas d'échec, les rapports surefire, JaCoCo et PIT sont joints au run (`backend-reports`). Le front lance `npm ci`, `npm run test:coverage` puis `npm run build` (Node 22).
- `.github/workflows/release.yml` : au push d'un tag de version (`0.15`, ou `0.15.1`), ou à la main (*Run workflow*, avec un tag existant) :
  1. vérifie que le tag correspond à la version de `backend/pom.xml` (tag `X.Y` pour `X.Y.0`), sinon échec ;
  2. relance la CI complète (`ci.yml` appelé en `workflow_call`) ;
  3. construit l'archive Linux (`installer/linux/build.sh`, Podman du runner Ubuntu) et le setup Windows (`installer/windows/build.sh` sous Git Bash sur `windows-latest` ; Inno Setup installé par Chocolatey s'il manque) ;
  4. crée la release GitHub du tag (titre « D2R Save Manager <tag> », notes générées) avec `D2RSaveManager-setup-<version>.exe` et `d2r-save-manager-linux-<version>.tar.gz`, ou remplace ces fichiers si la release existe déjà.

Le workflow lancé à la main vérifie la CI sur `main`, mais construit les installeurs à partir du tag.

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
