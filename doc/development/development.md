# Development: building, running, testing

[← Index](../../llm.md)

Build and test commands, and the procedure for testing without risk to the real saves. The working instructions for Claude Code are in [CLAUDE.md](../../CLAUDE.md).

## Environment

The backend is built on **native Windows** (target `x86_64-pc-windows-msvc`), from the Windows clone of the repository `C:\dev\D2RSaveManager` (the only clone). Claude Code runs in WSL and launches `cargo.exe` through interoperability, working on `/mnt/c/dev/D2RSaveManager`. The Java of `main` is kept on the `legacy` branch of GitHub.

Since release 1.0, each new feature is developed on its own branch `feature/<short-name>`, created from `main`, and merged into `main` (`--no-ff`) once the user declares it finished and the runners confirm the final green (user rule, 2026-12-11).

Tools installed under Windows: rustup (stable toolchain pinned in `backend/rust-toolchain.toml`, measurement nightly in `backend/rust-toolchain-coverage.toml`), Visual Studio Build Tools 2022 (C++), Git for Windows, and `cargo install --locked cargo-llvm-cov cargo-mutants cargo-deny`. For the licence notice of the delivered crates: `cargo install cargo-about --locked --features cli` (without `--features cli`, no executable is installed), then, from `backend/`, `cargo.exe about generate --manifest-path crates/d2r-server/Cargo.toml --locked --fail about.hbs -o THIRD-PARTY-LICENSES.html` (generated file, not versioned; the accepted licences of `backend/about.toml` are exactly the `allow` list of `backend/deny.toml`). Front end: Node.js 20+ (`~/.local/opt/node-v*` under WSL).

## Commands

```bash
export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
cd /mnt/c/dev/D2RSaveManager/backend
cargo.exe build --release -p d2r-server   # target/release/d2r-server.exe and d2r-save-manager.exe
cargo.exe test --workspace            # tests
cargo.exe test -p xtask ledger        # one crate, one filter
cargo.exe xtask verify                # all the gates, slow (coverage and mutations): what counts (see testing.md)
cargo.exe xtask verify --without-mutants  # all the gates except mutations
cargo.exe xtask mutants --shard 0/40  # one share of the mutations (report: target/mutants-0/mutants.out/)
cargo.exe xtask mutants-check <outcomes.json>...  # total of the shares and ledger of survivors
cargo.exe xtask measure --port 18192 --env D2R_SETTINGS_FILE='C:\tmp\settings.json' --env D2R_SAVES_DIR='C:\path\to\copy' -- target/release/d2r-server.exe
                                      # start-up, cold and warm scans, peak memory of a server (copies only, never 8080)
cargo.exe xtask compare --reference http://127.0.0.1:18191 --candidate http://127.0.0.1:18192
                                      # the 75 GET of the golden files sent to two servers, first gap per request
cargo.exe xtask compare --reference … --candidate … --writes
                                      # + the golden writes, a real sequence of writes, then the GET again: disposable COPIES only

cd frontend && npm test               # Vitest tests
cd frontend && npm run test:coverage  # + coverage and gate (coverage-ledger.txt)
cd frontend && npm run build          # vue-tsc --noEmit then vite build (frontend/dist/)
```

Validation reference: 89 real characters and 3,412 real items, read without error.

Golden files: after an intended change of the API or of a description, `D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast` regenerates `backend/testdata/golden/`; the diff is reviewed line by line (see [backend/testdata/golden/README.md](../../backend/testdata/golden/README.md)).

