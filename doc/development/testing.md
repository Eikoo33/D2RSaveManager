# Test strategy

[← Index](../../llm.md)

How we test, what blocks a change, and who does what. The build commands are in [development.md](development.md).

## Principles

1. **Strict TDD**: all development follows red → green → refactor, in small increments.
   - First write a failing test, then the minimal code that makes it pass, then clean up.
   - Code that no test brings into existence has no reason to exist: an unreachable defensive branch is deleted, not covered.
2. **100% coverage is a floor**: lines **and** branches, file by file (Rust and front end). Coverage only says that every line ran, not that a test would have noticed a change.
3. **Mutations ask the second question**: on the backend, `cargo-mutants` modifies the code (inverted condition, removed call, changed return value) and checks that a test fails.
   - A mutant that survives is a behaviour that no test pins.
   - Example: removing the invalidation of the snapshot after an archiving would leave the character shown in its old place.
4. **Exact sets, no threshold**: no gate has a percentage that could be lowered.
   - Each gate compares a report to a versioned ledger, line by line, in both directions.
   - A new gap fails. So does a ledger line that has become unnecessary, so that it gets removed.
   - So a small drop of the score cannot go unnoticed, and the ledger can only shrink.
5. **Determinism**: the gates depend neither on real saves nor on the network.
   - The measurements on real saves (`measure_scan` and `measure_store_queries`) are ignored by default. They are run separately, on a copy, and do not count towards the gates.
   - The test of the real windows of the overlay (`d2r-overlay/tests/native_windows.rs`) is ignored too. It starts WebView2 on the desktop of the user. See [Running the overlay](development.md#running-the-overlay).
   - No automatic test starts `d2r-overlay.exe`: its panel takes the keyboard. The tests of `d2r-server` give the application a fake program (`overlay_control/fakes.rs`), or turn the icon off (`D2R_TRAY=false`).
   - A Rust test never reads a file outside `backend/`: cargo-mutants tests a copy of `backend/` alone.

## The gates

| Side | Command | What must pass |
| --- | --- | --- |
| Rust backend | `cd backend && cargo xtask verify` (on Windows, see [development.md](development.md)) | the layers of the modules of `d2r-app`, the types of the tests, `cargo fmt --check`, `clippy -D warnings`, tests, coverage (`cargo llvm-cov --branch`), mutations (`cargo-mutants`), `cargo deny`, with the `backend/quality/` ledgers |
| Front | `cd frontend && npm run test:coverage && npm run build` | Vitest tests, `scripts/coverage-gate.mjs`, types (`vue-tsc --noEmit`), build |

- A step is only finished if these commands pass.
- The builds (`cargo build`, installers) do not run these gates.
- `npm run test:coverage` takes 15 to 30 seconds on the Linux disk, depending on the load of the machine. It takes about 5 minutes on `/mnt/c` (see [Front-end tests from WSL](development.md#front-end-tests-from-wsl)).
- The full `cargo xtask verify` takes several minutes, mostly for the mutations.

### Front: coverage (Vitest)

- Vitest 5 runs in `happy-dom`, a simulated browser, with `@vue/test-utils` for components.
- V8 coverage covers **all** the `src/**/*.{ts,vue}` files, even those that no test imports.
- `scripts/coverage-gate.mjs` reads `coverage/coverage-summary.json` and applies the same exact-set rule with `frontend/coverage-ledger.txt`.
- There is no mutation testing on the front yet. Adding Stryker is a decision to be made (see "Decisions").

### Rust backend: `cargo xtask verify`

The gate tool is the `backend/xtask` crate, tested like the rest (100% of lines and branches, mutations). `cargo xtask verify` runs, in order:

1. the **layers** of the modules of `d2r-app` (below);
2. the **types** of the tests (below);
3. `cargo fmt --all --check`;
4. `cargo clippy --workspace --all-targets -- -D warnings`;
5. `cargo test --workspace`;
6. **coverage** (below);
7. **mutations** (below);
8. `cargo deny check` (below).

A failure of steps 3 to 5 stops the verification. The gaps of steps 1, 2, 6 and 7 do not stop the run. A missing or unreadable ledger does not stop it either. So you see everything at once. The output is in English. It ends with `GATES OK` (code 0) or `<n> gap(s)` (code 1).

#### Step 1: layers of the modules of d2r-app

A top-level module of `d2r-app` is a file or a folder directly under `backend/crates/d2r-app/src`. `scan` and `settings` are two examples. Each top-level module has a layer. A layer is a number. A module may only cite a module of a strictly lower layer. The layers and their modules are in [architecture.md](../technical/architecture.md#layers-of-the-modules).

The step runs no cargo command. `xtask/src/layers.rs` reads the sources and finds the gaps. `layer_gaps` of `xtask/src/verify.rs` compares these gaps to the layers ledger.

The step uses two files:

| File | What it holds | Format of a line |
|---|---|---|
| `backend/quality/app-layers.txt`, the layers file | the layer of each top-level module, 0 being the lowest | `module \| layer` |
| `backend/quality/app-layers-ledger.txt`, the layers ledger | the gaps that are accepted | `citing -> cited \| justification` |

How the step reads the sources:

1. It reads every `.rs` file under `backend/crates/d2r-app/src`, except `lib.rs`.
2. In each file, it finds the paths that start with `crate::`. The first name after `crate::` is the cited module. In a group `crate::{a::X, b::Y}`, each element cites a module.
3. A link is a pair of two different top-level modules, the citing one and the cited one. A module that cites itself makes no link.
4. A gap is a link whose cited module is not in a strictly lower layer. A link between two modules of the same layer is a gap too.
5. It compares the gaps to the layers ledger, as an exact set.

What the step does not read:

| Left out | Detail |
|---|---|
| comments | line, block and documentation comments |
| string and character literals | the strings of the attributes included |
| test code | the item that follows `#[cfg(test)]`, and the files of a module declared by `#[cfg(test)] mod name;` |

An attribute string can hold a path, as in `#[serde(with = "crate::time::millis")]`. The step does not see this path as a link. This is a known limit.

The step reads an item under another `cfg` attribute, such as `#[cfg(feature = "testing")]`.

Each message of the step starts with `layers: `. The errors come first, in sorted order. The messages of the layers ledger follow.

| Case | Message, after `layers: ` |
|---|---|
| the layers file is missing or unreadable | `quality/app-layers.txt: <error of the system>` |
| a line of the layers file has no ` \| ` | `quality/app-layers.txt: line <n>: expected format "module \| layer"` |
| a layer is not a number | `quality/app-layers.txt: line <n>: layer "<text>" is not a number` |
| a module is listed twice | `quality/app-layers.txt: line <n>: module "<module>" listed twice` |
| the sources cannot be read | `crates/d2r-app/src unreadable (<error of the system>)` |
| a top-level module has no line in the layers file | `module "<module>" is missing from the layers file` |
| a module of the layers file has no source file | `module "<module>" of the layers file has no source file` |
| a `super::` path climbs to the root of the crate | `<file>: a super:: path reaches the crate root (write crate:: instead)` |
| a `crate::` path names something that is not a top-level module | `<file>: crate::<name> is not a module of the crate` |
| a gap is not in the layers ledger | `gap missing from the ledger: <citing> -> <cited> (layers <a> -> <b>, cited by <files>)` |
| a line of the layers ledger matches no gap | `stale ledger line (to remove): <citing> -> <cited>` |
| the layers ledger is missing, unreadable or invalid | `quality/app-layers-ledger.txt: <error>` |

What a developer does:

- A new top-level module of `d2r-app` gets its line in the layers file. The same task adds it to the table of [architecture.md](../technical/architecture.md#layers-of-the-modules).
- A module may need something from a module of the same layer or of a higher one. This need does not get a ledger line. The developer moves that thing down to a lower layer, or reverses the dependency.
- A line of the layers ledger requires the user's agreement, like a line of any ledger (see [The ledgers](#the-ledgers)).
- A task that removes a link removes its line from the layers ledger. The step fails on a stale line.

The tests of the reading are in `xtask/src/layers.rs`. Those of the step are in `xtask/src/verify.rs`.

#### Step 2: types of the tests

Each Rust test carries one tag. The tag is the type of the test (see [Types of the tests](#types-of-the-tests)).

The step runs no cargo command. `xtask/src/tags.rs` reads the sources of `src` and `tests`, in each crate and in `xtask`. It ignores the comments and the text literals.

Each message starts with `tags: `.

| Case | Message, after `tags: ` |
|---|---|
| a test has no tag | `<file>: <function>: no tag` |
| a test has several tags | `<file>: <function>: <n> tags, only one expected` |
| the type does not exist | `<file>: <function>: unknown type "<type>" (unit, integration, golden, measure expected)` |
| a folder cannot be read | `<folder> unreadable (<error of the system>)` |

`cargo xtask test-types` prints the number of tests of each type. It shows the same messages when a tag is wrong.

#### Step 6: coverage

- Command: `cargo +<nightly> llvm-cov --branch --workspace --json --summary-only`.
- It uses the pinned nightly of `backend/rust-toolchain-coverage.toml`, because branch measurement only exists on nightly. Everything else uses the stable toolchain of `backend/rust-toolchain.toml`.
- Every file must have 0 missed lines and 0 missed branches, unless it is listed in `backend/quality/coverage-ledger.txt`. Its key is the path relative to `backend/`. `xtask/src/ledger.rs` reads the ledger.
- A binary launched by an integration test (`env!("CARGO_BIN_EXE_…")`) is measured: that is how the `main` functions are covered.
- A `main` returns an `ExitCode`: `std::process::exit` prevents the coverage data from being written on Windows.
- Pitfall: a function can be compiled twice (unit tests and executable). The JSON summary of llvm-cov then reports its best copy, not the union of both.
- Pitfall: a closure is a function of its own for llvm-cov, in a test file too. A closure that a test passes but never calls counts one missed line. Reuse a closure that another case of the same test calls.

#### Step 7: mutations

- Command: `cargo mutants --workspace --jobs 2 --output target`, two mutants at a time.
- **Build profile**: the mutants are built with the `mutants` profile of `backend/Cargo.toml`.
  - It is the `test` profile without debug information: 14 to 20 % faster to build, same verdicts.
  - `profile = "mutants"` in `backend/.cargo/mutants.toml`, so every cargo-mutants run uses it.
- **Scope**, in `backend/.cargo/mutants.toml`:
  - every crate of the workspace (`d2r-game-data`, `d2r-save`, `d2r-core`, `d2r-app`, `d2r-infra`, `d2r-http`, `d2r-server`, `d2r-overlay`, `d2r-replay`) and `xtask`;
  - except `xtask/src/main.rs` and the fakes of the ports of `d2r-app/src/testing/`. `log_capture.rs`, `bounded_wait.rs` and `trash.rs` stay in the scope;
  - except `native.rs`, `desktop.rs` and `main.rs` of `d2r-overlay`, and the function `take_foreground` of its `win32.rs` (`exclude_re`). They only call the windows and the desktop of the user. No automatic test runs them.
- **Verdicts**:

  | cargo-mutants outcome | Meaning | Treatment |
  |---|---|---|
  | `MissedMutant` | missed: no test failed | compared to `backend/quality/mutants-survivors.txt` |
  | `Timeout` | timed out | compared to `backend/quality/mutants-survivors.txt` |
  | unviable | the mutant does not compile | ignored |

  The key of the ledger is `<file>: <cargo-mutants description>`, without line or column.
- The exit code of cargo-mutants does not count, only its `outcomes.json` report.

#### Step 8: `cargo deny`

`cargo deny check` reads `backend/deny.toml`, for the Windows target only. It checks:

- **Licences**: allowed are `MIT`, `Apache-2.0`, `Unicode-3.0`, `Zlib` and `BSD-3-Clause`. A new licence is a decision. An unavoidable duplicate version goes into `skip`, with its reason.
- **RustSec security advisories**: `git` is needed in the Windows PATH.
- **Sources**: limited to crates.io.

#### Mutations per increment, in the CI, and for a release

`cargo xtask verify --without-mutants` runs the same gates except step 7. The steps of the layers and of the types run in both cases.

| When | Mutation check |
|---|---|
| each increment | `verify --without-mutants`, then only the mutations of the changed lines (below) |
| CI with `mutations: true` | the full mutation run, by the CI shards: about 40 min per shard on the Windows runners of a private repository |
| a push, a release | no full mutation run, until further notice |

`release.yml` calls `ci.yml` with `mutations: false`, so the CI only runs `verify --without-mutants`. The mutations of each increment's diff are therefore the only mutation check.

The mutations of the changed lines avoid rerunning all the mutants every time:

1. mark the new files with `git add -N`;
2. take the diff with `git diff HEAD --relative=backend`;
3. run `cargo mutants --in-diff` on it.

The CI splits the mutations into shards (see [development.md](development.md)):

- **A shard** runs `cargo xtask mutants --shard k/n`. Its report is in `target/mutants-k/mutants.out/`. A shard fails:
  - if a missed or timed-out mutant is not in `quality/mutants-survivors.txt`;
  - if its report is missing;
  - if the baseline fails.

  It does not report stale ledger lines, because it only sees part of the mutants.
- **`cargo xtask mutants-check <outcomes.json>...`**:
  1. adds up the reports of all the shards;
  2. prints `mutants: X caught, Y unviable, Z missed` (`missed` also counts the timeouts);
  3. compares the exact set of survivors to the ledger: a missing survivor or a stale line fails the gate.

  An unreadable report stops the verification.

Tests of the shards: `xtask/src/shards.rs`, with the fake `Runner` and `Workspace` of `fakes.rs` (a programmable runner and a temporary workspace). The counting is tested in `xtask/src/mutations.rs`.

## The ledgers

Common format: one line per exception, `key | justification`. Blank lines and `#…` are ignored.

| Ledger | Key |
| --- | --- |
| `frontend/coverage-ledger.txt` | path from `frontend/` (`src/components/common/item-layout/ItemGrid.vue`) |
| `backend/quality/coverage-ledger.txt` | path from `backend/` (`xtask/src/main.rs`) |
| `backend/quality/mutants-survivors.txt` | `<file>: <description>` (`xtask/src/ledger.rs: replace > with >= in compare`) |
| `backend/quality/app-layers-ledger.txt` | `citing -> cited`, two top-level modules of `d2r-app` (`time -> scan`) |

- In `mutants-survivors.txt`, the key is what precedes the **last** ` | `, because a description may contain one.
- In `app-layers-ledger.txt`, the justification says what the link carries and which task removes it.
- The Rust coverage ledger has four lines: `desktop.rs`, `main.rs`, `native.rs` and `win32.rs` of `d2r-overlay`. Running their missing lines would open windows on the desktop of the user, or take the keyboard.
- The other three ledgers are empty today.
- `backend/quality/app-layers.txt` is not a ledger. It gives the layer of each top-level module of `d2r-app`, one `module | layer` line per module. It is an exact set too (see [Step 1](#step-1-layers-of-the-modules-of-d2r-app)).
- No ledger has a `DEBT` line: `xtask` refuses it.

A justification that starts with **`DEBT`** would mark code written outside this strategy. There is none. Rules:

- a `DEBT` line is **never** added;
- a new line requires a real justification, and the user's agreement;
- a line is removed as soon as it is resolved: the gate requires it.

### Current state

| Side | Tests | Coverage (lines and branches) | Ledgers |
| --- | --- | --- | --- |
| Front end | 6298, in 223 files | 100% | empty |
| Rust backend | 4856 passed, 3 ignored (`measure_a_cold_then_a_warm_scan` and `count_the_queries_of_a_scan`, run by hand on a copy of the saves), and `native_windows`, which starts WebView2 | 100%, except four files of `d2r-overlay` that act on the desktop of the user | coverage: these four files. Mutations and layers: empty |

Number of tests of each type:

| Type | Front end | Rust backend |
| --- | ---: | ---: |
| `unit` | 985 | 3969 |
| `component` | 3720 | — |
| `integration` | 1593 | 834 |
| `golden` | — | 54 |
| `measure` | — | 2 |

These tables give the last figures validated by the runners, and nothing else. Whoever adds or removes tests replaces the figures.

What each change tested, and why, is:

- in the git history: `git log -- doc/development/testing.md`;
- in the notes of its Backlog task.

## Types of the tests

Each test carries exactly one tag. The tag is the type of the test.

| Type | Side | What the test does |
| --- | --- | --- |
| `unit` | both | checks a function, a module, a store or a use case with fakes |
| `component` | front end | mounts a Vue component and checks it |
| `integration` | both | checks several real parts together (list below) |
| `golden` | backend | compares an output to a file of `backend/testdata/golden/`, or checks these files against the contract or their index |
| `measure` | backend | measures a real scan |

- A test of an adapter on a temporary folder is `unit` too.
- A test that mounts a small component only to run a composable is `component` too.
- A test that uses the game tables or the translations embedded in the program is `unit` too.
- A `measure` test is ignored by default. It is run by hand on a copy of the saves.

A test is `integration` in one of these cases:

- it reads a real file of the project as data:
  - a reference save;
  - a golden file taken as input;
  - the contract `openapi.yaml`;
  - a style sheet;
  - `index.html`;
  - a source or a data file that the test opens itself;
- it mounts the whole application (`App.vue`);
- it assembles the real backend, or listens on the real port of the application;
- it runs a real program (`git`, our executables).

The type is chosen test by test, not file by file. A test that fits two types takes the first one of this list: `measure`, `golden`, `integration`, `component`, `unit`.

### Writing the tag

On the backend, the attribute `tag` of the crate `d2r-test-tag` goes above each test:

```rust
use d2r_test_tag::tag;

#[tag(unit)]
#[test]
fn reads_the_header() { /* … */ }
```

The attribute adds the type to the compiled name: `reads_the_header__unit`. A filter on the name of the source still finds the test. Only the option `--exact` needs the compiled name.

On the front end, the tags are those of Vitest. Their list is in `frontend/vitest.config.ts`.

| File | Where the tag goes |
| --- | --- |
| all its tests have the same type | first line of the file: `/** @module-tag unit */` |
| its tests have several types | on each `describe`: `describe('…', { tags: ['unit'] }, () => {` |
| a `describe` mixes types | on each test of this `describe` |

Vitest adds up the tags of the file, of the `describe` and of the test. So a file that mixes types has no tag on its first line.

### Running one type

| Side | Command |
| --- | --- |
| backend | `cd backend && cargo.exe test --workspace __unit` (or `__integration`, `__golden`) |
| backend, `measure` | see [Measuring a real scan](development.md#measuring-a-real-scan) |
| backend, number of tests of each type | `cd backend && cargo.exe xtask test-types` |
| front end | `cd frontend && npx vitest run --tagsFilter unit` (or `component`, `integration`) |

### Checking the tags

- **Backend**: the step `tags` of `cargo xtask verify` ([Step 2](#step-2-types-of-the-tests)).
- **Front end**: `src/vitest.setup.ts` calls `checkTypeTag` (`src/typeTag.fixture.ts`) before each test. A test without a tag, or with two tags, fails. Vitest itself refuses an unknown tag.

## Test levels

This table says where the tests are. Their type is their tag (see [Types of the tests](#types-of-the-tests)): one place can hold several types.

| Level | Where | Role |
| --- | --- | --- |
| Rust, in the modules | `#[cfg(test)] mod tests` in each module of `backend/crates/*/src/` and `backend/xtask/src/` | pure logic, use cases with hand-written fakes of the ports, adapters on real files in a temporary folder |
| Rust, in the `tests/` folders | `backend/crates/*/tests/*.rs`, `backend/xtask/tests/usage.rs` | reference saves, golden files, the real executables (`d2r-server/tests/startup.rs`), the real notification-area icon, the sources of the overlay (`d2r-overlay/tests/sources.rs`) and its executable, read as a file (`tests/executable.rs`) |
| Golden | the golden tests below; files in [`backend/testdata/golden/`](../../backend/testdata/golden/README.md), regenerated by `D2R_GOLDEN_UPDATE=1` | reference outputs compared character for character |
| Front end | `frontend/src/**/*.test.ts` | modules and components, API mocked by `vi.spyOn(api, …)` |
| Gates | `backend/xtask` (`cargo xtask verify`), `frontend/scripts/coverage-gate.mjs` | layers of the modules of `d2r-app`, coverage and mutations, see above |
| Real saves | `d2r-infra/tests/measure_scan.rs` and `d2r-infra/tests/measure_store_queries.rs` (`#[ignore]`, on a copy given by `D2R_SAVES_DIR`), `cargo xtask measure` and `cargo xtask compare` (on copies) | non-regression and measurement on a real game, outside the gates |
| Visual check | temporary page `zz-shot.html` and headless Edge (see CLAUDE.md) | rendering of an interface change, one-off |

The golden tests:

| Crate | Test | Reference output |
|---|---|---|
| `d2r-save` | `golden_parse` | raw reading of the reference saves |
| `d2r-core` | `golden_describe` | en / fr description of every item |
| `d2r-core` | `golden_describe_stats` | text of each stat |
| `d2r-core` | `golden_reference` | en / fr description of twelve unique and set items from the tables |
| `d2r-app` | `golden_api` | API responses in en / fr, answered by the use cases without HTTP; search of the names with a ligature and of a rare name on the reference saves |
| `d2r-http` | `contract_golden` | OpenAPI contract, validated by the API golden files |
| `d2r-server` | `golden_replay` | API responses in en / fr, replayed against the assembled application |

### Error codes of the contract

The contract is the reference of the error codes. Its list is the `enum` of the schema `ErrorCode` in `openapi.yaml`. The golden files do not check this list. They only check the codes that an exchange answers. Two tests check the list instead.

| Side | Test | What it checks |
|---|---|---|
| backend | `d2r-http` `api_error.rs`, `the_backend_answers_exactly_the_error_codes_of_the_contract` | the codes the backend can answer are exactly the codes of the contract, and every code that a response cites is in the `ErrorCode` schema |
| front end | `frontend/src/api.test.ts`, `the front end knows exactly the codes of the contract openapi.yaml` | `API_ERROR_CODES` holds exactly the codes of the contract (`ApiErrorCode` is taken from this list) |

The backend test reads the copy `backend/testdata/openapi.yaml`. It takes the backend codes from `ErrorCode::ALL` of `d2r-app` and `HttpErrorCode::ALL` of `d2r-http`. The macro `listed_codes!` writes these lists from the variants of each enum. A new variant is therefore always in its list.

Three more tests edit a copy of the contract in memory. Each one creates a difference that the check must report:

- a code removed from the schema;
- a code never answered;
- a code cited outside the schema.

The front-end test reads `doc/technical/openapi.yaml` as text, through a Vite `?raw` import. It needs no YAML reader. It reads the lines of the `enum` of `ErrorCode`, one code per line. It fails when the schema is missing or lists no code. It compares the two lists sorted, so the order does not matter.

A new error code therefore goes in four places, in the same change:

1. a variant of `ErrorCode` (`d2r-app` `error_messages.rs`) or of `HttpErrorCode` (`d2r-http` `api_error.rs`);
   - The message of a `d2r-app` error comes from its `ToErrorReport` impl.
   - This impl is in the `<topic>_error_reports.rs` file of the domain of the error.
2. the `enum` of the schema `ErrorCode` in both copies of `openapi.yaml`, and the responses that answer it;
3. the code and its status in [api.md](../technical/api.md), with its anchor (see [documentation.md](documentation.md#a-new-error-code));
4. `API_ERROR_CODES` in `frontend/src/api.ts` (the type `ApiErrorCode` follows it).

### Plurals written in full

No text for the user writes a plural with brackets, such as "file(s)". One test on each side reads every text of every language.

| Side | Test | What it refuses |
|---|---|---|
| backend | `d2r-core` `translations.rs`, `no_text_writes_a_plural_with_brackets` | a letter followed by one to three lowercase letters between brackets, in a text of `translations/<code>.json` |
| front end | `frontend/src/i18n.test.ts`, `writes each plural in full, without an ending between brackets such as "file(s)"` | a letter followed by one to three letters between brackets, in a dictionary of `locales/<code>.ts` |

The log lines are not concerned. They are not texts of these files.

A text that agrees with a count has two keys. The plural goes under its key. The singular goes under the same key with the suffix `One`. In the backend, `text_counted` of `d2r-core` `translations.rs` chooses between them. On the front end, `tCount` of `i18n.ts` does the same, and `tItemCount` for a text that describes an item. These tests check the counted texts:

| Side | Test | What it checks |
|---|---|---|
| backend | `d2r-game-data` `language.rs`, `english_takes_the_singular_for_one_only_and_french_for_zero_and_one` | `Language::is_singular` for 0, 1 and 2 in each language |
| backend | `d2r-core` `translations.rs`, `a_counted_text_is_singular_or_plural_by_the_rule_of_its_language` | `text_counted` reads the `One` key or the plural key, for 0, 1 and 2 in each language |
| backend | `d2r-core` `translations.rs`, `a_counted_key_has_its_singular_with_the_same_parameters_in_every_language` | each key that the sources pass to `text_counted` has its `One` key in every language, with the same `{parameters}` |
| backend | `d2r-core` `translations.rs`, `a_counted_key_is_the_first_literal_after_each_counted_call` | the helper `counted_keys` finds the key of each call of `text_counted` in the sources |
| backend | `d2r-core` `translations.rs`, `every_key_is_used_by_the_sources` | every key is a literal of the sources. A `One` key is accepted when the sources pass its plural key to `text_counted` |
| front end | `frontend/src/i18n.test.ts`, `takes the singular or the plural form by the number: 0 is singular in French only` | `tCount` takes the `One` key for 1 in English, for 0 and 1 in French |
| front end | `frontend/src/i18n.test.ts`, `counts what describes an item with the plural rule of the language of the items` | `tItemCount` follows the item language, with an interface in the other one |
| front end | `frontend/src/i18n.test.ts`, `writes the real number in the singular, never a fixed "1" (0 is singular too in French)` | no `One` text of a dictionary holds a digit: its number comes from a parameter |

The tests of the views check the singular of the texts they show.

### Rust test conventions

Each test carries its type: `#[tag(…)]` (see [Writing the tag](#writing-the-tag)).

#### Hand-written fakes

There is no mocking library. The ports of `d2r-app` have fakes in its `testing` module:

| Fake (`testing::…`) | Port it replaces | What it fakes | What it lets a test check |
|---|---|---|---|
| `backup_target` | `BackupTarget`, the files of the save backup | a backup folder where nothing is written: every copy and deletion is noted, with refusals on demand | the backup, the dated backups kept, and the deletion of the older copy of a character and of the oldest dated backups |
| `clock` | `Clock`, the time and the time zone | a clock whose each reading advances the time by a fixed step | dates, durations and timers |
| `collection_store` | `CollectionStore` and `CollectionCopyStore`, the collections and their backups | the collection of each game mode and its backups, held in memory, unreadable or unwritable on demand, with the number of reads and writes | the collection, its backups in the dated backups and the import of the data |
| `data_folder` | `DataFolder`, the data folder read by the export and written by the import | the files of the folder held in memory, with a zip written as text | what the export zips, and what the import checks and writes |
| `disk` | `SaveStore`, `SaveWriter` and `SaveRewriter`, the save files | a disk held in memory, with the refusals of a real disk on demand | the archive, the restore, the files a backup copies and the writes of the item move |
| `save_store` | `SaveStore`, the reading of the save files | the saves folder held in memory; `GatedStore` stops a scan until the test releases it | the scan, its cache and its concurrency |
| `settings_store` | `SettingsStore`, the settings file | the settings file, a value in memory; every write is kept | the use cases that read or save the settings |
| `history_store` | `HistoryStore<T>`, the file of each of the two histories | the histories, unreadable or unwritable on demand | the histories of the scans and of the backups |
| `favourites_store` | `FavouritesStore`, the favourite lists | the favourite lists, held in memory | the favourite lists of each game mode |
| `folder_opener` | `FolderOpener`, the opening of a folder for the user | an opener that opens no window and notes every folder | the requests that open a folder |
| `log_files` | `LogFiles`, the log files | the current and the rolled log files, their lines held in memory | the reading of the recent logs |
| `log_levels` | `LogLevelSwitch`, the level of the logs | a switch that only notes the levels applied | the change of the log level |
| `move_buffer_store` | `MoveBufferStore`, the move buffer | the move buffer, unreadable or unwritable on demand, with the number of writes | the move buffer of each game mode |
| `save_rewriter` | `SaveRewriter`, the rewrite of the save files | the rewrite of the saves, files held in memory, with the refusal of a given operation on demand | the rewrite of a save by the item move |
| `table_writer` | `TableWriter`, the writer of an export format | a writer of an export format, answering configured bytes or a failure | the export of the inventory |
| `trash` | `Trash`, the Windows Recycle Bin | a Recycle Bin where nothing is moved: every path sent is noted, with refusals on demand | the deletion of a backup |

- The `testing` module is compiled for the tests of `d2r-app`. The `testing` feature also compiles it for the tests of `d2r-infra`, `d2r-http` and `d2r-server`. It is never in the delivered binary.
- `exclude_globs` of `backend/.cargo/mutants.toml` excludes its fakes from mutations, file by file. Three files are not in this list, so they are mutated: `log_capture.rs`, `bounded_wait.rs` and `trash.rs`.
- Other fakes:
  - the router of `d2r-http` is tested on `FakeApp`, a fake of the application facade;
  - the icon on `tray/fakes.rs`, fakes of the ports of its menu;
  - the overlay seen by the application on `overlay_control/fakes.rs` (its program, and a time that passes without waiting) and `overlay_link/fakes.rs` (the end of the pipe that receives the orders);
  - `xtask` on `fakes.rs`.
- Logs are checked with `testing::log_capture`, a hand-written `tracing` subscriber, mutated like the code.
  - `captured` gives the level and the message of each event.
  - `captured_with_targets` also gives the target of each event. The target is the module that logged the event. A test of a module checks this target as a string.
  - The category of each target is checked in one place: the table test of `logs/log_line.rs`.

#### Concurrency tests

- A hand-written fake blocks at a chosen point until the test releases it: `GatedStore` of `testing/save_store.rs`, used by the tests of `scan/library.rs`.
- Every wait on an `mpsc` channel has a limit. The test then fails instead of hanging. The rule includes these two waits:
  - the test waits for a signal. A fake sends it from an action of the test;
  - a fake waits until the test releases it.
- `testing::bounded_wait::received(&receiver, awaited)` waits for a signal. It waits at most `WAIT`, 10 seconds. Without a signal, it fails with a message that names `awaited`.
- A plain `recv()` is not enough. The fake keeps the sender as long as its action has not run. If the signal does not come, `recv()` never ends.
- The result of a correct implementation never depends on a `sleep`.
- A characterization test is green from the start. It is allowed for an invariant that a refactoring could break, if it is shown red against the broken implementation.

#### Files

- Tests write in a temporary folder deleted at the end (`tempfile::TempDir`), never in the repository.
- Whatever writes into the folder (services, histories) keeps its guard alive, so that nothing recreates the folder once it is deleted.

#### Reference saves

`backend/testdata/saves/` holds copies of the user's real saves, versioned with their agreement.

| Save | Version | Notes |
|---|---|---|
| Lydia | 105 | |
| Eikar | 105 | |
| Mule-OneHand | 105 | |
| TotoI | 105 | |
| Ilda | 105 | added with the user's approval: full Tal Rasha set, Anya's scrolls read in the three difficulties, Sandstorm Trek; her statistics checked in the game, in Hell |
| Valhara | 105 | added with the user's approval: Amazon of level 90, +5 to Revive of Eternity with weapon set I, Level 1 Fanaticism Aura When Equipped of Mania with weapon set II, an act 2 mercenary with Pride |
| Picsou | 105 | added with the user's approval: Barbarian of level 75, points in Blade Mastery, Increased Stamina, Iron Skin, Increased Speed and Natural Resistance, 20 points in Battle Orders, two weapons with weapon set I, Breath of the Dying worn by the mercenary |
| Qarom | 105 | added with the user's approval: Paladin of level 83, points in the auras Might, Holy Fire, Resist Fire and Salvation, an act 2 mercenary with Might |
| Baltazar | 105 | added with the user's approval: Paladin of level 86, points in the auras Blessed Aim, Concentration, Vigor and Defiance, Harlequin Crest and Magefist worn without the strength they need |
| Clood | 105 | added with the user's approval: Paladin of level 91, points in 14 auras, Resist Fire, Resist Lightning, Holy Shock and Conviction among them, 9 skill points and 10 stat points not spent |
| Anjali | 105 | added with the user's approval: Assassin of level 97, points in Dragon Talon and Dragon Tail, two claws with Mosaic, an act 2 mercenary with Holy Freeze |
| MuleItemIII | 99 | |
| MuleItemVI | 98 | |
| MuleItemV | 97 | |
| `ModernSharedStashSoftCoreV2.d2i` | | the shared stash |

- They were chosen file by file, each adding the most parser lines and branches not yet covered.
- Together they cover every line and branch of the parser that the user's 91 real save files covered when they were chosen.
- They are never modified.
- A case that no save reaches is tested in one of two ways:
  - with bytes built by the test, through `BitWriter` of `d2r-save`, the bit writer of the save format;
  - with a copy altered in memory.

#### Golden files

- A difference is a bug of the Rust.
- Only the update mode `D2R_GOLDEN_UPDATE=1` changes them, after an intended change decided with the user.
- The diff is reviewed line by line (see [`backend/testdata/golden/README.md`](../../backend/testdata/golden/README.md)).

#### Git

- The tests run git only on repositories and a bare `origin` created in the temporary folder.
- They are isolated from the machine configuration: `GIT_CONFIG_NOSYSTEM`, empty `GIT_CONFIG_GLOBAL`, `GIT_CEILING_DIRECTORIES`, `HOME`.
- The real ssh is never launched.

#### Processes and windows

- `winit` allows one event loop per process, so a test that runs a real loop is alone in its test file.
- The tests that start the backend pass `D2R_TRAY=false` (or a fake), so that no icon stays in the notification area. Without the icon, the backend never starts the overlay either.
- No test listens on port 8080, opens a real browser or sends a real console signal.

#### A stopped server

- It is simulated by `ClosedPort` (`xtask/src/fakes.rs`): the local port of a live loopback connection. Nothing listens on it, and the system does not hand it out again while the connection lives.
- Never bind a port and release it to simulate a stopped server: another test running at the same time can receive that port and answer.

#### Waits

- Waits are bounded (5 to 30 s).
- The startup tests run on a 1 MiB thread, the main-thread stack of Windows.

### Front test conventions

- A `<module>.test.ts` file next to the module.
- Each test carries its type (see [Writing the tag](#writing-the-tag)).
- `vi.useFakeTimers()` for delays.
- We test what the user sees or receives (rendering, events, API calls), not the internal state.
- Test files are also checked by `vue-tsc`.
- Test data shared by several test files lives in a `src/<name>.fixture.ts` module. Only tests import it: it stays outside the application.
- **A view loaded on demand** (`onDemand`) is not there right after the click that opens it. The test waits for it with `await flushPromises()`.
  - `vi.spyOn(views, '<view>')` holds its load or makes it fail.
  - A `stubs` entry by name replaces the component of `onDemand`, which has no props. To read the props, the test gives its own stub component (`SheetStub` of `CharactersView.test.ts`).
- `src/statValues.fixture.ts` serves every `CharacterDetail` fixture:
  - `statValues(over)`: statistics of a wearer;
  - `characterStats()`: statistics of a character.
- `src/characterSheet.fixture.ts` serves the tests of the character sheet: `CharacterDetail` and its tabs `SheetOverview`, `SheetCharacter`, `SheetMercenary` and `SheetItems`. These tests open the whole sheet, then the tab.
- `src/selectedSkills.fixture.ts` serves the tests of the Skills block: skills, damages, hits, buttons and skills of a mercenary.
- `src/stashSheet.fixture.ts` serves the tests of the shared stash sheet: `StashDetail` and its tabs `StashOverview` and `StashStacks`. These tests open the whole sheet.
- `src/backups.fixture.ts` serves the tests of the windows of the Backups tab. `backupOverview(over)` is a state of the backups.
- `src/favourites.fixture.ts` serves the tests of the Favourites sub-tab: entries, lists, their view and a page of search results.
- `src/spare.fixture.ts` serves the tests of the spare copies: copies of an item, and an answer of `api.spare`. `copy(over, item)` gives a copy of a Harlequin Crest, with the fields that the test changes. `MULE_CREST` is a copy worn by a mule.
- `src/referenceItem.fixture.ts` serves the tests of the reference items:
  - its items are answers of `GET /api/reference`, copied from the golden files or from the route. Copy them again when the backend changes these answers;
  - `REFUSALS` holds the refusals of the route, for an unknown key and for a missing key: the status, the code and the message;
  - `referenceItem(over)` gives a bare item. This one is not an answer.
- `src/resizeObserver.fixture.ts` serves the tests of the floating cards and of the height of the overlay. happy-dom has a `ResizeObserver` but never calls it. `stubResizeObserver()` replaces it until `vi.unstubAllGlobals()`:
  - `resized(el)` tells the observers of an element that its size has changed;
  - `isObserved(el)` tells whether the element is still watched.
- `src/intersectionObserver.fixture.ts` serves the tests of the long lists and of the Items tab. happy-dom has an `IntersectionObserver`, but never calls it. `stubIntersectionObserver()` replaces it until `vi.unstubAllGlobals()`. An observer never says the same thing twice, like in a browser. A test tells the observers where their element is in one of two ways:
  - with `stubIntersectionObserver(isInside)`, the function `isInside(target, options)` tells whether the element is in the zone watched. `nextFrame()` looks at the elements again. It tells the observers what has changed;
  - without `isInside`, `seen()` tells that the watched elements have come into view, and `seen(false)` that they have left it.

  `observers()` gives the number of observers that still watch an element.
- `LONG_SPARE` of `src/spare.fixture.ts` has 50 rows in each list. A list draws 20 of them at first. `OverlayLists.test.ts`, `FavouriteEntries.test.ts`, `BufferPanel.test.ts` and `FavouritesPanel.test.ts` make their own lists of 50 rows.
- `src/components/overlay/OverlayApp.test.ts` tests **the page of the overlay** through `OverlayApp`, in two ways:
  - As in a window of the overlay. The test provides `window.ipc` and reads the messages that the page posts.
  - As in an ordinary browser. There is no `window.ipc`. The fake shell (`src/overlayFakeShell.ts`) replaces the program of the overlay. It opens and closes the surfaces.
- `src/components/overlay/OverlayPanel.test.ts` tests the search and the tabs of the overlay. It mounts the panel alone. It empties `overlayPanelView`, `overlaySearch`, `recentSearches`, `overlayBackup` and `overlayScan` before each test, because these modules outlive the panel.
- `src/components/overlay/OverlayMules.test.ts` tests the view Mules, in the panel. `muleRooms.ts` is a module: it keeps its readings and its requests from one test to the next. So each test starts at a new revision, and a request left without an answer is rejected after the test.
- `src/components/overlay/OverlayLists.test.ts` tests the view Lists, in the panel too. It gives another answer to the mocks of the API, then a new status, to stand for a change made in another window.
- `src/components/overlay/OverlaySpare.test.ts` tests the spare copies and the copies better than a worn one, in the panel of the overlay. It empties `spareCopies` and `spareSending` before each test, because this module outlives the view. `SpareView.test.ts` does the same for the Transfer tab.
- `src/overlayRecent.test.ts` loads its module again for each start of the page (`vi.resetModules`). The module reads the `localStorage` when it loads.
- `src/components/overlay/OverlayCard.test.ts` tests **the card of the overlay** alone, with `api.items` mocked. It changes `store.revision` to have the item read again.
- `src/overlayMove.test.ts` tests the move of this card. It gives `screenX` and `screenY` to the pointer events, and reads the messages that the page posts.
- `src/components/overlay/OverlaySettings.test.ts` tests the settings view in the page of the overlay. The mocks of the API keep the settings and their version, like the backend.
- `src/overlay.test.ts` and `src/main.test.ts` import a whole page. The import is slow on `/mnt/c`. Each of these tests has a time limit of its own, 90 s.
- `src/overlayHtml.test.ts` guards the build of the overlay page. This build stays apart from the build of the application.
- **A test that imports a file outside `frontend/`.** `api.test.ts` reads the contract with `import … from '../../doc/technical/openapi.yaml?raw'`.
  - Vitest keeps the transform of each test file in `frontend/node_modules/.vitest-cache`.
  - Vite marks such an import as safe when it analyses the test file. Vitest skips this step when it takes the test file from its cache.
  - So, as soon as `openapi.yaml` changed, the cached test was refused with `Denied ID …openapi.yaml?raw`.
  - `server.fs.allow: ['../doc/technical']`, in `vitest.config.ts`, allows this folder. A test that reads another folder outside `frontend/` adds it to this list.

- **A change of a style sheet that components share** (`<style scoped src="./overlayListPart.css">`). The cache of Vitest can then break the tests of these components.
  - The message is `Cannot read properties of undefined (reading 'scoped')`, from the plugin `vite:vue`.
  - The code is right. Delete `frontend/node_modules/.vitest-cache`, then run the tests again.

#### Clock of the tests

`src/vitest.setup.ts` runs before each test file (`setupFiles` of `vitest.config.ts`). It replaces `Date.now` with a clock that never goes back. The function `monotonic(now)` of `src/monotonicClock.fixture.ts` makes this clock. Without it, a test loses a click when the clock of WSL goes back ([development.md](development.md#clock-that-goes-back)).

- When the clock of the machine goes back, the guarded clock moves one millisecond forward. Then it follows the machine again.
- The guarded clock never waits for the machine to catch up. If it stood still, an event could be as old as its listener. Vue ignores such an event too. A native click (`element.click()`) would then not reach the listener of a parent.
- `vi.useFakeTimers()` and `vi.setSystemTime()` replace the whole `Date`. So a test still chooses any time, even an earlier one.
- `vi.useRealTimers()` brings the guarded clock back.
- `vi.useFakeTimers({ toFake: [...] })` without `'Date'` keeps the guarded clock.
- `vitest.setup.ts` is not in the coverage report. A test of `src/monotonicClock.test.ts` checks that the guarded clock is installed.
- Only `Date.now()` is guarded. `new Date()` reads the clock of the machine.
- `src/monotonicClock.test.ts` sets a clock back between a mount and a click. Without the guard, the click is lost. With the guard, no click is lost.

#### Guard tests of the styles

Five test files guard the graphic base of the front end. They test no module of their own. Four of them read the styles and the components as text. One of these, `textures.test.ts`, also matches the selectors on sample elements and mounts `ViewSelector`. The fifth, `windows.test.ts`, mounts whole views. The rules they guard are in [frontend.md, Global styles](../technical/frontend.md#global-styles).

| Test file | What it reads | What it guards |
|---|---|---|
| `src/style.test.ts` | `style.css`, `overlayListPart.css`, `index.html`, `assets/frame.svg` and every component, as text (`?raw` imports) | the shared rules: palette, contrast of the texts, the two cards side by side of the Sort out sub-tab, fonts, frame of the windows and of the dialogs, buttons, scroll bars, tabs, recessed grids, marks of the items, the width of the vertical gold bar of a selection, the card of the overlay never wider than its window, the tiles of the buffer and of "Move to…" and the rows of the Favourites sub-tab, a tile dimmed by a filter, the one-column body of the sheets in a narrow window, the bar under the tabs, the widths of the blocks of the Character tab, the Items tab, the blocks of the acts and the rows of the quests of the character sheet, the narrow list of the characters beside an open sheet, the cards of the characters, the sizes of their names on a card and on a row, the page with a settings column, the page of the Backups tab, the page of the Scans tab and the height of its list, the page of the Collection tab, its wall and the cards over it, what makes a checkbox shown on hover visible |
| `src/localStyles.test.ts` | `style.css`, `App.vue`, every component and every style sheet of `components/`, whatever their folder, as text | the local styles of each component: no colour, rounded corner nor font outside the variables, except the allowed literals. In `style.css`: the shared look of what floats and of the item card, docked beside a list or not, or kept inside the sub-tabs of Transfer. The rows of the Items tab in a narrow window. The Skills tab of the character sheet: the width under which its summary goes under the trees, and the trees that fill the free room. The underline of the values and of the item names that open something. In every style sheet: no size in a rule for the hover |
| `src/windows.test.ts` | the views of the tabs, mounted while every API call is pending | the windows of each tab: which blocks have the class `window`, the title of each, which ones are side windows (class `side`), and no window inside a window |
| `src/screen.test.ts` | `style.css` and every component, as text | the zoom of the page: its steps, `zoom` applied once on `#app`, only the frame of a window cancels it, `--screen-width` and `--screen-height`, no `vh` nor `vw` in a component |
| `src/textures.test.ts` | `textures.css`, `style.css`, `main.ts`, `overlay.ts`, `App.vue` and every component, as text; the names of the files of `assets/textures/` | the texture layer: its tiles and their sizes, the elements with a texture, the surfaces without one, the buttons without a plate, the pressed button, its colours (below) |

How they read the styles:

- Vitest empties the style sheets by default. `css.include` of `vitest.config.ts` keeps the text of `src/style.css`, of `src/textures.css` and of the style sheets of `components/`. There are six of them. `ItemsView` and `ItemResultRow` share `src/components/items/itemRow.css`. Only `SheetMercenary` loads `src/components/character-sheet/wearer.css`. `OverlayCard`, `OverlayCardSet`, `OverlayCopiesList` and `OverlayReferenceCard` share `src/components/overlay/overlayCardPart.css`. In the same folder, `OverlaySearch`, `OverlayLists` and `OverlayFavourites` share `overlayChip.css`. The parts of the views Lists and Mules share `overlayListPart.css`. `ItemTooltip` and `ReferenceItemText` share `src/components/common/item-card/itemText.css`. So `style.test.ts`, `localStyles.test.ts`, `screen.test.ts` and `textures.test.ts` can read them. They import the text of a sheet with `?raw`, such as `import css from './style.css?raw'`.
- The tests that read the components find them with `import.meta.glob`, at any depth of `components/`. They cover a new component without any declaration.
- `PopWindow.test.ts` reads the components in the same way. It checks that no component styles the veil of `PopWindow`.
- Each of these test files checks its own list of files. The list must hold every component of `src/`, whatever its folder. A pattern that misses a folder makes this test fail.
- `localStyles.test.ts` also checks that no file of its list is empty: `App.vue`, the components and the style sheets of `components/`. A style sheet that `css.include` does not name makes this test fail.
- `localStyles.test.ts` names a component without its folder. Two components never have the same name.
- happy-dom applies neither the media queries nor the zoom. So the tests check the rules as text, not as a rendering.

The lists of these tests are exact sets, like the ledgers:

| List | Test file | What it holds |
|---|---|---|
| `COLOURS`, `RADII`, `FONTS` | `localStyles.test.ts` | per component, each literal it may write, with its reason |
| `TITLES` | `style.test.ts` | the selectors of the single rule that gives the display font |
| the seven components that open a `PopWindow` | `style.test.ts` | the dialogs |
| the tab bars | `style.test.ts` | the components that hold a `role="tablist"` |
| the windows of each view | `windows.test.ts` | per view, the name of each window and the title of its strip |
| the side windows of each view | `windows.test.ts` | per view, the name of each window that has the class `side` |
| the tiles and their sizes | `textures.test.ts` | the seven files of `assets/textures/`, and the size at which the layer draws each one |
| the steps of the zoom | `screen.test.ts` | width, height and zoom of each step. No step above 1.45 |

`style.test.ts` also computes the contrast of the texts. It reads the colours from the variables of `:root` in `style.css`. It applies the formula of WCAG 2. It checks six backgrounds: `--bg`, `--panel`, `--panel-2`, `--panel-3`, `--well` and `--chosen-bg`.

| Text | Floor on each of the six backgrounds |
|---|---|
| `--text`, `--muted`, `--faint` | 7:1 |
| `--error` | 5.6:1 |
| `--charm` | 3:1 |

- On the metal of a card and of a row of a character, it checks a floor of 4.5:1. It covers the eight class colours, `--muted`, `--faint` and `--gold`. The background is the lightest pixel of the tile, under the lightest end of the veil of `textures.css`.
- On a white portrait under its veil, it checks the same floor for the text of the level of a card.
- On `--panel`, it also checks the order of the three ranks of the text. `--text` has more contrast than `--muted`. `--muted` has more contrast than `--faint`.
- Keep these floors when you change one of these colours or backgrounds. The measured ratios are in [ui-design.md, Contrast of the texts](../technical/ui-design.md#contrast-of-the-texts).

`style.test.ts` also guards the body of the character sheet, `CharacterDetail`, in a narrow window. The sheet puts its one-column rules in a container query.

- The component writes the wide rules of `.body`, `.preview-column` and `.preview` before the container query. After it, only a media query may write rules for them. Otherwise a wide rule would win over the narrow one.
- The test checks the threshold of the query against the widths it comes from. Subtract the 10 px scroll bar (`SCROLL_BAR`), the card (`--preview-width`) and the column gap from the threshold. At least `ITEM_ROW` (384 px) must remain for the left column.
- Under the width `ITEM_ROW`, the name, the status values and the buttons of an item row overlap. This width was measured in Edge on the reference saves, in both languages.
- The blocks of the acts (`columns` of `.acts` in `QuestsPanel`) have 340 px at least, without their frame. They make two columns at most, and none is cut.

`style.test.ts` also guards the Items tab of the character sheet:

| Test | What it checks |
|---|---|
| `holds the list and the card in the height left by the header, each one scrolling apart` | the body has the height left by the header. In a low window, it keeps the filter and the smallest list |
| `keeps whole rows, status marks and place, beside the card in a window of 1440 px` | a list beside its card is wide enough for a whole row |
| `beside the card in a narrow window, hides the status marks and puts the place under the name` | the container query of the rows |

`style.test.ts` also guards the status icons (`ItemBadges`) on the row of the item shown. Two tests share the work:

| Test | What it checks |
|---|---|
| `writes the value of every status mark of the lit row in the main text colour` | the row sets `--badge-color` to `--text`. The value (`.text` of `ItemBadges`) reads it |
| `keeps the pictogram and the border of a status mark in the colour of its statistic on the lit row` | the box of the icon (`.item-badge`) does not read `--badge-color` |

A third test, `leaves the colour of a status mark to the mark itself, not to its box`, holds outside the lit row too. The box (`.item-badge`) sets no colour. Each mark class (`.badge-ethereal`, `.badge-skilltab`, `.badge-sockets`) sets its own.

`textures.test.ts` guards the texture layer (see [frontend.md, Texture layer](../technical/frontend.md#texture-layer)). It cuts the text of `textures.css` into rules. It then matches the selectors of the rules that draw a background against sample elements.

| What it checks | How |
|---|---|
| the tiles | the layer uses every file of `assets/textures/`, and no other image. The folder holds seven files |
| the order of the style sheets | `main.ts` and `overlay.ts` import `textures.css` on the line after `style.css` |
| the sizes | each tile is drawn at its size in px. The band follows the height of its title and the slot the width of its cell. The layer uses no unit of the window nor a `--screen-` variable |
| the elements with a texture | each sample gets the tile expected: the page, the header, a window, a side window, a title strip, the title of a dialog, a card band, a button, the main button, a grid of items, a floating card, a divider, a block of the character sheet |
| the elements of the overlay with a texture | each sample gets the tile expected: the band and the heads, their gold edge, the content of the panel, the head of a card, the content of a card |
| the surfaces without a texture | each sample gets no background from the layer: a tab, an icon button, the buffer button, a chip, a choice of a view selector, a `danger` button, the body and the foot of a dialog, a menu, a toast, a docked card, a field, the band of the overlay itself |
| the surfaces of the overlay | a surface has no background of its own. Only `OverlayTexture`, the plate of the buttons and the veil read `--overlay-opacity` |
| the text buttons of the overlay | their plate is on their `::before` layer. Their list of flat buttons is the one of the application |
| the icon buttons of the overlay | the icon buttons of a head have no plate, even under the pointer |
| the states | the pressed button, the height of a title strip and of a divider, the gold line of an open sub-tab, the open row of a side window |
| the colours | the layer writes no text colour. Its other colours are the variables, black veils, white lights and the gold frame of the main button, the same as in `style.css` |

One test guards the buttons without a plate: `leaves flat every button that its component draws without a background or on its own one`.

1. It reads the template and the scoped style of `App.vue` and of every component.
2. It keeps each button whose class has a `background` in the scoped style.
3. It fails when the layer gives a plate to such a button.

The fix is to add the class of the button to the `:not(…)` list of the button rule of `textures.css`.

Two more rules go with the lists of these tests:

- A literal that left its component must leave `COLOURS`, `RADII` or `FONTS`. A component that no longer exists must leave them too.
- Only `PopWindow` may write a veil, the frame of a dialog or `aria-modal`.

What a developer does:

- Prefer a variable of `style.css` to a literal colour, rounded corner or font in a component.
- Add a new literal to its list in `localStyles.test.ts`, with its reason.
- `localStyles.test.ts` refuses a literal colour written in three components or more. Give such a colour a variable.
- Give a new vertical gold bar the width `var(--selection-bar)`. Add its rule to the list of the test `has this width wherever it is drawn` of `style.test.ts`.
- Build a new dialog on `PopWindow`. Add it to the list of `style.test.ts`.
- Add a new window of a tab to the list of its view in `windows.test.ts`.
- Give a new side window the class `side` after `window`. Add it to the side windows of its view in `windows.test.ts`.
- Add a new button without a plate to the `:not(…)` list of `textures.css`.
- Add a new tile to the lists of `textures.test.ts`, and its source and licence to [ui-design.md, Textures](../technical/ui-design.md#textures).
- Change the threshold of a sheet and the widths behind it together.

#### Windows and layouts are looked at in a browser

happy-dom renders no layout. It gives no size and no position to an element. It applies no media query. It does not move the focus when Tab is pressed.

So look at a change of a window or of a layout in a real browser before its merge. Use the [visual check](#test-levels) of the application, on a copy of the saves. Look at:

- a window that opens over the page, its place and its scroll;
- the layout of a tab at several widths;
- the path of the keyboard focus with Tab and Shift+Tab;
- the focus given back when a window closes.

Look in Firefox too when a change touches the frame of a window or the zoom of the page. Firefox cuts a `border-image` at the wrong places inside an element zoomed by CSS `zoom`. So the frame cancels the zoom and sets its sizes itself. See [frontend.md, Windows of a page](../technical/frontend.md#windows-of-a-page).

The tests still pin what they can read:

- the rules as text;
- the attributes;
- the element that has the focus after a call;
- the handler of Tab, called with a key event.

## Work organisation: orchestrator and agents

The main Claude Code session is the **orchestrator**. It does not write the feature code itself. It:

- splits the request into increments;
- delegates;
- checks;
- asks the user a question when a decision is covered neither by `doc/` nor by the request.

| Agent (`.claude/agents/`) | Model | Role |
| --- | --- | --- |
| `rust-developer` | Opus | one Rust backend increment (red test, minimal code, refactoring), in the Windows clone `C:\dev\D2RSaveManager`, through `cargo.exe` |
| `frontend-developer` | Opus | same for the front |
| `rust-test-runner` | Haiku 5.5 (`claude-haiku-5-5`) | runs the tests and `cargo xtask verify` of the Rust backend, reports, and modifies no file |
| `frontend-test-runner` | Haiku 5.5 (`claude-haiku-5-5`) | runs the front tests, reports, and modifies no file |

- The project has no mobile application, hence no mobile agent.
- Up to **10 developer agents** work in parallel, one increment at a time each, on independent increments.
- Each developer works in its own git worktree, created from the feature branch after a commit. Its work is merged back into the feature branch after the runner's green.

For each increment:

```mermaid
flowchart LR
    A[Orchestrator describes<br/>the behaviour] --> B[Developer writes the test<br/>runner: RED]
    B --> C[Developer writes the code<br/>runner: GREEN]
    C --> D[Developer refactors<br/>runner: GATES OK]
    D --> E[Next increment]
```

1. the orchestrator describes the expected behaviour to the developer;
2. the developer writes the test, and the runner confirms **RED** (failure on an assertion);
3. the developer writes the minimal code, and the runner confirms **GREEN**;
4. the developer refactors, and the runner confirms **GATES OK** (`cargo xtask verify`, or `npm run test:coverage` and `npm run build`);
5. the next increment only starts at that point.

- The developer may run the tests themselves to iterate quickly, but only the runner's report is authoritative.
- The orchestrator updates the documentation at the end of the task, as CLAUDE.md requires.

## Decisions

Decisions taken:

- A gap goes into a ledger (an exact set) rather than lowering a gate below 100%. The tests on real saves are excluded from the gates.
- Rust: 100% of lines and branches, mutations, exact ledgers, plus `clippy -D warnings`, `rustfmt` and `cargo deny`.
- The layers of the modules of `d2r-app` are a gate of `cargo xtask verify`, with an exact ledger. The gate also refuses a link inside one layer.
- The mutation scope is the whole workspace, the gate tool (`xtask`) included.
- Per increment, the mutations of the diff only.
- The full mutation run is split into four CI shards. It runs only when `ci.yml` is called with `mutations: true`.
- `release.yml` is the only caller of `ci.yml`, and it passes `mutations: false` for now. So no full mutation run happens, and the mutations of each increment's diff remain the mutation check.
- The gates run in the GitHub Actions CI (`.github/workflows/ci.yml`: `npm run test:coverage` and `npm run build`, `cargo xtask verify --without-mutants` on Windows).

Open decisions, to be asked of the user when the time comes:

- add Stryker (mutation testing) to the front;
- add end-to-end tests (browser).
