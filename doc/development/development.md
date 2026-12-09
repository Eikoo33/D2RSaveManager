# Development: building, running, testing

[← Index](../../llm.md)

Build and test commands, and the procedure for testing without risk to the real saves. The working instructions for Claude Code are in [CLAUDE.md](../../CLAUDE.md).

```bash
cd backend && ./mvnw -q -B package -DskipTests        # backend/target/d2r-save-manager.jar
cd backend && ./mvnw verify                            # tests and gates (see testing.md)
D2R_SAVES_DIR=/path ./mvnw test -Dtest=RealSavesTest   # parsing of real saves (read-only)
cd frontend && npm run build                           # vue-tsc --noEmit then vite build
installer/windows/build.sh                             # Windows setup (see windows-service.md)
```

Validation reference: 89 real characters and 3,412 real items, read without error.

## Tests

The strategy (TDD, coverage and mutation gates, ledgers, agents) is described in [testing.md](testing.md).

```bash
cd backend && mvn -B test                       # unit tests (fast)
cd backend && mvn -B clean verify               # + JaCoCo, PIT and gates (quality/): what counts
cd backend && mvn -B test -Dtest='X' -Dsurefire.failIfNoSpecifiedTests=false   # one class (with test, not verify)
cd frontend && npm test                         # Vitest tests
cd frontend && npm run test:coverage            # + coverage and gate (coverage-ledger.txt)
```

Reports: `backend/target/site/jacoco/index.html`, `backend/target/pit-reports/index.html`, `frontend/coverage/index.html`.

## Rust backend (migration, branch `migration-langage`)

The Rust code is built on **native Windows** (target `x86_64-pc-windows-msvc`, decision 6 of the [migration plan](../migration/migration-plan.md)), from the Windows clone of the repository `C:\dev\D2RSaveManager`. This is the only clone (the old WSL clone was deleted on 2026-12-09); the Java of `main` is kept on the `legacy` branch of GitHub. Claude Code runs in WSL and launches `cargo.exe` through interoperability, working on `/mnt/c/dev/D2RSaveManager`.

Tools installed under Windows: rustup (stable toolchain pinned in `rust/rust-toolchain.toml`, measurement nightly in `rust/rust-toolchain-coverage.toml`), Visual Studio Build Tools 2022 (C++), Git for Windows, and `cargo install --locked cargo-llvm-cov cargo-mutants cargo-deny`. For the licence notices of the delivered crates (step 8): `cargo install cargo-about --locked --features cli` (without `--features cli`, no executable is installed), then, from `rust/`, `cargo.exe about generate --manifest-path crates/d2r-server/Cargo.toml --locked --fail about.hbs -o THIRD-PARTY-LICENSES.html` (generated file, not versioned).

```bash
export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
cd /mnt/c/dev/D2RSaveManager/rust
cargo.exe test --workspace            # tests
cargo.exe test -p xtask ledger        # one crate, one filter
cargo.exe xtask verify                # all the gates, slow (coverage and mutations, ~12 min): what counts (see testing.md)
cargo.exe xtask verify --without-mutants  # all the gates except mutations
cargo.exe xtask mutants --shard 0/40  # one share of the mutations (report: target/mutants-0/mutants.out/)
cargo.exe xtask mutants-check <outcomes.json>...  # total of the shares and ledger of survivors
cargo.exe xtask measure --port 18192 --env D2R_SETTINGS_FILE='C:\tmp\settings.json' --env D2R_SAVES_DIR='C:\path\to\copy' -- target/release/d2r-server.exe
                                      # start-up, cold and warm scans, peak memory of a server (copies only, never 8080)
cargo.exe xtask compare --java http://127.0.0.1:18191 --rust http://127.0.0.1:18192
                                      # the 72 GET of the golden files sent to both servers, first gap per request
cargo.exe xtask compare --java … --rust … --writes
                                      # + the golden writes, a real sequence of writes, then the GET again: disposable COPIES only
```