`cargo xtask compare` (step 7 of the migration) compares two running servers. Its options `--reference` and `--candidate` name the two servers (they were `--java` and `--rust` during the parallel run against the former backend, renamed in step 9; the old names are refused, exit code 2); any two servers of the API can be compared, gaps read `reference …, candidate …`. Each server gives its saves folder through `GET /api/settings` then its backup folder through `GET /api/backup`, read once at the start; responses are compared on the status, then the Content-Type, then the body normalised like the golden replay (`<TIMESTAMP>`, `<DURATION>`, `<REVISION>`, `<SAVES_DIR>` of each server) (a `timestamp` or `startedAt` only in the date format of the API, `2026-01-01T10:15:30.120Z`: a server from before increment 11a of step 9 shows its dates as gaps) and, for the environment of each server, `nextScanAt` other than 0 as `<TIMESTAMP>` (0 means no scan planned and stays) and its backup folder as `<BACKUP_DIR>` wherever it appears in a string (replaced before the saves folder; an empty backup folder replaces nothing), and only the first gap of each request is reported (the `version` of the status and the `build` of the scans are not normalised: two servers of different versions show them as gaps) (a JSON pointer, values cut at 120 characters). Exit codes: 0 `SAME RESPONSES (N requests)`, 1 gaps, 2 bad usage; port 8080 is refused. With `--writes`: the 136 golden requests (79 GET and 57 writes, in the order of the index), then a real sequence (create, rename then delete the folder `xtask-compare`, archive then restore the first character active on both sides, `PUT /api/settings` with `|^XtaskCompare$` added to the mule pattern then restored, `POST /api/backup/run`), then the 79 GET again (gaps prefixed `after the writes: `); a step without its precondition is skipped and shown, without counting as a gap. The writes are refused (nothing sent, code 1) if a server points to the game's saves folder (`Saved Games\Diablo II Resurrected`) or if both share the same saves folder. The backup really writes into the configured backup folder; if D2R is running, both servers refuse the archiving.

With `--exhaustive [--max-searches N]` (default 500), after the golden requests (and the writes, with `--writes`), `compare` walks the data itself, discovered in the responses of the `--reference` server and sent to both: the folders and the characters of each folder, the detail of every character, every stash, every page of `/api/items` (size 1000) for each scope (all, active, archived) and for each owner, every unique and set met in the items, then one search per distinct item name (at most N, spread evenly over the sorted names). The whole pass runs for each (`language`, `itemLanguage`) of en/en, fr/fr, en/fr and fr/en, switched with `PUT /api/settings` on both servers (then `GET /api/status` until the languages show), and each server gets its own languages back at the end. Same guards as `--writes` (never the game's saves folder, never a shared saves folder). The report adds one line per language and route (`en/fr /api/items: 9 compared, 9 identical, 0 different`), and prints at most 200 gaps (all counted). About 3,800 requests for 90 characters and 3,000 items, with bodies of several MB: run it when the machine is free.

Measuring a real scan (test ignored by default, `backend/crates/d2r-infra/tests/measure_scan.rs`, read-only): it loads the game tables, does a cold scan then a warm scan of the given folder, and prints the durations, the numbers of characters, stashes and items, and the "re-read / taken from the cache" summary. Run it on a **copy** of the saves, never on the real ones:
```bash
D2R_SAVES_DIR='C:\path\to\copy' WSLENV="D2R_SAVES_DIR:$WSLENV" \
  cargo.exe test --release -p d2r-infra --test measure_scan -- --ignored --nocapture
```
Measurement of 2026-12-09 (91 files, 2,939 items): tables in 26 ms, cold scan in 40 ms, warm scan in 15 ms.

### Lints

The lints are those of the workspace (`backend/Cargo.toml`, inherited by every crate through `lints.workspace = true`), and the clippy gate turns every warning into an error (`-D warnings`):

- `unsafe_code = "forbid"` and `clippy::all`;
- `unreachable_pub` (a lint of rustc): an item that is not reachable from outside its crate is written `pub(crate)` or `pub(super)`. `cargo.exe clippy --fix --allow-no-vcs --workspace --all-targets` rewrites them (`--allow-no-vcs` is needed in a git worktree, which cargo does not recognise as a repository);
- `clippy::cast_possible_truncation`: no `as` that may truncate. A number of bits read from a save goes through `BitReader::read_bits_u8::<N>` or `read_bits_u16::<N>` of `d2r-save` (bound checked at compile time); elsewhere `From` / `try_from`. The only `#[expect]` is on `truncated_i32` of `d2r-infra/src/json_settings_store.rs` (a float has no safe conversion to an integer).

## Launch scripts

`start.sh` (from WSL) and `start.cmd` (from a Windows terminal) build what is missing or out of date (`cargo build --release --locked -p d2r-server`, which is incremental; `npm ci` if `node_modules` is missing; `npm run build` if `frontend/dist/` is missing, older than the sources (`start.sh` only) or `REBUILD=1`), copy `d2r-server.exe` and `frontend/dist/` into `.run/` (ignored by git, so that a rebuild does not disturb the running server), then run the server in the foreground: on the **real data** (saves folder and data folder of the installed application), port `D2R_PORT` (8080 by default), interface served by the backend. Ctrl+C stops it; if the application already runs on the same data folder, its interface opens instead. `D2R_SAVES_DIR` sets the saves folder; extra arguments go to the server, for example `./start.sh --d2r.settings-file='C:\tmp\settings.json' --d2r.tray=false` with `D2R_PORT` and `D2R_SAVES_DIR` to run it on a copy. `start.sh` finds Node.js in `~/.local/opt/node-v*` and `cargo.exe` in the Windows profile; `node_modules` is platform-specific (Linux from WSL, Windows from `start.cmd`).

## Running without touching the real saves

Run the server on a **copy** of the saves, with a temporary `settings.json` (its folder is the data folder: histories, logs, lock), a port other than 8080 and, to test the backups, a temporary backup folder outside the copy. The backend serves a **copy** of the compiled front end (`npm run build`, then copy `frontend/dist/`), so that a rebuild does not disturb it; Ctrl+C stops it:
```bash
cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
  --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
  --d2r.web-dir='C:/path/to/copy-of-dist/'
```
Then open `http://127.0.0.1:18192/` in a Windows browser. Configuration: [configuration.md](../technical/configuration.md).

To test the backup of the saves, add `--d2r.backup.enabled=true --d2r.backup.dir='C:\path\to\tmp\backups'` (a temporary folder, outside the copy of the saves): a `STARTUP` backup takes place as soon as it starts. To check the daily backup without waiting, set `dailyTime` to the next minute (`PUT /api/backup`). The game-related backups can only be tested with D2R.exe running. The git commit / push must only run on a repository cloned from a local bare repository, never on a copy whose `origin` is a real remote (see CLAUDE.md).

The Vite development server (`cd frontend && npm run dev`, port 5173, `BACKEND_URL` = backend address, `http://127.0.0.1:8080` by default) relays `/api` to the backend; it must run where it can reach the backend's address (from WSL, Windows' `127.0.0.1` is not reachable).

