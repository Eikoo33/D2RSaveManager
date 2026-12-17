# CLAUDE.md

Instructions for Claude Code in this repository. A summary of the project for humans is in [README.md](README.md), the user guide in [doc/functional/user-guide.md](doc/functional/user-guide.md). Technical documentation is in [doc/](doc/), one file per topic, sorted by nature into `functional/`, `technical/`, `development/`, `installation/`, `procedures/` or `versions/`, and indexed by [llm.md](llm.md); `doc/archive/` holds archived documents (the migration plan and its requirements → tests mapping), no longer maintained nor referenced: never update them. Keeping them up to date is a mandatory rule (see below).

## Project

D2R Save Manager is a local save manager for Diablo II: Resurrected, for Windows.
- **Backend**: Rust, Cargo workspace in `backend/` (hexagonal architecture, edition 2024, `unsafe_code = forbid`). It reads `.d2s` and `.d2i` files in binary, describes items as the game does, indexes them in memory, archives characters, backs up the saves and exposes a REST API on `127.0.0.1:8080`. No database: settings and histories are JSON files in the data folder (see `doc/technical/storage.md`). Two executables: `d2r-server.exe` (console) and `d2r-save-manager.exe` (no console, launched at logon, notification-area icon).
- **Front end**: Vue 3.5, TypeScript and Vite 8. The backend serves the compiled front end; in development, Vite (port 5173) proxies `/api` to the backend.
- **Migration** to Rust: done (steps 0 to 9), version 1.0 is the first release of the Rust backend. The `migration-langage` branch was merged into `main` on 2026-12-10, then deleted; `main` is the default branch. The Java backend was removed on 2026-12-10 (user's request, after the exhaustive comparison gave identical answers); it remains on the `legacy` branch.
- **Clone**: `C:\dev\D2RSaveManager` (`/mnt/c/dev/D2RSaveManager` from WSL), where Rust is built with `cargo.exe`.
- **Languages**:
  - **code is written in English**: identifiers, file and test names, comments and rustdoc (user decision, 2026-12-08). The Rust in `backend/` is entirely in English, and any new code project follows this rule. Outside `frontend/`, every comment that is **added or modified** (`.github/` workflows, scripts, installers, configuration files) is written in English, even in a file still in French. The front end (`frontend/`) stays in French for consistency, for now;
  - **the documentation is in English** (user decision, 2026-12-09): `README.md`, `CLAUDE.md`, `llm.md`, `doc/` (folder and file names included, `openapi.yaml` included) and `backend/testdata/golden/README.md`. French text quoted as data stays as is (fr UI strings, French messages produced by the application, the default git message, game texts);
  - **commit messages are in English** (user decision, 2026-12-10; earlier commits stay in French);
  - remain in **French**: the user interface (i18n en / fr) and data folders (`donnees/`). Messages printed by `xtask` are in English (`GATES OK`). **Answer the user in French.**

## Commands

```bash
export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
./start.sh                                  # builds if needed, then the server on the REAL data, port 8080 (start.cmd from Windows); never for tests
cd backend && cargo.exe build --release -p d2r-server   # target/release/d2r-server.exe and d2r-save-manager.exe
cd backend && cargo.exe test --workspace        # Rust tests
cd backend && cargo.exe xtask verify            # Rust: fmt, clippy, tests, coverage, mutations, cargo deny: the authoritative check
cd backend && cargo.exe xtask verify --without-mutants  # the same without the mutations
cd backend && cargo.exe xtask measure --port <p> -- <server command>  # start-up, scans, memory of a server on a copy (never 8080)
cd backend && cargo.exe xtask compare --reference <url> --candidate <url> [--writes] [--exhaustive [--max-searches N]]  # responses of two servers compared (--writes: disposable copies only)
export PATH="$(ls -d ~/.local/opt/node-v*/bin | tail -1):$PATH"  # Node / npm are not on the default WSL PATH
cd frontend && npm run test:coverage         # Vitest + coverage gate (coverage-ledger.txt)
cd frontend && npm run build                 # vue-tsc --noEmit + vite build (this is the type check)
```

Details (running on a copy, `measure_scan`, WSL pitfalls): [doc/development/development.md](doc/development/development.md). `release.sh` runs the mechanical steps of a release (documentation checked, version bump, PDF, checks, commit, tag, confirmed push, workflow followed, next beta; see `doc/development/release.md`). `installer/windows/build.sh` builds the setup of the Rust binary (`installer/dist/`); never run the setup itself on the user's machine without their consent.

GitHub Actions: `.github/workflows/ci.yml` (on every push to `main` and every PR that targets `main`, never on another branch: front end `npm run test:coverage` + `npm run build` on Ubuntu, and `cargo xtask verify --without-mutants` on `windows-latest`; the full Rust mutation run, in four shards `cargo xtask mutants --shard k/4` gathered by `cargo xtask mutants-check`, only runs when `ci.yml` is called with `mutations: true`; `release.yml` passes `mutations: false` for now (user decision, 2026-12-10), so a release runs the CI without the full mutation run) and `release.yml` (on a tag push: the tag must match the version of `backend/Cargo.toml` and its commit must be on `main`, otherwise the workflow stops; builds the setup of the Rust binary and publishes the release, whose note is the file `doc/versions/release-notes/<tag>.md`). Pushing a tag therefore publishes a release. The repository uses SHA-256: `actions/checkout` does not work with it, so jobs do their own `git fetch` (see `doc/development/development.md`). `gh` is in `~/.local/opt/gh/bin` (logged in to the repository's account) to read runs.

## Mandatory rules

- **Strict TDD and delegation** (details: [doc/development/testing.md](doc/development/testing.md)):
  - all development follows red → green → refactor, in small increments. The floor is 100% line and branch coverage, and the gates of `cargo xtask verify` / `npm run test:coverage` must pass. Code that no test brings into existence has no reason to exist;
  - the main session is the **orchestrator**: it does not write feature code. It splits work into increments and delegates the code to `rust-developer` / `frontend-developer` (Opus, `.claude/agents/`), one increment at a time per agent; up to **7 agents in parallel** for all work (user decision, 2026-12-13, replacing the single developer by default of 2026-12-09): independent increments, each developer in its own git worktree created from the feature branch after a commit, merged back into the feature branch after the runner's green. Red, green and post-refactor checks are entrusted to `rust-test-runner` / `frontend-test-runner` (Haiku 5.5, `claude-haiku-5-5`, read-only): only their report allows moving on to the next increment. Every test run goes through them, including the full check before a release;
  - ask the user a question as soon as a decision is covered neither by `doc/` nor by the request;
  - dead code is never removed before the user has seen the numbered list of candidates (item, evidence, what goes with it) and approved it (user rule, 2026-12-12);
  - ledgers (`backend/quality/*.txt`, `frontend/coverage-ledger.txt`): exact sets, no thresholds. Never add a `DEBT` line to them (the Rust gate refuses it). A new line requires a defensible justification and the user's approval. Remove a line as soon as it is resolved (the gate requires it).
- **Never modify the real saves** (`C:\Users\*\Saved Games\Diablo II Resurrected`, `/mnt/c/Users/*/Saved Games/Diablo II Resurrected` from WSL). For testing, use a copy of the saves, a temporary `settings.json` (its folder is the data folder: histories, logs, lock), a port other than 8080, `--d2r.tray=false`, and, for save backups, a temporary backup folder outside the copy:
  ```bash
  cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
    --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
    --d2r.web-dir='C:/path/to/copy-of-dist/'
  ```
  Serve a **copy** of `frontend/dist/` (and run a copy of a built executable rather than `target/` itself when a rebuild may happen), so that a rebuild does not disturb the process.
- **Only kill processes you started.** Note their PIDs; the user may have the application open on 8080/5173. `--quit` finds the instance to stop by its **data folder**, not by its port: stopping a test server always passes the same `--d2r.settings-file` as its launch; a `--quit` without it stops the user's own instance (incident of 2026-12-17).
- **Update the documentation at the end of every task, without waiting to be asked**, as soon as the change makes it incomplete or wrong. Reread the relevant passages and fix them in the same task:
  - `README.md`: a **summary** of the project (user decision, 2026-12-13): what it does in a few bullets, a gallery of the user guide screenshots (an HTML table of thumbnails, three per row, each a link to the full image, user request 2026-12-15), installation, getting started and limitations in a few lines each, development in one paragraph, links to `doc/`, the sources and licences, and the last three versions of the history, each one the text of its release note (`doc/versions/release-notes/X.Y.md`), updated at each release. The detail goes into `doc/`, never into the README;
  - `doc/functional/user-guide.md`: user guide (visible features, installation, getting started, usage, settings and variables, troubleshooting, limitations), with its screenshots in `doc/functional/images/user-guide/` (reference saves, English interface, neutral paths; retaken when the screen they show changes, procedure in `development.md`); whenever the guide or its screenshots change, and at each release (version on its title page), regenerate its PDF `frontend/public/user-guide.pdf` with `npm run user-guide:pdf` (served by the "?" button of the header) and commit it;
  - `doc/`: the file of the topic touched, according to the [llm.md](llm.md) index (a new document goes into the subfolder of its nature, and relative links start from that subfolder):
    - `api.md` and `openapi.yaml` for a route, a parameter or an error code (the contract is validated against the golden files: a new route or field requires up-to-date golden files and contract, see `backend/testdata/golden/README.md`);
    - `data-model.md` and `openapi.yaml` for a DTO or a field;
    - `storage.md` for a file of the data folder (settings, histories, logs) or its format;
    - `business-rules.md` for a business rule. It holds **every rule about item handling** (user rule, 2026-12-12): the rules of the item move and the rules taken from the game data or deduced from the game, each with its source (table and column, or "deduced from the game"); every feature that adds, changes or relies on such a rule updates it in the same task, with `functional-specification.md` for the user-visible ones;
    - `frontend.md` for a view, a component or i18n;
    - `ui-design.md` for a visual or interaction choice of the interface (colour and its meaning, outline, button, layout, pattern);
    - `configuration.md` for a property, a variable or a setting;
    - `architecture.md` for a crate, a module, a file or the scan cycle;
    - `development.md` for building or testing;
    - `windows-installer.md` for the executables, the launch at logon and the installer;
    - `testing.md` for every task that creates, modifies or deletes tests, once the task is finished and validated by the runner (never an "in progress" state): "Current state" table (tests, files removed from the ledgers, simplifications), resolution order, testing conventions;
    - `functional-specification.md` for user-visible behaviour that is added, modified or removed (`EF-` / `RG-` / `ENF-` requirement to create or fix, without renumbering the others). Other documents cite these identifiers in parentheses (`RG-ARC-02`) next to the passage that details them: keep these references correct;
    - `doc/procedures/<procedure>.md`: one file per **manual procedure** (user decision, 2026-12-15: e.g. `game-data-update.md`, what to do by hand after a D2R patch); a new manual procedure gets its own file there, indexed in `llm.md`, and the document of its topic only links to it;
    - the **Backlog board** (`backlog/`, Backlog.md; it replaced `doc/functional/roadmap.md`, the working files `doc/functional/roadmap/<feature>.md` and `doc/technical/refactoring-backlog.md` on 2026-12-16, user decision), always through the `backlog` CLI, never by editing its files: one task per idea the user keeps, with a type (`feature`, `enhancement`, `bug`, `chore`, `docs`, `spike`, `task`, and the project's `refactor` and `game-check`) and domain labels (`backend`, `frontend`, `installer`, `docs`, `game-data`), set in `backlog/config.yml` (user decision, 2026-12-16), with its acceptance criteria (`--ac`, one testable line each) and its Definition of Done (the project's defaults, `definition_of_done` of `backlog/config.yml`, plus `--dod` items of its own when needed), checked at the end of the task (user decision, 2026-12-16, for the tasks created from that day), in the milestone of the release it is meant for (one milestone per release, `X.Y`); a feature in progress keeps its goal in the description, its increments and their state in the Implementation Plan and its decisions in the Implementation Notes, updated after each validated increment, always as detailed tables (user rule, 2026-12-17): the plan has an increments table (wave, #, agent, content, commits work / merge, runner result, state), the notes a decisions table (date, decision, by: user, orchestrator, or developer accepted by the user) and, when useful, tables of changed behaviour and of checks; when it is merged into `main`, its rules move to the documents of their category, the task goes to Done with a Final Summary giving the merge commit and the release it ships in; documents cite a task by its ID (`Backlog task TASK-14`); `backlog/` is committed in its own `docs:` commit, holding only `backlog/` (user decision, 2026-12-16); when the user says "nouvelle tâche" (new task), unless they say otherwise, the task is created in the Backlog of `main`, even while a feature branch is checked out: through a git worktree on `main`, with its own `docs:` commit on `main`, pushed only on request (user rule, 2026-12-17);
  - `release.sh` (and its section of `doc/development/release.md`) when the release procedure changes (user rule, 2026-12-15): a step of `release.md`, `release.yml` or `ci.yml` (inputs, tag, note), a file that carries the version, the format of the README title and history, of the version history or of the release notes, the check commands, the tools it calls (`gh`, `cargo.exe`, Node.js); conversely, a change of `release.sh` updates `release.md`. Its guard stops a release when a tracked file carries the beta version without being updated by it;
  - `llm.md` when a file of `doc/` is added, renamed or changes topic;
  - `CLAUDE.md` when a convention, a pitfall or a command changes.

- **Every choice goes into the documentation of its category** (user rule, 2026-12-10): as soon as a functional, design or technical choice is made (an answer of the user, or a choice of the orchestrator or of a developer), the documents of its category are updated in the same task: functional choice → `functional-specification.md` / `business-rules.md`; API → `api.md`, `data-model.md`, `openapi.yaml`; storage or settings → `storage.md`, `configuration.md`; architecture or code organisation → `architecture.md`; build, tests or tooling → `development.md`, `testing.md`; working rule → `CLAUDE.md`. A choice that is not implemented yet is recorded where it will apply as soon as it is implemented, and meanwhile in a Backlog task (code: type `refactor`).

  If nothing needs updating, check it anyway. In the report, list the documents modified.
- **Commit messages** (in English, since 2026-12-10): type header followed by ":" (`feat:`, `fix:`, `update:`, `add:`, `docs:`, `ci:`, `test:`, `refactor:`, `release:`) then the description; in the body, one bullet per element of the commit (interface, fixes, CI / installers, tests, documents modified).
- **One branch per feature** (user rule, 2026-12-11, since release 1.0): every new feature is developed on its own branch `feature/<short-name>` (kebab-case, in English), created from `main`. Increments are committed on that branch. When the user says the feature is finished, first update the user guide on the branch when the feature changes what the user sees (`doc/functional/user-guide.md`, its screenshots retaken, its PDF regenerated; user rule, 2026-12-15), then merge it into `main` (`git merge --no-ff`), after the final green of the runners on the merged result, then push `main` (the merge and the commit that sets its Backlog task to Done; user rule, 2026-12-13: always pushed before the deletion, so that the merged work is on GitHub before the branch disappears), then delete the branch everywhere (user rule, 2026-12-13): locally, on GitHub if it was pushed (`git push git@github.com:Eikoo33/D2RSaveManager.git --delete <branch>`, no other push request needed for this deletion), and the worktree branches merged into it. Outside this merge, the push of `main` still needs an explicit request.
- **CI and releases only on `main`** (user rule, 2026-12-10): no CI workflow runs on a branch other than `main` (`ci.yml` triggers on pushes to `main` and PRs targeting `main` only; never add another branch to its triggers), and a release is always made from `main`: the tagged commit must be on `main` (checked by `release.yml`). Work branches (worktree branches) are checked locally by the runners.
- **Release** (request "release X.Y"), always from `main`, in this order (details, version files and failure handling: [doc/development/release.md](doc/development/release.md)); the mechanical steps go through `release.sh` (`prepare --skip-checks`, runners, `publish --skip-checks --yes` on the explicit push request, `beta --no-commit`, runners, commit), with `RELEASE_TRAILER` set to the attribution line:
  1. check and update `README.md`, `doc/`, `llm.md` and `CLAUDE.md`:
     - README title at the new version;
     - version history entry, summarizing every commit since the previous tag: added at the top of `doc/versions/version-history.md` (full history); the README gets the release note of the version at the top of its history, which only keeps the last three versions;
     - release note `doc/versions/release-notes/X.Y.md` (named after the tag): the new features then the bug fixes, in the words of a user; it becomes the note of the GitHub release, and `release.yml` refuses to create a release without it (user decision, 2026-12-11);
     - every task of the Backlog milestone `X.Y` is Done (`release.sh` refuses otherwise and lists them; a task not delivered moves to the next milestone on the user's decision); the milestone is never archived (an archived milestone disappears from `backlog browser`) and `release.sh beta` creates the next one;
  2. only finished tasks (final green confirmed by the runner) go into the release. Work in progress stays out and is reported to the user;
  3. version bumped everywhere: `version` of `[workspace.package]` in `backend/Cargo.toml` (`0.17` ↔ `0.17.0`; the tag must match it), `frontend/package.json` and `package-lock.json`, `info.version` of `doc/technical/openapi.yaml` (and of its copy `backend/testdata/openapi.yaml`, identical: check with `cmp`), and the version of the installer;
  4. full check entrusted to the runners (`cargo xtask verify --without-mutants` for now: the full mutation run is disabled for releases until further notice, user decisions of 2026-12-10 and 2026-12-15; then `npm run test:coverage` and `npm run build`). Their green report is mandatory: never run these tests yourself;
  5. on `main`: commit `release: D2R Save Manager vX.Y`, tag `X.Y`, push of `main` and of the tag. Pushing a tag publishes the release: only do it on an explicit request;
  6. follow the `release.yml` workflow with `gh`;
  7. once the push is done, the next beta version (user rule, 2026-12-13): `X.(Y+1).0-beta` everywhere the version goes (step 3; README title, history, release notes and PDF unchanged), or `(X+1).0.0-beta` if the release request asked to move to the next major version afterwards; runners green, commit `update: version X.(Y+1)-beta` on `main` (pushed only on request); then report with the release link, the beta version and the documents modified.
- **Commit without being asked, push only on request** (user decision, 2026-12-09): commit after each validated increment and after each task the user asks for; push only when the user explicitly says so, each time (a past push request does not cover later ones); exception: the merge of a feature branch, whose `main` is pushed before the branch is deleted (see "One branch per feature"). A commit always starts by checking `README.md`, `doc/`, `llm.md` and `CLAUDE.md`, updating them if needed. It then contains only finished tasks (final green confirmed by the runner); work in progress stays out. Pushing goes through SSH: `git push git@github.com:Eikoo33/D2RSaveManager.git <branch> <tag>`, because HTTPS has no credentials. After a push, never wait for nor check the end of the CI run (user rule, 2026-12-11): report the push and stop; look at a run only when the user asks. Versions are tagged `0.1`, `0.2`, `0.3`… (the old `1.x` tags were renamed to `0.x`, `1.0` deleted) and the README title carries the version.

## Architecture (landmarks)

Details: [doc/technical/architecture.md](doc/technical/architecture.md).
- `backend/crates/d2r-save`: save format without I/O (`read_d2s` v97–v105, `read_d2i`, items, Huffman); a full writer is designed but not implemented: the item move only grafts item bytes (`item_position`, `graft`, `stash_graft`).
- `backend/crates/d2r-core`: pure domain: game tables, `describe/` (a parsed item becomes a `DescribedItem`: name, properties, set, unique, inventory size… in a given language), search, labels, `translations` (the backend texts, one embedded JSON file per language: `translations/en.json`, `fr.json`), `text` (UTF-16 lengths).
- `backend/crates/d2r-app`: use cases and ports (traits), one folder per domain (`scan/`, `backup/`, `history/`, `settings/`, `time/`): scan (`SaveLibrary`, immutable snapshot, in-memory parse cache), reads (`models.rs` + `models/` hold the API DTOs, one file per domain, search index, grouping of copies), archive, backup, git sync, settings; `testing` module (hand-written fakes of the ports and `log_capture`), exposed to the tests of the other crates by the `testing` feature.
- `backend/crates/d2r-infra`: outbound adapters (file system, JSON settings and histories, git process, D2R process detection through `sysinfo`, clock, rolling log file).
- `backend/crates/d2r-http`: `/api/*` routes (axum). Application errors are returned as `{ code, message, timestamp }`; so are an unknown route (`ROUTE_NOT_FOUND`, 404), a method not allowed (`METHOD_NOT_ALLOWED`, 405, `Allow` header), a refused body (`MALFORMED_BODY`, 400, the detail being serde_json's English text; `UNSUPPORTED_MEDIA_TYPE`, 415, `Accept` header; `PAYLOAD_TOO_LARGE`, 413, over 2 MB) and a missing required parameter (`MISSING_PARAMETER`, 400, naming the parameter): a single error format (see `doc/technical/api.md`).
- `backend/crates/d2r-server`: configuration, assembly, timers, single instance, tray icon, the two executables. `d2r-replay`: replay (or, in update mode, rewriting) of the API golden files. `xtask`: gates and measurement tools.
- `frontend/src/`:
  - `api.ts`: types and REST client;
  - `store.ts`: status, revision, `openOwner` navigation, `isMule`;
  - `i18n.ts`: `LANGUAGES` (single list of the languages, `Lang` type), `t()` / `tItem()`, formats; `locales/<code>.ts`: one file per language (name, locale, dictionary, search examples, size units), `en.ts` defines the keys;
  - `components/`: the views.

## Conventions and pitfalls

- **i18n**: every key must exist in every language: `locales/en.ts` defines the keys, the other `locales/<code>.ts` type their dictionary `Record<Key, string>` (otherwise vue-tsc fails), checked again by the parity test of `i18n.test.ts`. Use `t('key', { param })`. The languages are listed only in `LANGUAGES` (`i18n.ts`): never write `'fr' | 'en'`, use `Lang`. Adding a language: a `locales/<code>.ts` file and one entry in `LANGUAGES` (see `doc/technical/frontend.md`); the backend also needs its `translations/<code>.json` and the game tables only hold `enUS` / `frFR`.
- **Backend texts**: every text the backend writes for the user goes into `backend/crates/d2r-core/translations/en.json` **and** `fr.json` (same keys, same `{parameters}`, keys sorted, each key used as a literal in `crates/*/src`: tests of `d2r_core::translations` check all four), looked up with `translations::text` / `text_with`; never a French / English pair in the code. Logs and game texts excepted.
- **Two languages**:
  - `language` (interface): site texts (`t()`, `lang`), locations, tabs, classes, errors;
  - `itemLanguage` (items): everything the describer produces, the searched text (`itemLang` on the front end) and the labels of an item's card (`ItemTooltip`: `tItem()` instead of `t()`), and the Skills tab of a character (skill and tree names, sources).
  In the backend, the language is always an argument (`Languages { ui, items }` of the scan): `ui` labels and `items` describes; do not mix them up.
- **Item positions** (`ItemRecord.x/y`):
  - for an equipped item (`location: 'equipped'`), `x` is the slot number: 1 head, 2 neck, 3 torso, 4 right hand, 5 left hand, 6 and 7 rings, 8 belt, 9 feet, 10 gloves, 11 and 12 secondary weapons;
  - elsewhere, `x/y` are the column and row in the grid: inventory 10×4, personal stash 10×10, cube 3×4.
- **Hidden items** (miscellaneous items: potions, tomes, scrolls, keys, quivers, throwing potions, ears, real quest items; `ItemBase.misc_item` of `d2r-core`, `RG-OBJ-01`): while the setting `showMiscItems` is false (default), they are never listed, searched nor counted (potions and throwing potions are never exported, whatever the setting). Their occupied cells are returned separately (`hiddenCells` of `CharacterDetail` and `StashDetail`), and the hidden items of the grids, the equipment and the shared stash tabs as full records in `hiddenItems`, for the layouts only (selectable, movable by their `id` like any item, never to a shared stash nor into the buffer while hidden: `HIDDEN_ITEM_TO_SHARED_STASH`, `HIDDEN_ITEM_NOT_BUFFERABLE`); those of the belt and of the materials tab are not served. The setting is an input of the scan (`scan::MiscItems`, in the fingerprint).
- **Mules**: a name matching `muleRegex` (setting, case-insensitive, `^(Mule|Toto)` by default; `regex` crate, so no lookaround or back-reference). On the front end, use `isMule(name)` / `muleRegex()` from `store.ts`.
- **Result grouping keys**: `unique:<id>`, `set:<id>`, `runeword:<name>`, `item:<id>`.
- **Icons**:
  - status icons: one more rule in `itemBadges.ts`;
  - type icons: `itemTypeIcons.ts` (real images: `assets/items/<code>.png` for runes, gems and materials, `assets/bases/` + `index.json` for weapons, armour and misc items, `assets/charms/` and `assets/jewelry/` for charms, rings, amulets and jewels (variant `DescribedItem.graphic`, `VARIANTS` list of `itemIcons.ts`, own image of uniques by `uniqueId` in `index.json`), `assets/uniques/` for the own image of uniques and set items (`uniqueId` / `setItemId`, only those whose `invfile` is filled in the game); otherwise a pictogram per category).
- **`settings.json`** (`d2r-infra` `JsonSettingsStore`): one key per line, non-ASCII escaped (like Jackson's `ESCAPE_NON_ASCII`), `\r\n` line endings. The installer reads it back line by line to keep the keys it does not set (backup settings): do not change this format, and add a key set by an installer to its list (`IsSetupKey` of the `.iss`).
- **Entered paths** are used as typed (trimmed by `str::trim`: Unicode whitespace, no-break spaces included; control characters kept): the backend is Windows only, there is no WSL path conversion.
- **Git of the saves** (`d2r-app` `backup::git_sync`, `d2r-infra` `git_process`): a copy of the real saves contains their `.git`, whose `origin` is the user's real GitHub repository. **Never run a commit / push on a copy that still has this remote**: clone it from a local bare repository (`git clone --bare <copy> <tmp>/remote.git && git clone <tmp>/remote.git <tmp>/saves`) and check `git remote -v`.
- **Save backups** (`backup`): the backup folder must never be inside the saves folder (the scan would see archive folders there); the backup deletes nothing; hidden folders (the real saves folder contains a `.git`) are ignored.
- **Tests**:
  - Rust: hand-written fakes of the ports (no mocking library), files in a temporary folder, never a file outside `backend/` (cargo-mutants tests in a copy of `backend/` alone): reference saves in `backend/testdata/saves/`, golden files in `backend/testdata/golden/`, contract in `backend/testdata/openapi.yaml`;
  - reference saves (copies of real saves, versioned with the user's approval): do not modify them, alter an in-memory copy;
  - golden files (`backend/testdata/golden/`, owned by the Rust): an unexpected difference is a bug. After an intended change of the output, regenerate them with `D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast` (run it twice if a read-only test failed before its writer), review `git diff testdata/golden` line by line and commit it with the change, together with `openapi.yaml`; a key added to a golden JSON written by a test goes in its alphabetical place (`cargo test --workspace` turns serde_json's `preserve_order` on, cargo-mutants does not); `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` stay identical (check with `cmp`; see `backend/testdata/golden/README.md`);
  - front end: Vitest (`happy-dom`), files `src/**/<module>.test.ts`, API mocked with `vi.spyOn(api, …)`. Test files are also checked by `vue-tsc`. Under Vitest, an absolute URL in a template (`<img src="/favicon.svg">`) becomes an import, inlined as `data:`: compare it to `import x from '/favicon.svg'`, not to the string.
- **Error text**: global class `.error-text` (`var(--error)`, in `style.css`), no local red; `--red` is for borders and the game's red.
- **Buttons**: a text button is framed (`button` style of `style.css`, `small` if compact); `ghost` is reserved for icon-only buttons (✎, 🗑, ✕, ⟳, ⚙, weapons I/II). Exception (user decision, 2026-12-11): the buffer toggle (`BufferToggle`) is an icon-only button that is framed. Exception (user request, 2026-12-15): an item name that opens the item (sources of the Skills column) is a `button.link` (global style of `style.css`: no frame, gold and underlined on hover / focus).
- **Vue templates**: whitespace condensing removes the space between two inline elements on separate lines. Put `{{ ' ' }}` where a space is needed.
- **Windows installer** (see `doc/installation/windows-installer.md`):
  - in the `.iss`, a `{ … }` comment ends at the first closing brace; use `//`;
  - in the `[Code]` of the `.iss`, a line that starts with `[` (a wrapped argument list) is read as a section header ("Invalid section tag"): never begin a continuation line with `[`;
  - in a command line of the `.iss`, a `\` just before a closing quote escapes it: write folder arguments with `/`;
  - the icon exists twice (`installer/windows/` and `backend/crates/d2r-server/icons/`): regenerate both with `installer/windows/make_icon.py`, `build.sh` refuses different copies;
  - do not run the setup on the user's machine without their consent: it installs the real application, launched at logon, on port 8080 by default;
  - from WSL, `curl` cannot reach Windows' `127.0.0.1`: use `/mnt/c/Windows/System32/curl.exe`.
- **Rust from WSL** (`cargo.exe`, see `doc/development/development.md`):
  - Ctrl+C typed in a WSL terminal does not stop a Windows process cleanly (ignored or killed outright, depending on the terminal): `start.sh` runs the server under `setsid` and stops it with `--quit` on Ctrl+C;
  - a WSL variable only reaches the Windows process through `WSLENV`; a path passed as an argument goes through `wslpath -w`;
  - a Windows tool installed after WSL started (Git for Windows, which `cargo deny` and the golden replay need) is not in the forwarded PATH until WSL restarts: pass `env PATH="<only /mnt/c/… folders, Git included>" WSLENV="PATH/l:$WSLENV" cargo.exe …`; this PATH must also hold `Windows/System32/WindowsPowerShell/v1.0`, otherwise the `measure::system` tests of `xtask` fail (`powershell: cannot be launched`);
  - if `cargo deny` still cannot find `git` with this PATH, run `cargo.exe xtask verify` through `cmd.exe /c` with a Windows-only `set PATH=` (`.cargo\bin`, `Program Files\Git\cmd`, `System32`, `Windows`);
  - cargo-mutants outside `xtask verify`: `-f <file>` does not filter in this workspace (it keeps the whole crate): use `--re '<path>'` and check the count with `--list` first; never `--in-place`, and `--output` to a Windows temporary folder outside the repository (`%TEMP%`, e.g. `C:\Users\Alexandre\AppData\Local\Temp\…`): a WSL folder (`\\wsl.localhost\…`) blocks cargo-mutants on its `lock.json`; with `--in-diff`, the patch must be relative to `backend/` (`git diff --relative` from `backend/`, `git add -N` for a new file), otherwise cargo-mutants answers `No mutants to filter` and checks nothing: check the count with `--list`;
  - lints of the workspace (`backend/Cargo.toml`): `unreachable_pub` (write `pub(crate)` for what does not leave the crate) and `clippy::cast_possible_truncation` (no truncating `as`; bits of a save are read with `read_bits_u8::<N>` / `read_bits_u16::<N>`); in a git worktree, `cargo clippy --fix` needs `--allow-no-vcs`;
  - the backend is **Windows only** (user decision, 2026-12-09): no `cfg(not(windows))` fallback and no WSL path handling; `unsafe_code` stays `forbid` (the D2R process detection goes through the `sysinfo` crate); log messages are in English;
  - `winit` allows only one event loop per process: a test that runs a real loop (`tray_loop`, the real icon of `tests/notification_area.rs`) is alone in its process or test file; tests that start the backend pass `D2R_TRAY=false` (or a fake `show`), so that no icon stays in the user's notification area;
  - coverage of a generic function: the summary read by the gate keeps its best instantiation, not the union of them: one instantiation must run every path (`tray_loop` tests all go through `show_with::<_, WithWindowEvent<_>>`);
  - a Rust `main` returns an `ExitCode` (`std::process::exit` loses coverage data under Windows);
  - `\n` line endings in `backend/` (`rustfmt.toml`, `backend/.gitattributes`), except game data (`crates/*/donnees/**`) and test files (`testdata/**`), as `-text`;
  - game data: `backend/crates/d2r-save/donnees/` and `backend/crates/d2r-core/donnees/`, embedded in the binary;
  - dependencies: licences allowed by `backend/deny.toml`, all permissive and compatible with Apache-2.0 (and with AGPL-3.0): `MIT`, `Apache-2.0`, then `Unicode-3.0`, `Zlib` and `BSD-3-Clause` (allowed by the user on 2026-12-09). A duplicate crate version that cannot be avoided goes into `skip` of `deny.toml`, with its reason (`syn@2`, through `sysinfo`). Any other licence is the user's decision; their texts ship with the installer (notice generated by `cargo about` from `backend/about.toml`, whose `accepted` list must stay identical to the `allow` list of `deny.toml`). Procedural-macro crates (`thiserror`, `serde` `derive`) are allowed; errors already written by hand stay as they are.
- **Shell scripts**:
  - never write a script containing a heredoc inside a heredoc with the same delimiter: the first `EOF` closes the outer heredoc and bash runs the rest; go through a file written with Write;
- **Visual check**: a temporary page `frontend/public/zz-shot.html` shows the application in an iframe and clicks through the interface, then headless Edge takes the screenshot (`--headless=new --screenshot=… --virtual-time-budget=…`). Delete this page afterwards. CSS transitions stay frozen in headless mode. Pitfalls:
  - Vite refuses a second server on the project if the user has their own running (`Found another Vite dev process`): do not work around it, have the test backend serve a copy of the built front end (`--d2r.web-dir=<copy of dist>/`, the `zz-shot.html` page included);
  - delete the old screenshot before taking a new one, otherwise an Edge failure goes unnoticed.

<!-- groma:start -->
## Groma

This project uses Groma. Before you scan, inspect, or curate architecture, or change files for a Backlog task, run `groma agent-instructions` and read the guide it names for that job. When it reports a first scan, ask the user whether they want you to curate the architecture. Do not edit Groma-owned architecture files directly.
<!-- groma:end -->

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->
<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**At the beginning of each conversation in this project, run `backlog instructions overview` before answering or taking action. Re-read it only if you have not read it yet in the current conversation.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Before task lifecycle actions, read the matching detailed guide:
- `backlog instructions task-creation` before creating or splitting tasks
- `backlog instructions task-execution` before planning, changing status or assignee, adding a plan or implementation notes, or implementing task work
- `backlog instructions task-finalization` before checking acceptance criteria, writing final summaries, or moving tasks to terminal statuses

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->
