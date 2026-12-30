# Development: building, running, testing

[← Index](../../llm.md)

Build and test commands, and the procedure for testing without risk to the real saves. The working instructions for Claude Code are in [CLAUDE.md](../../CLAUDE.md).

## Environment

### Where the code is built

- The backend is built on **native Windows**, target `x86_64-pc-windows-msvc`.
- It is built from the Windows clone of the repository, `C:\dev\D2RSaveManager`, the only clone.
- Claude Code runs in WSL. It launches `cargo.exe` through interoperability, working on `/mnt/c/dev/D2RSaveManager`.
- The Java backend of the versions before 1.0 is on the `legacy` branch of GitHub.

### One branch per feature

Each new feature is developed on its own branch `feature/<short-name>`, created from `main`.

1. The increments are developed on the branch.
2. When the feature changes what the user sees, the [user guide](../functional/user-guide.md) is updated on the branch: text, screenshots retaken (see [Screenshots of the user guide](#screenshots-of-the-user-guide)) and PDF regenerated.
3. Once the user declares the feature finished and the runners confirm the final green, the branch is merged into `main` (`--no-ff`).

### Tools installed under Windows

| Tool | Use |
|---|---|
| rustup | Rust toolchains: the stable one pinned in `backend/rust-toolchain.toml`, the measurement nightly in `backend/rust-toolchain-coverage.toml` |
| Visual Studio Build Tools 2022 (C++) | the MSVC linker of the Windows target |
| Git for Windows | `git` for `cargo deny` and the golden replay |
| `cargo install --locked cargo-llvm-cov cargo-mutants cargo-deny` | coverage, mutations, licences and advisories |
| `cargo install cargo-about --locked --features cli` | the licence notice of the delivered crates. Without `--features cli`, no executable is installed |
| Node.js 20+ | the front end (`~/.local/opt/node-v*` under WSL) |

The licence notice is generated from `backend/`:

```bash
cargo.exe about generate --manifest-path crates/d2r-overlay/Cargo.toml --locked --fail about.hbs -o THIRD-PARTY-LICENSES.html
```

- The command starts from the crate `d2r-overlay`. This crate depends on `d2r-server`. The notice therefore covers both delivered executables.
- `THIRD-PARTY-LICENSES.html` is a generated file, not versioned.
- The accepted licences of `backend/about.toml` are exactly the `allow` list of `backend/deny.toml`.

## Commands

```bash
export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
cd /mnt/c/dev/D2RSaveManager/backend
cargo.exe build --release -p d2r-server   # target/release/d2r-server.exe and d2r-save-manager.exe
cargo.exe build --release -p d2r-overlay  # target/release/d2r-overlay.exe
cargo.exe test --workspace            # tests
cargo.exe test -p xtask ledger        # one crate, one filter
cargo.exe xtask verify                # all the gates, slow (coverage and mutations): what counts (see testing.md)
                                      # its first gate checks the layers of the modules of d2r-app (quality/app-layers.txt)
cargo.exe xtask verify --without-mutants  # all the gates except mutations
cargo.exe xtask mutants --shard 0/40  # one share of the mutations (report: target/mutants-0/mutants.out/)
cargo.exe xtask mutants-check <outcomes.json>...  # total of the shares and ledger of survivors
cargo.exe xtask measure --port 18192 --env D2R_SETTINGS_FILE='C:\tmp\settings.json' --env D2R_SAVES_DIR='C:\path\to\copy' -- target/release/d2r-server.exe
                                      # start-up, cold and warm scans, peak memory of a server (copies only, never 8080)
cargo.exe xtask compare --reference http://127.0.0.1:18191 --candidate http://127.0.0.1:18192
                                      # the 156 GET of the golden files sent to two servers, first gap per request
cargo.exe xtask compare --reference … --candidate … --writes
                                      # + the golden writes, a real sequence of writes, then the GET again: disposable COPIES only

cargo.exe xtask test-types            # number of tests of each type
cargo.exe test --workspace __unit     # the tests of one type: __unit, __integration or __golden

cd frontend && npm test               # Vitest tests
cd frontend && npx vitest run --tagsFilter unit   # the tests of one type: unit, component or integration
cd frontend && npm run test:coverage  # + coverage and gate (coverage-ledger.txt)
cd frontend && npm run build          # vue-tsc --noEmit, then vite build of the application and of the overlay page (frontend/dist/)
```

Validation reference ([`ENF-08`](../functional/functional-specification.md#enf-08)): in the real saves, 89 characters and 3,412 items are read without error. This measurement is not the one of the reference figures in [Measuring a real scan](#measuring-a-real-scan).

**Golden files**: after an intended change of the API or of a description, this command regenerates `backend/testdata/golden/`:

```bash
D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast
```

The diff is then reviewed line by line (see [backend/testdata/golden/README.md](../../backend/testdata/golden/README.md)).

### Comparing two servers: `cargo xtask compare`

`cargo xtask compare` compares the answers of two running servers of the API.

#### Options and exit codes

- `--reference` and `--candidate` name the two servers. Any two servers of the API can be compared. Gaps read `reference …, candidate …`.
- The options `--java` and `--rust` are refused, with exit code 2.
- Port 8080 is refused.

| Exit code | Meaning |
|---|---|
| 0 | `SAME RESPONSES (N requests)` |
| 1 | gaps |
| 2 | bad usage |

#### How the responses are compared

1. At the start, each server is asked once for its saves folder (`GET /api/settings`), then for its backup folder (`GET /api/backup`).
2. The responses are compared on the status, then the Content-Type, then the body.
3. Only the first gap of each request is reported, as a JSON pointer, with values cut at 120 characters.

Before the comparison, the body is normalised like the golden replay:

| Replaced by | What |
|---|---|
| `<TIMESTAMP>` | a `timestamp` or `startedAt`, only in the date format of the API (`2026-01-01T10:15:30.120Z`). A server that writes its dates in another format shows them as gaps |
| `<TIMESTAMP>` | `nextScanAt` other than 0. The value 0 means no scan planned, and stays |
| `<TIMESTAMP>` | a numeric `startedAt` at the root of a body, and every `foundAt` equal to it (see below the table) |
| `<TIMESTAMP>` | otherwise, a numeric `dated.startedAt`: the start of the dated collection in progress (`GET /api/collection/dated`) |
| `<DURATION>` | the `durationMs` of a scan |
| `<REVISION>` | the `revision` of the status, the `fingerprint` of a scan |
| `<BACKUP_DIR>` | the backup folder of each server, wherever it appears in a string. It is replaced before the saves folder. An empty backup folder replaces nothing |
| `<SAVES_DIR>` | the saves folder of each server |
| `<DATA_DIR>`, `<DAY>`, `<TIME>` | the data folder, the day and the time of a `setAside` or `datedSetAside` path, `<data folder>\set-aside\YYYYMMDD\<name>-HHMMSS`. The number of a file whose name was taken in the same second (`-2` to `-100` before `.json`) goes into `<TIME>`. Another value stays |

A numeric `startedAt` at the root of a body is the start of a collection (`GET /api/collection` of a started collection, of a dated collection, the answer of `POST /api/collection/dated`). The finds taken over at that start have a `foundAt` equal to it. Each server dates them at its own time. The other dates of the finds (Chronicle, scans) are compared.

Not normalised: the `version` of the status and the `build` of the scans. Two servers of different versions show them as gaps.

#### With `--writes`

The run has three parts:

1. **The golden requests**: the 261 of the index (156 GET and 105 writes), in the order of the index.
   - Eleven of them are not sent, refusals included:
     - the six that ask to open a folder in the Explorer (`POST /api/backup/open-folder`, `POST /api/backup/copies/{day}/open-folder`, `POST /api/logs/open-folder`). They would open a window on the machine;
     - the four deletions of a backup (`DELETE /api/backup/copies/{day}`). They would send a dated backup of a server to the real Recycle Bin;
     - the import of the data (`POST /api/data/import`). It would replace the files of the data folder of a server.
   - None of these eleven is a GET. So 250 requests are sent: the 156 GET and 94 writes.
   - `<SAVES_DIR>` and `<BACKUP_DIR>` in their bodies are replaced by the folders of each server. With no backup folder, `<BACKUP_DIR>` becomes an empty string.
   - Among the requests sent, `PUT /api/backup` with `{"dir":""}` clears the backup folder of both servers for three errors. Then `{"dir":"<BACKUP_DIR>"}` sets it back.
   - Among the requests sent, the start and the deletion of a dated collection write in the data folder of each server. The deletion sets the file aside there.
   - Among the requests sent, the restore of `Eikar` from the backup `20260101` really restores it on a server whose backup folder holds that day. Otherwise it is a refusal.
2. **A real sequence**:
   - create, rename then delete the folder `xtask-compare`;
   - archive, then restore, the first character active on both sides;
   - `PUT /api/settings` with `|^XtaskCompare$` added to the mule pattern, then restored;
   - `POST /api/backup/run`.
3. **The 156 GET again**: the same GET as in the first part. Their gaps are prefixed `after the writes: `.

A step without its precondition is skipped and shown. It does not count as a gap.

Guards and effects:

- The writes are refused (nothing sent, code 1) if a server points to the game's saves folder (`Saved Games\Diablo II Resurrected`).
- They are refused too if both servers share the same saves folder.
- The backup really writes into the configured backup folder.
- If D2R is running, both servers refuse the archiving.

#### With `--exhaustive [--max-searches N]`

After the golden requests (and the writes, with `--writes`), `compare` walks the data itself. It discovers the data in the responses of the `--reference` server, and sends the requests to both servers:

- the folders, and the characters of each folder;
- the detail of every character, then the same with its first aura alone (`auras`), if it has one;
- every stash;
- every page of `/api/items` (size 1000), for each scope (all, active, archived) and for each owner;
- every unique and set met in the items, and every runeword met in the items for each category of its base (`/api/runeword`);
- one search per distinct item name: at most N (500 by default), spread evenly over the sorted names.

The whole pass runs for each (`language`, `itemLanguage`) pair: en/en, fr/fr, en/fr and fr/en.

- The languages are switched with `PUT /api/settings` on both servers, then `GET /api/status` is called until the languages show.
- Each server gets its own languages back at the end.
- Same guards as `--writes`: never the game's saves folder, never a shared saves folder.

The report adds one line per language and route (`en/fr /api/items: 9 compared, 9 identical, 0 different`). It prints at most 200 gaps, all of them counted.

Size: about 3,800 requests for 90 characters and 3,000 items, with bodies of several MB. Run it when the machine is free.

### Measuring a real scan

The test `backend/crates/d2r-infra/tests/measure_scan.rs` is ignored by default and read-only. It:

1. loads the game tables;
2. does a cold scan, then a warm scan, of the given folder;
3. prints the durations, the numbers of characters, stashes and items, and the "re-read / taken from the cache" summary.

Run it on a **copy** of the saves, never on the real ones:

```bash
D2R_SAVES_DIR='C:\path\to\copy' WSLENV="D2R_SAVES_DIR:$WSLENV" \
  cargo.exe test --release -p d2r-infra --test measure_scan -- --ignored --nocapture
```

The test `backend/crates/d2r-infra/tests/measure_store_queries.rs` is ignored by default and read-only too.

- It wraps the file system adapter in a decorator.
- The decorator counts the calls of each method of the `SaveStore` port. Through this port, the application lists, inspects and reads the saves.
- The test then prints a table of these calls for the cases below.

1. A cold scan, a warm scan, and a quick fingerprint that finds no change. The quick fingerprint (`refresh_if_changed`) is the check made every [`liveScanSeconds`](../technical/configuration.md#livescanseconds) seconds while the game runs (see [architecture.md](../technical/architecture.md)).
2. The two lookups that the other readers of the saves folder are built on:
   - the listing of the archive folders (`is_archive_folder`, used by the restore and the buffer);
   - the files of the first active character (`character_files`, used by the restore and the lookup of an item's owner file).

It is run like the first one, on a copy:

```bash
D2R_SAVES_DIR='C:\path\to\copy' WSLENV="D2R_SAVES_DIR:$WSLENV" \
  cargo.exe test --release -p d2r-infra --test measure_store_queries -- --ignored --nocapture
```

Reference figures, on a copy of real saves (99 save files, characters and shared stashes together, 2,868 items, `--release`):

| Measure | Value |
|---|---|
| Game tables loaded | 31 ms |
| Cold scan | 96 ms, 340 queries of the port |
| Warm scan | 56 ms, 241 queries of the port |
| Quick fingerprint, no change | 241 queries of the port |

### Lints

The lints are those of the workspace (`backend/Cargo.toml`). Every crate inherits them through `lints.workspace = true`, except `d2r-overlay`. The clippy gate turns every warning into an error (`-D warnings`).

| Lint | What it requires |
|---|---|
| `unsafe_code = "forbid"` | no `unsafe` code. `d2r-overlay` has `"deny"` instead |
| `clippy::all` | the default clippy lints |
| `unreachable_pub` (a lint of rustc) | an item that is not reachable from outside its crate is written `pub(crate)` or `pub(super)` |
| `clippy::cast_possible_truncation` | no `as` that may truncate |

- `cargo.exe clippy --fix --allow-no-vcs --workspace --all-targets` rewrites the `unreachable_pub` findings. `--allow-no-vcs` is needed in a git worktree, which cargo does not recognise as a repository.
- `d2r-overlay` writes the same lints in its own `Cargo.toml`. A module cannot lower `forbid`, but it can lower `deny`. The module `win32` lowers it with `#![allow(unsafe_code)]`. When you add a lint to the workspace, add it there too.
- Instead of a truncating `as`:
  - a number of bits read from a save goes through `BitReader::read_bits_u8::<N>` or `read_bits_u16::<N>` of `d2r-save`. `BitReader` is the bit reader of the save format. The bound of these reads is checked at compile time;
  - elsewhere, `From` / `try_from`.
- The only `#[expect]` is on `truncated_i32` of `d2r-infra/src/json_settings_store.rs`. This function truncates a decimal of `settings.json` to an `i32`. A float has no safe conversion to an integer.

## Launch scripts

`start.sh` (from WSL) and `start.cmd` (from a Windows terminal) run the server on the **real data**: the saves folder and the data folder of the installed application.

What they do, in order:

1. They build what is missing or out of date:
   - `cargo build --release --locked -p d2r-server`, which is incremental;
   - `npm ci` if `node_modules` is missing. `start.cmd` does it only when it builds the front end;
   - `npm run build` if `frontend/dist/` is missing, if it is older than the sources (`start.sh` only), or if `REBUILD=1`.
2. They copy `d2r-server.exe` and `frontend/dist/` into `.run/`, ignored by git, so that a rebuild does not disturb the running server.
3. They run the server in the foreground, the interface served by the backend.

| Variable or argument | Effect |
|---|---|
| `D2R_PORT` | the port, 8080 by default |
| `D2R_SAVES_DIR` | the saves folder |
| extra arguments | passed to the server |
| `D2R_OVERLAY=1` | `start.sh` only: it also builds `d2r-overlay.exe` and copies it into `.run/` |

- To run it on a copy: `./start.sh --d2r.settings-file='C:\tmp\settings.json' --d2r.tray=false`, with `D2R_PORT` and `D2R_SAVES_DIR`.
- Ctrl+C stops it.
- `start-overlay.sh` (from WSL) runs `start.sh` with `D2R_OVERLAY=1`. The server then finds the overlay beside it and starts it with the game. It takes the same variables and arguments.
- `start.sh` alone removes the `d2r-overlay.exe` left in `.run/`. The server then runs without the overlay.
- With `--d2r.tray=false`, the server never starts the overlay, even with `start-overlay.sh`.
- If the application already runs on the same data folder, its interface opens instead.
- `start.sh` finds Node.js in `~/.local/opt/node-v*` and `cargo.exe` in the Windows profile.
- `node_modules` is platform-specific: Linux from WSL, Windows from `start.cmd`.

## Running without touching the real saves

Run the server with:

- a **copy** of the saves;
- a temporary `settings.json`. Its folder is the data folder: histories, logs, lock;
- a port other than 8080;
- to test the backups, a temporary backup folder outside the copy;
- a **copy** of the compiled front end (`npm run build`, then copy `frontend/dist/`), so that a rebuild does not disturb it.

```bash
cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
  --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
  --d2r.web-dir='C:/path/to/copy-of-dist/'
```

Then open `http://127.0.0.1:18192/` in a Windows browser. Ctrl+C stops it. Configuration: [configuration.md](../technical/configuration.md).

### Testing the backup of the saves

- Add `--d2r.backup.enabled=true --d2r.backup.dir='C:\path\to\tmp\backups'`, a temporary folder outside the copy of the saves. A `STARTUP` backup takes place as soon as the server starts.
- To check the daily backup without waiting, set `dailyTime` to the next minute (`PUT /api/backup`).
- The game-related backups can only be tested with D2R.exe running.
- The git commit / push must only run on a repository cloned from a local bare repository, never on a copy whose `origin` is a real remote (see CLAUDE.md).

### Vite development server

`cd frontend && npm run dev` starts it on port 5173. It relays `/api` to the backend.

- `BACKEND_URL` is the backend address, `http://127.0.0.1:8080` by default.
- It must run where it can reach that address: from WSL, Windows' `127.0.0.1` is not reachable.

### Size of the JavaScript files

`npm run build` runs [two builds](../technical/frontend.md#build-of-the-overlay-page). The first one builds the application. The second one builds the overlay. Each build lists its page (`index.html` or `overlay.html`) and its files of `frontend/dist/assets/`. It gives the size of each file. It also gives the compressed size (`gzip`) of the JavaScript files, the style sheets and the page. It gives no compressed size for the images and the fonts.

- Each tab and the character sheet have a file of their own (see [Views loaded on demand](../technical/frontend.md#views-loaded-on-demand)).
- Vite warns when a JavaScript file is over 500 kB: `Some chunks are larger than 500 kB after minification`. Neither build may print this warning.
- Do not raise the limit (`build.chunkSizeWarningLimit`). Load the new view on demand instead. To do so, add it to `frontend/src/views.ts`.
- When a file loaded at the start imports a view directly, the view is loaded at the start again. Vite then warns that the dynamic import of the view has no effect.

The page of the application loads two JavaScript files at the start: `index-*.js` and `ButtonIcon-*.js`. The browser loads the others with the views.

A shared file holds the code that several views use. The browser loads it with the first view that needs it. The build names it after one of its modules. So its name does not say all it holds: `ItemPicture-*.js` mostly holds the addresses of the item images.

The main files, for reference:

| File | Holds | Size |
|---|---|---|
| `ButtonIcon-*.js` | Vue, the texts of the interface, the code shared by the whole application | 229 kB |
| `CharacterDetail-*.js` | the character sheet | 92 kB |
| `TransferView-*.js` | the largest tab | 53 kB |
| `index-*.js` | the header, the settings, the dialogs | 52 kB |
| `ItemPicture-*.js` | shared code: the addresses of the item images, the icons of the item types, the drop-down menus, the badge of an archive folder, the drag and the buttons of the cards | 49 kB |

The page of the overlay loads one JavaScript file, `overlay-*.js`. This file holds Vue, the texts and all the views of the overlay. Its size is 351 kB.

### Page of the overlay in a browser

The overlay has its own page, `overlay.html`. `npm run build` writes it in `frontend/dist/`, beside `index.html`. The backend serves it without a route of its own.

Open it in an ordinary browser:

| Server | Address |
|---|---|
| the backend, with `--d2r.web-dir` | `http://127.0.0.1:<port>/overlay.html` |
| the Vite development server | `http://localhost:5173/overlay.html` |

An ordinary browser does not have the windows of the overlay. The [fake shell](../technical/frontend.md#fake-shell) replaces them. The page shows the band until the command `/quit`. The search or the settings open under the band. The cards open beside the search or the settings.

| Action | What happens |
|---|---|
| a click on the band | the panel opens on its last view: the search or the settings |
| a click on a result, or Enter on the chosen result | its card opens beside the panel |
| a click on another result | its card takes the place of the last card that is not pinned. When every card is pinned, one more card opens |
| the pin of a card | the card is pinned, or no longer pinned |
| the ✕ of a card | this card closes. Its row in the search is no longer chosen |
| a drag of the head of a card | nothing. Only the real window moves |
| the command `/close` | the cards that are not pinned close |
| the command `/quit` | everything disappears, the band included. Reload the page to start again |
| a second click on the band | the panel folds. The cards that are not pinned close. The arrow of the band points down again |
| a change in the settings of the overlay | it is saved. The fake shell takes the new shortcut at once. It never refuses it |
| Escape | the same as a second click on the band |

While the panel is folded, a pinned card stays in view, without its buttons. The mouse does not reach it.

The backend gives the real state of the game. The dot of the band follows it.

A card is never higher than the page. To see it scroll, make the browser window lower. The copies scroll first, then the description.

These addresses open the page on a view: `overlay.html#/panel`, `#/settings`, `#/card/<key>`, `#/card/<key>/pinned`, `#/card/<key>/copy/<id>`, `#/card/<key>/copy/<id>/pinned`, `#/card/<key>/copy/<id>/with/spare%3A<id of the other copy>` and `#/copies/<key>`. They are useful to take a screenshot.

The page has no background of its own. The browser shows its default colour behind the surfaces.

### Running the overlay

`d2r-overlay.exe` opens the overlay above the other windows. Its panel takes the keyboard. If someone plays on the machine, start it only with their agreement.

1. Build it: `cargo.exe build --release -p d2r-overlay`.
2. Start a backend with a compiled front end (`--d2r.web-dir`), on a copy of the saves (see [Running without touching the real saves](#running-without-touching-the-real-saves)).
3. Start the overlay with the same settings file and the same port:

   ```bash
   target/release/d2r-overlay.exe --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192
   ```

4. Stop it: `taskkill.exe /IM d2r-overlay.exe`. This asks its windows to close, and the overlay then stops.

The application can also start and stop it, with the game or from the menu of its icon (see [When the overlay runs](../design/overlay-study.md#when-the-overlay-runs)). The application takes the `d2r-overlay.exe` of its own folder. For a local build, this folder is `target/release/`. The application looks for this program once, when it starts. Build the overlay before you start the application.

A backend started with `--d2r.tray=false` never starts the overlay. Without this property, a test server opens it with the game when both conditions are met:

- [`overlayStartWithGame`](../technical/configuration.md#overlaystartwithgame) is `true`, its default value;
- `d2r-overlay.exe` is beside the executable of the server.

The end of the backend also ends the overlay:

- an overlay started by the application ends at once, with the application;
- an overlay started by hand stops by itself, about 20 s later.

Without any backend, an overlay started by hand stops about 20 s after its start. It shows nothing in that case, because its band waits for the settings.

The overlay reads these properties, or their variables, as the backend does:

- `--d2r.address`
- `--d2r.port`
- `--d2r.settings-file`
- `--d2r.log.max-size-mb`
- `--d2r.log.max-files`

An invalid value of another property of the backend also stops the overlay.

| Point | Detail |
|---|---|
| log | `logs/d2r-overlay.log`, in the folder of the settings file |
| second start | a second overlay on the same data folder ends at once. The log says so |
| shortcut | the one of the settings, Ctrl + Space by default. No other program receives it while the overlay runs. Without a backend, the overlay has no shortcut |
| need | WebView2. Windows 11 has it |
| folding | the panel folds by itself when the game takes the foreground. It stays open when another application takes it, a terminal for example (see [Automatic folding](../design/overlay-study.md#automatic-folding)). A pinned card stays on the screen |
| place | the one of the settings, the centre of the top edge by default. The band shows only once the overlay has read it (see [Place on the top edge](../design/overlay-study.md#place-on-the-top-edge)) |
| screen | the overlay goes to the screen of the game when it starts, just before its band shows for the first time and when its panel opens. Without the game, it uses the main screen. A pinned card goes with it, at the same place (see [Screen of the overlay](../design/overlay-study.md#screen-of-the-overlay)) |

**The test of the real windows** is ignored by default. It creates hidden windows and starts WebView2. It never shows a window. It takes neither the keyboard nor a shortcut. Run it only with the agreement of whoever uses the machine:

```bash
cargo.exe test -p d2r-overlay --test native_windows -- --ignored
```

### The two executables

The crate `d2r-server` builds **two executables**. Both run the same code, `startup::launch`, which runs the backend until it stops.

| Executable | Use |
|---|---|
| `d2r-server.exe` | a console program, for development, the tests, `cargo xtask measure` and `cargo xtask compare`. Logs in the console, Ctrl+C stops it |
| `d2r-save-manager.exe` | without a console (`windows` subsystem), for the launch at logon (see [windows-installer.md](../installation/windows-installer.md)) |

## Pitfalls of Rust from WSL

- An environment variable from WSL only reaches a Windows program if it is listed in `WSLENV`.
- A path given as an argument is converted with `wslpath -w`.
- A program installed under Windows after WSL started (Git for Windows, for example) is not in the PATH that WSL passes to `cargo.exe` until WSL is restarted. Until then, give it a PATH made only of Windows folders:
  ```bash
  WINPATH=$(echo "$PATH" | tr ':' '\n' | grep '^/mnt/c/' | paste -sd:)
  env PATH="/mnt/c/Users/Alexandre/.cargo/bin:/mnt/c/Program Files/Git/cmd:$WINPATH" WSLENV="PATH/l:$WSLENV" cargo.exe xtask verify
  ```
  `cargo deny` needs `git` to download the security advisory database, and the golden replay needs `git` in the `PATH`.
- The files in `backend/` use `\n` line endings (`rustfmt.toml`, `backend/.gitattributes`). Exceptions, kept as `-text`: the game data (`crates/*/donnees/**`) and the test files (`testdata/**`).

## Front-end tests from WSL

The folder `/mnt/c` is the Windows disk. This disk is slow from WSL. The whole suite takes about 5 minutes there. It takes 15 to 30 seconds on the Linux disk. Several runs of Vitest at the same time on this disk overload the machine:

- a run stops with `Failed to start forks worker`;
- the other runs become very slow.

So run the tests on a copy of the commit, on the Linux disk:

1. Commit the change. The copy only holds what is in the commit.
2. Create an empty folder on the Linux disk, outside `/mnt/c`:
   ```bash
   COPY=$(mktemp -d)
   ```
3. Go to the root of the repository. Copy the front end and the contract `openapi.yaml` from the commit `<sha>`. The test `api.test.ts` reads this contract:
   ```bash
   git archive <sha> frontend doc/technical/openapi.yaml | tar -x -C "$COPY"
   ```
4. Put Node.js on the PATH, then install the dependencies in the copy:
   ```bash
   export PATH="$(ls -d ~/.local/opt/node-v*/bin | tail -1):$PATH"
   cd "$COPY/frontend" && npm ci
   ```
5. Run the tests with their coverage, then the type check and the build:
   ```bash
   npm run test:coverage
   npm run build
   ```
6. Leave the folder, then delete it:
   ```bash
   cd - && rm -rf "$COPY"
   ```

Never start several runs at the same time, even on copies. Wait for the end of one run before the next one.

### Clock that goes back

The clock of WSL sometimes goes back by several hundred milliseconds. Without a remedy, this makes tests fail at random:

1. A test mounts a component. Vue dates each listener with `Date.now()`.
2. The clock goes back.
3. The test clicks. The event is dated with `Date.now()` too. It looks older than the listener.
4. Vue ignores an event that is not newer than its listener. The click is lost and the test fails.

The remedy is in the set-up of the tests. `frontend/src/vitest.setup.ts` installs a clock that never goes back ([testing.md](testing.md#clock-of-the-tests)). There is nothing to change on the machine.

To see whether the clock went back, read the journal of WSL:

```bash
journalctl -b | grep 'Time jumped backwards'
```

Two sources can set this clock when `systemd` is on in `/etc/wsl.conf`:

- Windows, through the kernel module `hv_utils`;
- an internet time server, through the service `systemd-timesyncd`. `timedatectl` shows it on the line `NTP service`.

The tests do not depend on this setting.

## Screenshots of the user guide

The screenshots of the [user guide](../functional/user-guide.md) are in `doc/functional/images/user-guide/`. They are palette PNG files (256 colours at most), 1440 px wide.

- They are taken on the reference saves, in English.
- Never on the real saves: their names and items become public in the repository.

Steps:

1. **Copy the reference saves** (`backend/testdata/saves/`) to a neutral path, for example `C:\Users\Public\Saved Games\Diablo II Resurrected`.
   - The paths show in the Settings window and the Backups tab: never a path holding the user's name.
   - Copy `Lydia.d2s` into an `Archive` subfolder.
   - Use a backup folder such as `C:\Users\Public\D2R backups`.
2. **Start a copy of the built server** on that copy (see [Running without touching the real saves](#running-without-touching-the-real-saves)):
   - a port other than 8080;
   - `--d2r.language=en --d2r.item-language=en`;
   - serving a copy of `frontend/dist/`.
3. **Add a page `zz-shot.html`** to that copy of `dist/`. It:
   - loads the application in a full-size iframe;
   - presets the tab through `localStorage` (`tab`: `characters`, `items`, `collection`, `transfer`, `backup`, `scans`). In headless mode the CSS transitions are frozen, so a clicked tab keeps the highlight of the previous one;
   - runs the clicks of one scenario: open a card, type a search, tick items and open **Move to…**, choose owners in the Transfer tab, hover a statistic or a tile.
4. **Take each screenshot with headless Edge**:
   ```bash
   msedge.exe --headless=new --disable-gpu --hide-scrollbars --window-size=1440,900 --virtual-time-budget=14000 --screenshot=<file> "http://127.0.0.1:<port>/zz-shot.html?s=<scenario>&t=<tab>"
   ```
   - A taller window for the sheets: 1000 to 1500 px.
   - One Edge profile per screenshot.
   - The previous screenshot file is deleted first, so that a failure of Edge does not go unnoticed.
   - The page injects into the iframe a style that turns every CSS transition off (`*{transition:none!important}`). Otherwise headless Edge keeps the highlight of the previous sheet tab after a click on another one.
   - The page waits about 800 ms after a tab change before clicking an item. Otherwise the click hits a tile of the previous tab.
5. **Store each screenshot as a palette PNG.** It is much smaller than the PNG that Edge writes, so the repository stays light. The 43 screenshots weigh about 28 MB as palette PNG. As Edge writes them, they would weigh much more.
   - Convert each file with the Node library `sharp`:
     ```js
     await sharp(file).png({ palette: true, quality: 90, effort: 10 }).toFile(output)
     ```
   - `sharp` is not a dependency of the project. Install it in a temporary folder outside the repository.
   - Look at the converted screenshot: the colours must stay those of the interface.
   - A lower quality changes colours, for example the red of the legend.
   - Look at the red of the legend in the stored file. When it has changed, store this screenshot again with `quality: 100`.
6. **Check and clean up**:
   - look at every screenshot before copying it into `doc/functional/images/user-guide/`;
   - the README shows them too, as a gallery of thumbnails: a new screenshot is added to its table, a removed one taken out of it;
   - stop the server with `--quit` and the same `--d2r.settings-file` as its launch. `--quit` finds the instance by its data folder, not by its port: without it, the command stops the user's own instance on the default data folder;
   - delete the copies, the `C:\Users\Public` folders included.

### The new-version banner

The banner of `new-version.png` shows only when GitHub publishes a release newer than the running version. The server gives the running version in its status. The front end asks GitHub for the latest release itself, with the function `latestRelease` of `frontend/src/updateCheck.ts`.

The screenshot needs two things:

1. **A server whose version has no `-beta`.** `latestRelease` sends its request only when the running version is made of numbers and dots. A beta version therefore asks nothing.
   - The server takes its version from `backend/Cargo.toml` when it is built.
   - Build it in a copy of the repository where that version has no `-beta` (`X.Y.0` instead of `X.Y.0-beta`).
   - Never change the version in the repository for this.
2. **An answer in place of GitHub.** The application sends its request to `https://api.github.com/repos/Eikoo33/D2RSaveManager/releases/latest`. The page `zz-shot.html` answers it itself. Its answer names a newer release with two fields:
   - `tag_name`, the version, made of numbers and dots (`1.9`);
   - `html_url`, the page of the release on GitHub.

## User guide as a PDF

`frontend/public/user-guide.pdf`, served at `/user-guide.pdf`, is the [user guide](../functional/user-guide.md) as an A4 PDF. Regenerate it, then commit it:

- **whenever `doc/functional/user-guide.md` or its screenshots change**;
- at a release, for the version on its title page.

```bash
export PATH="$(ls -d ~/.local/opt/node-v*/bin | tail -1):$PATH"
cd frontend && npm run user-guide:pdf
```

What the script `scripts/user-guide-pdf.mjs` does:

1. It turns the Markdown into HTML with `marked` (devDependency, MIT).
2. It embeds the screenshots (`images/user-guide/*.png`) as `data:` URIs.
3. It turns the relative links to other documents into GitHub links (`https://github.com/Eikoo33/D2RSaveManager/blob/main/doc/…`). The anchors of the guide stay internal.
4. It drops the "← Index" line.
5. It adds a title page (name and version of `package.json`) and a print stylesheet: A4, light background, images at the page width, no page break inside an image, a table or a code block.
6. It writes the HTML to a temporary folder of the OS, and deletes the folder afterwards.
7. It has headless Edge print the HTML to PDF (`--headless=new --disable-gpu --no-pdf-header-footer --print-to-pdf`), with its own temporary profile.

- From WSL, the paths given to Edge go through `wslpath -w`.
- Edge is looked for at `C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe` (`/mnt/c/…` from WSL). The `EDGE` variable gives another path.
- The script is a build tool outside `src/`: it is not covered by the Vitest coverage gate. Check the PDF by opening it: about 78 pages, 39 MB.

## Updating the game data after a D2R patch

Manual procedure: [doc/procedures/game-data-update.md](../procedures/game-data-update.md) (sources of the game tables, what a new item, stat or save format does today, steps).

## Links of the identifiers

`tools/doc_links.py` checks that every requirement identifier, every error code of the API and every key of `settings.json` cited in `README.md`, `llm.md` and `doc/` is a link to its definition. The rule is in [documentation.md](documentation.md#links-of-the-identifiers).

```bash
python3 tools/doc_links.py                # the check; exit code 0: no problem; 1: see the output; 2: a file could not be read
python3 tools/doc_links.py --fix          # adds the missing anchors and links, then lists what it cannot fix
python3 -m unittest discover tools        # the tests of the script
```

Run `--fix` after a change of the documentation that cites or adds a requirement, an error code or a setting key. A new error code first gets its anchor by hand in `api.md`. A new setting key gets its anchor by hand in `configuration.md`. `release.sh prepare` runs the check.

## Groma findings

`groma lint` reports functions of similar shape, and has no way to ignore a finding. `tools/groma_lint.py` runs it and shows only what is new:

```bash
export PATH="$(ls -d ~/.local/opt/node-v*/bin | tail -1):$PATH"   # groma needs Node.js
python3 tools/groma_lint.py               # exit code 0: nothing new, nothing stale; 1: see the output; 2: groma or the list could not be read
python3 -m unittest discover tools        # the tests of the script
```

- **Accepted findings**: `tools/groma-accepted.txt` holds them, one per line: `<file> <function> + <file> <function> | <reason>`. There is no line number, so that moving code inside a file changes nothing. Two functions that have the same name in the same file are written twice on their line.
- **A group that grows**: a new function that joins an accepted group shows the whole finding again.
- **Stale lines**: a function that Groma no longer reports (renamed, moved to another file, removed) makes its line stale. Remove or trim it.
- **A new finding**: read both functions. Share the code when it plays the same role, otherwise propose a line to the user. **A new line requires the user's approval.**
- **A scanner that fails** (a worktree without `frontend/node_modules`, for example) stops the script: its result would be incomplete.

## CI and release (GitHub Actions)

### `ci.yml`

`.github/workflows/ci.yml` runs on each push to `main` and on each pull request that targets `main`. It never runs on another branch: work branches are checked locally.

The push to `main` of a release commit (its message starts with `release:`) runs no job: the tag pushed with it starts `release.yml`, which calls `ci.yml` on the same commit.

| Job | Runner | When | What it does |
|---|---|---|---|
| front end | Ubuntu | always | `npm ci`, `npm run test:coverage`, then `npm run build` (Node 22) |
| `rust` | `windows-latest` | always | see below |
| `rust-mutants` | `windows-latest` | only with `mutations: true` (`if: inputs.mutations`) | a matrix of four mutation shares, run in parallel |
| `rust-mutants-check` | `windows-latest` | only with `mutations: true`, after the four shares | the check of the four shares |

- Without the input `mutations: true`: one Ubuntu job and one Windows job.
- With it: five more Windows jobs, the four mutation shares and their check.
- The input `mutations` is `false` when `release.yml` calls it: for now the full mutation run is disabled for releases.

- **`rust`**:
  1. installs the two toolchains read from `backend/rust-toolchain.toml` and `backend/rust-toolchain-coverage.toml`;
  2. installs cargo-llvm-cov and cargo-deny at the local versions (`taiki-e/install-action`);
  3. runs `cargo xtask verify --without-mutants`: layers of the modules of `d2r-app`, types of the tests, format, clippy, tests, coverage, licences. The layers gate is described in [testing.md](testing.md#step-1-layers-of-the-modules-of-d2r-app).
- **`rust-mutants`**, for each share k from 0 to 3:
  - `cargo xtask mutants --shard k/4` runs cargo-mutants on the files of `backend/.cargo/mutants.toml`, two mutants at a time, with a round-robin distribution (`--sharding round-robin`);
  - it writes its report to `backend/target/mutants-k/mutants.out/`;
  - each share publishes its `outcomes.json` (artefact `rust-mutants-k`) and, on failure, its whole report (`rust-mutants-report-k`).
- **`rust-mutants-check`** downloads the four `outcomes.json` and runs `cargo xtask mutants-check`: total of the mutants, and comparison of the survivors with the ledger. The four paths are written out in full: a missing artefact makes the check fail.

To run one share locally: `cargo.exe xtask mutants --shard 0/40`, then `cargo.exe xtask mutants-check target/mutants-0/mutants.out/outcomes.json`.

### `release.yml`

`.github/workflows/release.yml` runs on the push of a version tag. The tag is `X.Y`, or `X.Y.Z` for a patch release.

1. It checks the tag against `version` of `[workspace.package]` in `backend/Cargo.toml`.
2. It checks that the tagged commit is on the branch of the release. Otherwise the workflow stops.
   - A tag `X.Y` must be on `main`.
   - A tag `X.Y.Z` must be on the patch branch `X.Y.x`.
3. The `version` job refuses a tag without the release note `doc/versions/release-notes/<tag>.md` (new features and bug fixes), unless the release already exists.
4. It reruns the full CI: `ci.yml` called as `workflow_call`, with `mutations: false`. No full mutation run until further notice.
5. It builds the setup of the application and of its overlay on `windows-latest` with `installer/windows/build.sh`: Rust toolchain, `cargo-about` 0.9.3 through `taiki-e/install-action`, Node 22, Inno Setup.
6. It publishes the GitHub release, whose note is the file `doc/versions/release-notes/<tag>.md`.

The installer it builds: [windows-installer.md](../installation/windows-installer.md). How to test it by hand: [installer-manual-test.md](../procedures/installer-manual-test.md). The full procedure is in [release.md](release.md). `release.sh` runs its mechanical steps.

### SHA-256 repository

The git repository is in **SHA-256** (`git rev-parse --show-object-format`). `actions/checkout` cannot read it ("couldn't find remote ref <sha>"). Each job therefore fetches the code itself:

1. `git init --object-format=sha256`;
2. `git fetch --depth 1 origin <ref>`, with the workflow token;
3. `git checkout FETCH_HEAD`.

Do not put `actions/checkout` back.
