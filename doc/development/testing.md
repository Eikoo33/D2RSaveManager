# Test strategy

[← Index](../../llm.md)

How we test, what blocks a change, and who does what. The build commands are in [development.md](development.md).

## Principles

1. **Strict TDD**: all development follows red → green → refactor, in small increments. First write a failing test, then the minimal code that makes it pass, then clean up. Code that no test brings into existence has no reason to exist: an unreachable defensive branch is deleted, not covered.
2. **100% coverage is a floor**: lines **and** branches, file by file (Rust and front end). Coverage only says that every line ran, not that a test would have noticed a change.
3. **Mutations ask the second question**: on the backend, `cargo-mutants` modifies the code (inverted condition, removed call, changed return value) and checks that a test fails. A mutant that survives is a behaviour that no test pins: removing the invalidation of the snapshot after an archiving, for example, would leave the character shown in its old place.
4. **Exact sets, no threshold**: no gate has a percentage that could be lowered. Each one compares a report to a versioned ledger, line by line, in both directions. A new gap fails; so does a ledger line that has become unnecessary, so that it gets removed. A "the score dropped a little" therefore cannot go unnoticed, and the ledger can only shrink.
5. **Determinism**: the gates depend neither on real saves nor on the network. The measurement on real saves (`measure_scan`, ignored by default) is run separately, on a copy, and does not count towards the gates. A Rust test never reads a file outside `backend/` (cargo-mutants tests a copy of `backend/` alone).

## The gates

| Side | Command | What must pass |
| --- | --- | --- |
| Rust backend | `cd backend && cargo xtask verify` (on Windows, see [development.md](development.md)) | `cargo fmt --check`, `clippy -D warnings`, tests, coverage (`cargo llvm-cov --branch`), mutations (`cargo-mutants`), `cargo deny`, with the `backend/quality/` ledgers |
| Front | `cd frontend && npm run test:coverage && npm run build` | Vitest tests, `scripts/coverage-gate.mjs`, types (`vue-tsc --noEmit`), build |

A step is only finished if these commands pass. The builds (`cargo build`, installers) do not run these gates. `npm run test:coverage` takes a few seconds; the full `cargo xtask verify` takes several minutes, mostly for the mutations.

### Front: coverage (Vitest)

- Vitest 5 runs in `happy-dom`, with `@vue/test-utils` for components. V8 coverage covers **all** the `src/**/*.{ts,vue}` files, even those that no test imports.
- `scripts/coverage-gate.mjs` reads `coverage/coverage-summary.json` and applies the same exact-set rule with `frontend/coverage-ledger.txt`.
- There is no mutation testing on the front yet. Adding Stryker is a decision to be made (see "Decisions").

### Rust backend: `cargo xtask verify`

The gate tool is the `backend/xtask` crate, tested like the rest (100% of lines and branches, mutations). `cargo xtask verify` runs, in order:
1. `cargo fmt --all --check`, 2. `cargo clippy --workspace --all-targets -- -D warnings`, 3. `cargo test --workspace`: a failure stops the verification;
4. **coverage**: `cargo +<nightly> llvm-cov --branch --workspace --json --summary-only`, with the pinned nightly of `backend/rust-toolchain-coverage.toml` (branch measurement only exists on nightly; everything else uses the stable toolchain of `backend/rust-toolchain.toml`). Every file must have 0 missed lines and 0 missed branches, unless it is listed in `backend/quality/coverage-ledger.txt` (key: path relative to `backend/`, `xtask/src/ledger.rs`). A binary launched by an integration test (`env!("CARGO_BIN_EXE_…")`) is measured: that is how the `main` functions are covered. A `main` returns an `ExitCode`: `std::process::exit` prevents the coverage data from being written on Windows. Pitfall: a function compiled twice (unit tests and executable) is reported by the JSON summary of llvm-cov with its best copy, not their union;
5. **mutations**: `cargo mutants --workspace --jobs 2 --output target` (two mutants at a time, built with the `mutants` profile of `backend/Cargo.toml`: the `test` profile without debug information, 14 to 20 % faster to build, same verdicts; `profile = "mutants"` in `backend/.cargo/mutants.toml`, so every cargo-mutants run uses it), over the scope of `backend/.cargo/mutants.toml`: every crate of the workspace (`d2r-save`, `d2r-core`, `d2r-app`, `d2r-infra`, `d2r-http`, `d2r-server`, `d2r-replay`) and `xtask`, except `xtask/src/main.rs` and the fakes of the ports of `d2r-app/src/testing/` (`log_capture.rs` stays in the scope). The missed (`MissedMutant`) and timed-out (`Timeout`) mutants are compared to `backend/quality/mutants-survivors.txt` (key: `<file>: <cargo-mutants description>`, without line or column). Unviable mutants (that do not compile) are ignored. The exit code of cargo-mutants does not count, only its `outcomes.json` report;
6. `cargo deny check` (`backend/deny.toml`, Windows target only): allowed licences (`MIT`, `Apache-2.0`, `Unicode-3.0`, `Zlib` and `BSD-3-Clause`; a new licence is a decision; an unavoidable duplicate version goes into `skip` with its reason), RustSec security advisories (`git` is needed in the Windows PATH), sources limited to crates.io.