`cargo xtask compare` (step 7 of the migration): each server gives its saves folder through `GET /api/settings` then its backup folder through `GET /api/backup`, read once at the start; responses are compared on the status, then the Content-Type, then the body normalised like the golden replay (`<TIMESTAMP>`, `<DURATION>`, `<REVISION>`, `<SAVES_DIR>` of each server) and, for the environment of each server, `nextScanAt` other than 0 as `<TIMESTAMP>` (0 means no scan planned and stays) and its backup folder as `<BACKUP_DIR>` wherever it appears in a string (replaced before the saves folder; an empty backup folder replaces nothing), and only the first gap of each request is reported (a JSON pointer, values cut at 120 characters). Exit codes: 0 `SAME RESPONSES (N requests)`, 1 gaps, 2 bad usage; port 8080 is refused. With `--writes`: the 96 golden requests (72 GET then 24 writes), then a real sequence (create, rename then delete the folder `xtask-compare`, archive then restore the first character active on both sides, `PUT /api/settings` with `|^XtaskCompare$` added to the mule pattern then restored, `POST /api/backup/run`), then the 72 GET again (gaps prefixed `after the writes: `); a step without its precondition is skipped and shown, without counting as a gap. The writes are refused (nothing sent, code 1) if a server points to the game's saves folder (`Saved Games\Diablo II Resurrected`) or if both share the same saves folder. The backup really writes into the configured backup folder; if D2R is running, both servers refuse the archiving.

Measuring a real scan (test ignored by default, `rust/crates/d2r-infra/tests/measure_scan.rs`, read-only): it loads the game tables, does a cold scan then a warm scan of the given folder, and prints the durations, the numbers of characters, stashes and items, and the "re-read / taken from the cache" summary. Run it on a **copy** of the saves, never on the real ones:
```bash
D2R_SAVES_DIR='C:\path\to\copy' WSLENV="D2R_SAVES_DIR:$WSLENV" \
  cargo.exe test --release -p d2r-infra --test measure_scan -- --ignored --nocapture
```
Measurement of 2026-12-09 (91 files, 2,939 items): tables in 26 ms, cold scan in 40 ms, warm scan in 15 ms.