The crate `d2r-server` builds **two executables** with the same code (`startup::launch`): `d2r-server.exe`, a console program, for development, the tests, `cargo xtask measure` and `cargo xtask compare` (logs in the console, Ctrl+C stops it); `d2r-save-manager.exe`, without a console (`windows` subsystem), for the launch at logon (see [windows-installer.md](../installation/windows-installer.md)).

## Pitfalls of Rust from WSL

- an environment variable from WSL only reaches a Windows program if it is listed in `WSLENV`; a path given as an argument is converted with `wslpath -w`;
- a program installed under Windows after WSL started (Git for Windows, for example) is not in the PATH that WSL passes to `cargo.exe` until WSL is restarted. Until then, give it a PATH made only of Windows folders:
  ```bash
  WINPATH=$(echo "$PATH" | tr ':' '\n' | grep '^/mnt/c/' | paste -sd:)
  env PATH="/mnt/c/Users/Alexandre/.cargo/bin:/mnt/c/Program Files/Git/cmd:$WINPATH" WSLENV="PATH/l:$WSLENV" cargo.exe xtask verify
  ```
  `cargo deny` needs `git` to download the security advisory database, and the golden replay needs `git` in the `PATH`;
- the files in `backend/` use `\n` line endings (`rustfmt.toml`, `backend/.gitattributes`), except the game data (`crates/*/donnees/**`) and the test files (`testdata/**`), kept as `-text`.

## Screenshots of the user guide

The screenshots of the [user guide](../functional/user-guide.md) (`doc/functional/images/user-guide/`, PNG, 1440 px wide) are taken on the reference saves, in English (user decisions, 2026-12-13), never on the real saves: their names and items become public in the repository.