The gaps of steps 4 and 5 (and a missing or unreadable ledger) do not stop the run: you see everything at once. The output, in English, ends with `GATES OK` (code 0) or `<n> gap(s)` (code 1).

`cargo xtask verify --without-mutants` runs the same gates except step 5. **Per increment** (decision of 2026-12-09, so as not to rerun all the mutants every time): `verify --without-mutants`, then only the mutations of the changed lines (`git diff HEAD --relative=backend` and `cargo mutants --in-diff`, new files marked with `git add -N`); the full mutation run is done by the CI shards only when `ci.yml` is called with `mutations: true` (about 40 min per shard on the Windows runners of a private repository, user decision of 2026-12-09). **Until further notice no full mutation run is enabled, not even for a release** (user decisions of 2026-12-10 and 2026-12-15): `release.yml` calls `ci.yml` with `mutations: false`, so a push and a release only run `verify --without-mutants` in the CI, and the mutations of each increment's diff are the only mutation check. The CI splits the mutations into shards (see [development.md](development.md)):
- **a shard** (`cargo xtask mutants --shard k/n`, report in `target/mutants-k/mutants.out/`) fails if a missed or timed-out mutant is not in `quality/mutants-survivors.txt`, if its report is missing or if the baseline fails. It does not report stale ledger lines, because it only sees part of the mutants;
- **`cargo xtask mutants-check <outcomes.json>...`** adds up the reports of all the shards and prints `mutants: X caught, Y unviable, Z missed` (`missed` also counts the timeouts). It then compares the exact set of survivors to the ledger: a missing survivor or a stale line fails the gate. An unreadable report stops the verification.

Tests: `xtask/src/shards.rs` (fake `Runner` and `Workspace` from `fakes.rs`); the counting is tested in `xtask/src/mutations.rs`.

## The ledgers

Common format: one line per exception, `key | justification`. Blank lines and `#…` are ignored.

| Ledger | Key |
| --- | --- |
| `frontend/coverage-ledger.txt` | path from `frontend/` (`src/components/ItemGrid.vue`) |
| `backend/quality/coverage-ledger.txt` | path from `backend/` (`xtask/src/main.rs`) |
| `backend/quality/mutants-survivors.txt` | `<file>: <description>` (`xtask/src/ledger.rs: replace > with >= in compare`); the key is what precedes the **last** ` \| `, because a description may contain one |

All three ledgers are empty today. The Rust ledgers started empty (step 1 of the migration) and have never had a `DEBT` line: `xtask` refuses it.

A justification that starts with **`DEBT`** marked code written before this strategy; none is left. Rules:

- a `DEBT` line is **never** added;
- a new line requires a real justification, and the user's agreement;
- a line is removed as soon as it is resolved: the gate requires it.

### Current state

| Side | Tests | Coverage (lines and branches) | Ledgers |
| --- | --- | --- | --- |
| Front end | 1456, in 82 files | 100% | empty |
| Rust backend | 2451 passed, 1 ignored (`measure_scan`, run by hand on a copy of the saves) | 100% | empty (coverage and mutations) |

This table gives the last figures validated by the runners, and nothing else: whoever adds or removes tests replaces the figures. What each change tested, and why, is in the git history (`git log -- doc/development/testing.md` also gives the dated journal kept here until 2026-12-17) and in the notes of its Backlog task.