Running the Rust server (`d2r-server`, configuration read like the Java's, see [configuration.md](../technical/configuration.md)) on a **copy** of the saves, a temporary `settings.json` and a port other than 8080; Ctrl+C stops it:
```bash
cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
  --d2r.settings-file='C:\path\to\tmp\settings.json' --server.port=18192 \
  --spring.web.resources.static-locations='file:C:/path/to/copy-of-dist/'
```

The crate `d2r-server` builds **two executables** with the same code (`startup::launch`): `d2r-server.exe`, a console program, for development, the tests, `cargo xtask measure` and `cargo xtask compare` (logs in the console, Ctrl+C stops it); `d2r-save-manager.exe`, without a console (`windows` subsystem), for the launch at logon by the installer. Started from a terminal, `d2r-save-manager.exe` gives the prompt back at once, shows its logs only if its output is redirected (they are always in `logs/d2r-save-manager.log` of the data folder) and ignores Ctrl+C: stop it with Quit in the menu of its icon, or `taskkill`.

Pitfalls:
- an environment variable from WSL only reaches a Windows program if it is listed in `WSLENV`; a path given as an argument is converted with `wslpath -w`;
- a program installed under Windows after WSL started (Git for Windows, for example) is not in the PATH that WSL passes to `cargo.exe` until WSL is restarted. Until then, give it a PATH made only of Windows folders:
  ```bash
  WINPATH=$(echo "$PATH" | tr ':' '\n' | grep '^/mnt/c/' | paste -sd:)
  env PATH="/mnt/c/Users/Alexandre/.cargo/bin:/mnt/c/Program Files/Git/cmd:$WINPATH" WSLENV="PATH/l:$WSLENV" cargo.exe xtask verify
  ```
  `cargo deny` needs `git` to download the security advisory database;
- the files in `rust/` use `\n` line endings (`rustfmt.toml`, `rust/.gitattributes`).

## CI and release (GitHub Actions)

- `.github/workflows/ci.yml`: on each push to `main` or `migration-langage` and on each pull request, two Ubuntu jobs and one Windows job; for a release (`release.yml` calls it with the input `mutations: true`), five more Windows jobs: the four mutation shares and their check. The backend runs `mvn -B clean verify` (Temurin 27); on failure, the surefire, JaCoCo and PIT reports are attached to the run (`backend-reports`). The front end runs `npm ci`, `npm run test:coverage` then `npm run build` (Node 22). The Rust code (`windows-latest`) is split into three jobs (2026-12-09):
  - `rust` installs the two toolchains read from `rust/rust-toolchain.toml` and `rust/rust-toolchain-coverage.toml`, then cargo-llvm-cov and cargo-deny at the local versions (`taiki-e/install-action`), and runs `cargo xtask verify --without-mutants` (format, clippy, tests, coverage, licences);
  - `rust-mutants` (releases only, `if: inputs.mutations`), a matrix of four shares run in parallel: `cargo xtask mutants --shard k/4` (k from 0 to 3) runs cargo-mutants on the files of `rust/.cargo/mutants.toml`, two mutants at a time, with a round-robin distribution (`--sharding round-robin`), and writes its report to `rust/target/mutants-k/mutants.out/`. Each share publishes its `outcomes.json` (artefact `rust-mutants-k`) and, on failure, its whole report (`rust-mutants-report-k`);
  - `rust-mutants-check`, after the four shares, downloads their `outcomes.json` and runs `cargo xtask mutants-check`: total of the mutants and comparison of the survivors with the ledger. The four paths are written out in full: a missing artefact makes the check fail.

  To run one share locally: `cargo.exe xtask mutants --shard 0/40`, then `cargo.exe xtask mutants-check target/mutants-0/mutants.out/outcomes.json`.
- `.github/workflows/release.yml`: on the push of a version tag (`0.15`, or `0.15.1`), or by hand (*Run workflow*, with an existing tag):
  1. checks that the tag matches the version in `backend/pom.xml` (tag `X.Y` for `X.Y.0`), otherwise fails;
  2. reruns the full CI (`ci.yml` called as `workflow_call`);
  3. builds the Windows setup (`installer/windows/build.sh` under Git Bash on `windows-latest`; Inno Setup installed by Chocolatey if missing);
  4. creates the GitHub release for the tag (title "D2R Save Manager <tag>", generated notes) with `D2RSaveManager-setup-<version>.exe`, or replaces that file if the release already exists.

The workflow run by hand checks the CI on `main`, but builds the setup from the tag.

The git repository is in **SHA-256** (`git rev-parse --show-object-format`). `actions/checkout` cannot read it ("couldn't find remote ref <sha>"): each job therefore fetches the code itself (`git init --object-format=sha256`, `git fetch --depth 1 origin <ref>` with the workflow token, `git checkout FETCH_HEAD`). Do not put `actions/checkout` back.

## Running

```bash
./start.sh                                   # backend (8080) + front end (5173), compiles if needed
cd backend && ./mvnw spring-boot:run         # backend only
cd frontend && npm install && npm run dev    # front end only, /api relayed to the backend
```

## Testing without touching the real saves

To test, run a copy of the jar on a copy of the saves, with a temporary database and settings:

```bash
D2R_SAVES_DIR=<copy> PORT=18191 D2R_DB_URL=jdbc:h2:file:<tmp>/d2r \
  java -Dd2r.settings-file=<tmp>/settings.json -jar <copy-of-the-jar>
BACKEND_URL=http://127.0.0.1:18191 node node_modules/vite/bin/vite.js --port 5193 --strictPort
```

To test the backup of the saves, add `D2R_BACKUP_ENABLED=true D2R_BACKUP_DIR=<tmp>/backups` (a temporary folder, outside the copy of the saves): a `STARTUP` backup takes place as soon as it starts. To check the daily backup without waiting, set `dailyTime` to the next minute (`PUT /api/backup`). The game-related backups can only be tested with D2R.exe running.