1. Copy `backend/testdata/saves/` to a neutral path, for example `C:\Users\Public\Saved Games\Diablo II Resurrected` (the paths show in the Settings window and the Backups tab: never a path holding the user's name), with `Lydia.d2s` copied into an `Archive` subfolder; a backup folder such as `C:\Users\Public\D2R backups`.
2. Start a copy of the built server on that copy (see [Running without touching the real saves](#running-without-touching-the-real-saves)), port other than 8080, `--d2r.language=en --d2r.item-language=en`, serving a copy of `frontend/dist/`.
3. Add to that copy of `dist/` a page `zz-shot.html` that loads the application in a full-size iframe, presets the tab through `localStorage` (`tab`: `characters`, `items`, `transfer`, `backup`, `scans`; a tab clicked in headless mode keeps the highlight of the former one, the CSS transitions being frozen), then runs the clicks of one scenario (open a card, type a search, tick items and open **Move to…**, choose owners in the Transfer tab, hover a statistic or a tile).
4. Take each screenshot with headless Edge: `msedge.exe --headless=new --disable-gpu --hide-scrollbars --window-size=1440,900 --virtual-time-budget=14000 --screenshot=<file> "http://127.0.0.1:<port>/zz-shot.html?s=<scenario>&t=<tab>"` (a taller window for the sheets: 1000 to 1500 px), one Edge profile per screenshot, the former file deleted first.
5. Look at every screenshot before copying it into `doc/functional/images/user-guide/`, then stop the server (`--quit`) and delete the copies (the `C:\Users\Public` folders included).

## User guide as a PDF

`frontend/public/user-guide.pdf` (served at `/user-guide.pdf`) is the [user guide](../functional/user-guide.md) as an A4 PDF. Regenerate it, then commit it, **whenever `doc/functional/user-guide.md` or its screenshots change** (and at a release, for the version on its title page):

```bash
export PATH="$(ls -d ~/.local/opt/node-v*/bin | tail -1):$PATH"
cd frontend && npm run user-guide:pdf
```

`scripts/user-guide-pdf.mjs` turns the Markdown into HTML with `marked` (devDependency, MIT), embeds the screenshots (`images/user-guide/*.png`) as `data:` URIs, turns the relative links to other documents into GitHub links (`https://github.com/Eikoo33/D2RSaveManager/blob/main/doc/…`; anchors of the guide stay internal), drops the "← Index" line, adds a title page (name and version of `package.json`) and a print stylesheet (A4, light background, images at the page width, no page break inside an image, a table or a code block). The HTML, in a temporary folder of the OS (deleted afterwards), is printed by headless Edge (`--headless=new --disable-gpu --no-pdf-header-footer --print-to-pdf`, own temporary profile); from WSL, the paths given to Edge go through `wslpath -w`. Edge is looked for at `C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe` (`/mnt/c/…` from WSL); the `EDGE` variable gives another path. The script is a build tool outside `src/`: it is not covered by the Vitest coverage gate; check the PDF by opening it (about 19 pages, 2.5 MB on 2026-12-13).

## Updating the game data after a D2R patch

The game tables are embedded in the binary (`backend/crates/d2r-save/donnees/`, `backend/crates/d2r-core/donnees/`); their origins are listed in the README ("Sources and licences"). After a D2R patch, update them from these sources (user rule, 2026-12-12: keep this list as the place to look):

- **[blizzhackers/d2data](https://github.com/blizzhackers/d2data)** (MIT, "Diablo 2 Resurrected 3.0 JSON Data", folder `json/`): the source of `gems.txt`, `properties.txt` and `experience.txt` (`backend/crates/d2r-core/donnees/excel/`), converted from `json/gems.json`, `json/properties.json` and `json/experience.json`, keeping only the columns the application reads (every column for `experience.txt`; tab-separated, CRLF, in `lineNumber` order, so the `MaxLvl` row of `experience.txt` comes first); current commit `85b25c06` (2026-11-14). The repository also holds the other tables (`uniqueitems`, `setitems`, `sets`, `hireling`, `itemstatcost`…), useful to check a patch. Read it without cloning: `~/.local/opt/gh/bin/gh api "repos/blizzhackers/d2data/contents/json/<file>.json?ref=<commit>" --jq .content | base64 -d`; its last commits: `gh api "repos/blizzhackers/d2data/commits?path=json/<file>.json&per_page=3"`.
- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT): the Excel tables and strings; [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT): decoding tables of older save versions; [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel): reference.
- The game's own archives (`hireling.txt`, `automagic.txt`, extracted with [CascLib](https://github.com/ladislav-zezula/CascLib)): only read, never touch the game installation; running a home-built extractor needs the user's agreement.

Procedure: (1) compare the new data with the embedded tables, cell by cell on the rows matched by `*ID` (the comparison of 2026-12-12 found d2data identical for `hireling`, and different on `uniqueitems` / `setitems` / `sets` only for the rows of ladder seasons 15 and 16, none touching strength or dexterity: see `business-rules.md`, "Active items"); report any difference to the user before replacing a table; (2) replace the files, keeping their format; (3) run the tests, regenerate the golden files if the output changes (see `backend/testdata/golden/README.md`) and review the diff; (4) update the commit and date in the README, in `donnees/LICENSE-*.txt` when the source's notice names it, in `business-rules.md` and here; (5) update the game version mentioned in the README.

### When a patch adds an item, a stat or a save format

What the application reads from a save and what it takes from the embedded tables (user's question, 2026-12-15): the **rolled values of each item come from the save** (each property is saved as a stat identifier and its value; so are the rolled defense, the runeword stats, the own set bonuses, the sockets, ethereal…), so two copies of an item from before and after a patch each show their own values. The **tables give what every item of a kind shares**: names, property texts, requirements, base damage of weapons, whole-set bonuses, mercenary statistics; they are those of the embedded game version, the way the game recomputes them from its current tables. A patch only needs work when it adds something the embedded tables do not know. How each case shows today:

| What the patch changes | What the application does | How it shows |
|---|---|---|
| **New save format version** (106 or later) | Not refused: `read_d2s` refuses only a version below 97, and `CodecTables::for_version` reads every version from 104 on with the tables of `donnees/codec/105/` (98 and below: `97/`, 99 to 103: `99/`) | If the layout did not change, the save reads normally. If a section moved, its marker is not found: the save is unreadable (`MissingSection`). If the item format changed, the item list fails (`item_error`). **Limit**: a field of the header that changes width without a marker after it could be read wrongly without an error; check the character's name, class, level and statistics against the game |
| **New item base** (code unknown to `armor.txt` / `weapons.txt` / `misc.txt` of the codec) | The item cannot be read (`UnknownItem`); the bits of the following items cannot be aligned either, so the whole item list of that save or stash tab fails | Error of the file in the Scans tab ("unknown item code 'xyz'"), the other saves are read (`EF-SCAN-03`) |
| **New stat** (identifier unknown to `itemstatcost.txt` of the codec), or a stat whose saved width (`CSvBits`) changed | `UnknownStat`, or a misalignment that fails a little further; the item list fails as above | Error of the file ("unknown stat 512") |
| **New unique, set item, set or runeword** (row unknown to the tables of `d2r-core`) | No error: the item is named by its base (`describe/name.rs`), its properties are shown from the save | Wrong name (the base's), no set bonuses for an unknown set, required level from the base only |
| **New stat description or string** | No error: a stat without description gives no line (`describe/stats.rs`) | A property missing from the item's card |
| **Changed values in a table** (requirement, set bonus, mercenary) | The embedded values are used | The card or the statistics show the values of the old version until the table is updated |

Manual procedure, after a patch:

1. **Spot the problem**: the Scans tab lists the unreadable files with their reason (unknown item code, unknown stat, missing section, end of file), so does the log (`logs/d2r-save-manager.log` of the data folder). Note the save version (4 bytes at offset 4 of the `.d2s`, little-endian) and the game version.
2. **Work on a copy**, never on the real saves (see "Running without touching the real saves" above and `CLAUDE.md`): copy the saves that fail, and a save made with the new version, to a temporary folder.
3. **Get the new tables** from the sources listed above (D2ItemToolkit, d2data, or the game's archives read with CascLib, read-only), for the game version of the patch.
4. **Codec tables** (`backend/crates/d2r-save/donnees/codec/`): if only items or stats were added, replace `armor.txt`, `weapons.txt`, `misc.txt`, `itemtypes.txt` and `itemstatcost.txt` of `105/`, keeping their format. If the save format changed (new version whose layout differs), add a folder `donnees/codec/<version>/` and an arm of `CodecTables::for_version`, and adapt `character.rs` / `stash.rs` to the new layout: this is code, developed in TDD like any feature (test from the new save, which goes into `backend/testdata/saves/` only with the user's approval).
5. **Description tables** (`backend/crates/d2r-core/donnees/excel/` and `strings/`): replace the tables and strings that changed (`uniqueitems.txt`, `setitems.txt`, `sets.txt`, `runes.txt`, `item-names.json`, `item-modifiers.json`…), keeping only the columns and keys the application reads, in the same format.
6. **Check**: steps (1) to (4) of the procedure above (compare and report the differences to the user before replacing, tests through the runners, golden files regenerated and reviewed); then a server on the copy (`--d2r.saves-dir` on the copy, another port) to see that the saves that failed are read, and compare a few items with the game.
7. **Documents**: the supported versions ("versions 97 to 105" in the README, the user guide's known limitations, `architecture.md`, `CLAUDE.md`), the game version and the commits of the sources (README, `business-rules.md`, here), then a release.

## CI and release (GitHub Actions)

- `.github/workflows/ci.yml`: on each push to `main` and on each pull request that targets `main` (never on another branch: user rule, 2026-12-10; work branches are checked locally), one Ubuntu job and one Windows job; when it is called with the input `mutations: true`, five more Windows jobs (`release.yml` passes `mutations: false` for now: the full mutation run is disabled for releases, user decision of 2026-12-10): the four mutation shares and their check. The front end runs `npm ci`, `npm run test:coverage` then `npm run build` (Node 22). The Rust code (`windows-latest`) is split into three jobs:
  - `rust` installs the two toolchains read from `backend/rust-toolchain.toml` and `backend/rust-toolchain-coverage.toml`, then cargo-llvm-cov and cargo-deny at the local versions (`taiki-e/install-action`), and runs `cargo xtask verify --without-mutants` (format, clippy, tests, coverage, licences);
  - `rust-mutants` (only with `mutations: true`, `if: inputs.mutations`), a matrix of four shares run in parallel: `cargo xtask mutants --shard k/4` (k from 0 to 3) runs cargo-mutants on the files of `backend/.cargo/mutants.toml`, two mutants at a time, with a round-robin distribution (`--sharding round-robin`), and writes its report to `backend/target/mutants-k/mutants.out/`. Each share publishes its `outcomes.json` (artefact `rust-mutants-k`) and, on failure, its whole report (`rust-mutants-report-k`);
  - `rust-mutants-check`, after the four shares, downloads their `outcomes.json` and runs `cargo xtask mutants-check`: total of the mutants and comparison of the survivors with the ledger. The four paths are written out in full: a missing artefact makes the check fail.

  To run one share locally: `cargo.exe xtask mutants --shard 0/40`, then `cargo.exe xtask mutants-check target/mutants-0/mutants.out/outcomes.json`.
- `.github/workflows/release.yml`: on the push of a version tag `X.Y` (checked against `version` of `[workspace.package]` in `backend/Cargo.toml`; its commit must be on `main`, since a release is always made from `main`, otherwise the workflow stops), it reruns the full CI (`ci.yml` called as `workflow_call`, with the mutations), builds the setup of the Rust binary on `windows-latest` with `installer/windows/build.sh` (Rust toolchain, `cargo-about` 0.9.3 through `taiki-e/install-action`, Node 22, Inno Setup) and publishes the GitHub release, whose note is the file `doc/versions/release-notes/<tag>.md` (new features and bug fixes; the `version` job refuses a tag without this file, unless the release already exists). It first ran for version 1.0 on 2026-12-10 (see [windows-installer.md](../installation/windows-installer.md)). The full procedure is in [release.md](release.md).

The git repository is in **SHA-256** (`git rev-parse --show-object-format`). `actions/checkout` cannot read it ("couldn't find remote ref <sha>"): each job therefore fetches the code itself (`git init --object-format=sha256`, `git fetch --depth 1 origin <ref>` with the workflow token, `git checkout FETCH_HEAD`). Do not put `actions/checkout` back.