## Test levels

| Level | Where | Role |
| --- | --- | --- |
| Rust unit | `#[cfg(test)] mod tests` in each module of `backend/crates/*/src/` and `backend/xtask/src/` | pure logic and use cases with hand-written fakes of the ports; adapters on real files in a temporary folder |
| Rust integration | `backend/crates/*/tests/*.rs`, `backend/xtask/tests/usage.rs` | reference saves, golden files, the real executables (`d2r-server/tests/startup.rs`), the real notification-area icon |
| Golden | `d2r-save` `golden_parse`, `d2r-core` `golden_describe` and `golden_describe_stats`, `d2r-app` `golden_api`, `d2r-http` `contract_golden`, `d2r-server` `golden_replay`; files in [`backend/testdata/golden/`](../../backend/testdata/golden/README.md), regenerated by `D2R_GOLDEN_UPDATE=1` | reference outputs (raw reading, en / fr description, text of each stat, API responses in en / fr, OpenAPI contract) compared character for character |
| Front unit | `frontend/src/**/*.test.ts` | modules and components, API mocked by `vi.spyOn(api, …)` |
| Gates | `backend/xtask` (`cargo xtask verify`), `frontend/scripts/coverage-gate.mjs` | coverage and mutations, see above |
| Real saves | `d2r-infra/tests/measure_scan.rs` (`#[ignore]`, on a copy given by `D2R_SAVES_DIR`), `cargo xtask measure` and `cargo xtask compare` (on copies) | non-regression and measurement on a real game, outside the gates |
| Visual check | temporary page `zz-shot.html` and headless Edge (see CLAUDE.md) | rendering of an interface change, one-off |

Rust test conventions:
- **Hand-written fakes**, no mocking library: the ports of `d2r-app` have fakes in its `testing` module (`testing::clock`, `disk`, `save_store`, `settings_store`, `history_store`, `favourites_store`, `move_buffer_store`, `save_rewriter`, `table_writer`; compiled for its own tests and, through the `testing` feature, for the tests of `d2r-infra`, `d2r-http` and `d2r-server`, never in the delivered binary; excluded from mutations in `backend/.cargo/mutants.toml`); the router of `d2r-http` is tested on `FakeApp`, the icon on `tray/fakes.rs`, `xtask` on `fakes.rs`. Logs are checked with `testing::log_capture` (a hand-written `tracing` subscriber, mutated like the code).
- **Concurrency tests**: a hand-written fake that blocks at a chosen point until the test releases it (`GatedStore` of `testing/save_store.rs`, used by the tests of `scan/library.rs`), every wait bounded by `recv_timeout` so that a test never hangs; the result of a correct implementation never depends on a `sleep`. A characterization test (green from the start) is allowed for an invariant that a refactoring could break, if it is shown red against the broken implementation.
- **Files**: in a temporary folder deleted at the end (`tempfile::TempDir`), never in the repository; whatever writes into the folder (services, histories) keeps its guard alive, so that nothing recreates the folder once it is deleted.
- **Reference saves**: `backend/testdata/saves/` (copies of the user's real saves, versioned with their agreement): Lydia, Eikar, Mule-OneHand, TotoI, Ilda (added 2026-12-13 with the user's approval: full Tal Rasha set, Anya's scrolls read in the three difficulties, Sandstorm Trek; her statistics checked in the game, in Hell) and Valhara (added 2026-12-15 with the user's approval: Amazon of level 90, +5 to Revive of Eternity with weapon set I, Level 1 Fanaticism Aura When Equipped of Mania with weapon set II, an act 2 mercenary with Pride) in version 105, MuleItemIII in 99, MuleItemVI in 98, MuleItemV in 97, and the stash `ModernSharedStashSoftCoreV2.d2i`. Together they cover everything that the 91 real saves cover. They are never modified: a case that no save reaches is tested with bytes built by the test (`BitWriter` of `d2r-save`) or a copy altered in memory.
- **Golden files**: a difference is a bug of the Rust; they are only changed after an intended change, decided with the user, by the update mode `D2R_GOLDEN_UPDATE=1`, whose diff is reviewed line by line (see [`backend/testdata/golden/README.md`](../../backend/testdata/golden/README.md)).
- **Git**: the tests run git only on repositories and a bare `origin` created in the temporary folder, isolated from the machine configuration (`GIT_CONFIG_NOSYSTEM`, empty `GIT_CONFIG_GLOBAL`, `GIT_CEILING_DIRECTORIES`, `HOME`); the real ssh is never launched.
- **Processes and windows**: `winit` allows one event loop per process, so a test that runs a real loop is alone in its test file; the tests that start the backend pass `D2R_TRAY=false` (or a fake), so that no icon stays in the notification area. No test listens on port 8080, opens a real browser or sends a real console signal.
- **A stopped server** is simulated by `ClosedPort` (`xtask/src/fakes.rs`): the local port of a live loopback connection, on which nothing listens and which the system does not hand out again while the connection lives. Never bind a port and release it to simulate a stopped server: another test running at the same time can receive that port and answer.
- **Waits** are bounded (5 to 30 s), and the startup tests run on a 1 MiB thread, the main-thread stack of Windows.

Front test conventions: a `<module>.test.ts` file next to the module, `vi.useFakeTimers()` for delays. We test what the user sees or receives (rendering, events, API calls), not the internal state. Test files are also checked by `vue-tsc`. Test data shared by several test files lives in a `src/<name>.fixture.ts` module, outside the application (only imported by tests): `src/statValues.fixture.ts` (`statValues(over)`, statistics of a wearer; `characterStats()`, statistics of a character) for every `CharacterDetail` fixture.

## Work organisation: orchestrator and agents

The main Claude Code session is the **orchestrator**. It does not write the feature code itself: it splits the request into increments, delegates, checks, and asks the user a question when a decision is covered neither by `doc/` nor by the request.

| Agent (`.claude/agents/`) | Model | Role |
| --- | --- | --- |
| `rust-developer` | Opus | one Rust backend increment: red test, minimal code, refactoring; in the Windows clone `C:\dev\D2RSaveManager`, through `cargo.exe` |
| `frontend-developer` | Opus | same for the front |
| `rust-test-runner` | Haiku 5.5 (`claude-haiku-5-5`) | runs the tests and `cargo xtask verify` of the Rust backend and reports; modifies no file |
| `frontend-test-runner` | Haiku 5.5 (`claude-haiku-5-5`) | runs the front tests and reports; modifies no file |

The project has no mobile application, hence no mobile agent. Up to **10 developer agents** work in parallel (user decision, 2026-12-17), one increment at a time each, on independent increments: each developer works in its own git worktree created from the feature branch after a commit, and its work is merged back into the feature branch after the runner's green.

For each increment:
1. the orchestrator describes the expected behaviour to the developer;
2. the developer writes the test, and the runner confirms **RED** (failure on an assertion);
3. the developer writes the minimal code, and the runner confirms **GREEN**;
4. the developer refactors, and the runner confirms **GATES OK** (`cargo xtask verify`, or `npm run test:coverage` and `npm run build`);
5. the next increment only starts at that point.

The developer may run the tests themselves to iterate quickly, but only the runner's report is authoritative. The documentation is updated by the orchestrator at the end of the task, as CLAUDE.md requires.

## Decisions

Decisions taken:
- (2026-12-07) we keep a debt ledger rather than block the gates until real 100%; the tests on real saves are excluded from the gates;
- (2026-12-08) Rust: 100% of lines and branches, mutations, exact ledgers empty at the start, plus `clippy -D warnings`, `rustfmt` and `cargo deny`; the gate tool (`xtask`) is itself within the mutation scope; the mutation scope was then extended crate by crate to the whole workspace;
- (2026-12-09) per increment, the mutations of the diff only; the full mutation run in four CI shards, for a release only;
- (2026-12-10) the full mutation run is disabled for releases for now (`release.yml` passes `mutations: false`; user decision): the mutations of each increment's diff remain the mutation check;
- the gates run in the GitHub Actions CI (`.github/workflows/ci.yml`: `npm run test:coverage` and `npm run build`, `cargo xtask verify --without-mutants` on Windows).

Open decisions, to be asked of the user when the time comes:
- add Stryker (mutation testing) to the front;
- add end-to-end tests (browser).
