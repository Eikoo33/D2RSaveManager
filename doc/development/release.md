# Release procedure

[← Index](../../llm.md)

How a version of D2R Save Manager is published, from the request to the GitHub release.

- A release is made on an explicit request only ("release X.Y").
- It is always made from `main`.
- Pushing a tag publishes the release: there is no draft step.

## Versions and tags

- **Version numbers**: `X.Y` (for example `1.0`, `1.1`), or `X.Y.Z` for a fix release (for example `0.15.1`).
- **The tag carries the version**:
  - tag `X.Y` for version `X.Y.0`;
  - tag `X.Y.Z` for version `X.Y.Z`.

  The version is the `version` of `[workspace.package]` in `backend/Cargo.toml`. `release.yml` refuses a tag that does not match it.
- **The tagged commit must be on `main`**: `release.yml` checks it and stops otherwise.
- **Between two releases**, `main` carries the next version as a beta:

  | After the release | Beta on `main` | Example |
  |---|---|---|
  | `X.Y` or `X.Y.Z` | `X.(Y+1).0-beta` | `1.3.0-beta` after `1.2` |
  | `X.Y`, when the request asks to move to the next major version afterwards | `(X+1).0.0-beta` | `2.0.0-beta` after `1.2` |

  - The release bumps the beta to `X.Y.0` (step 2), then sets the next beta once pushed (step 7).
  - The beta is never tagged: `release.yml` only accepts a tag that matches the version.
- **History**: versions `0.1` to `0.17` belong to the Java backend. `1.0` is the first release of the Rust backend.

## The `release.sh` script

`release.sh`, at the root of the repository, runs from WSL every mechanical step of the procedure below. Its checks are blocking, and the push is confirmed interactively.

- The documentation of the version (step 1: README title and history, version history entry, release note, Backlog tasks of the milestone set to Done) is written beforehand, from the commits. The script checks it, it does not write it.
- It needs the `backlog` CLI (Backlog.md) on the `PATH`.

```bash
./release.sh X.Y [options]                       # the whole release, then the next beta (options of the commands below)
./release.sh prepare X.Y [--skip-checks]         # step 1 checked, step 2, PDF of the user guide, step 3
./release.sh publish X.Y [--yes] [--no-watch]    # step 4 (commit, tag, confirmation, push), step 5
./release.sh beta X.Y [--next-major] [--skip-checks | --no-commit]   # step 7, committed, never pushed
```

### `prepare`

It refuses:

- a branch other than `main`;
- a change outside `README.md`, `CLAUDE.md`, `llm.md`, `doc/` and `backlog/`;
- a tag that already exists, locally or on the remote;
- a missing or empty release note;
- a version history without `## X.Y`;
- a README whose title is not `# D2R Save Manager — vX.Y`;
- a README whose history does not start with `### X.Y`, or keeps more than three versions;
- a missing Backlog milestone `X.Y` (a patch release `X.Y.Z` may have none);
- a task of that milestone that is not Done. The tasks are listed.

Then:

1. it sets the version in every file of step 2 (`cargo.exe update --workspace --offline` for `Cargo.lock`);
2. it checks it;
3. it regenerates the PDF of the user guide.

### Checks

The checks are step 3: `cargo xtask verify --without-mutants`, `npm run test:coverage`, then `npm run build`, one after the other.

- The script stops at the first failure.
- `--skip-checks` leaves them out.

### `publish`

1. It checks the version of every file and the milestone again. The milestone is never archived: an archived milestone disappears from `backlog browser`.
2. It commits `release: D2R Save Manager vX.Y`: version files, `Cargo.lock`, PDF, the documents modified and `backlog/`.
3. It tags `X.Y`.
4. It shows the number of commits since the previous tag.
5. It asks `Push now? [y/N]`. With `--yes`, there is no question.
   - Declined, it stops with the commit and the tag local, and prints the commands to push or to undo them.
6. Once pushed, it follows `release.yml` with `gh` (`--no-watch`: not followed) and prints the link of the release.
   - A failed workflow ends the script with the code 2.

### `beta`

1. It refuses a branch other than `main` and any change in the working tree.
2. It requires the version of the release in the files.
3. It sets `X.(Y+1).0-beta` (`--next-major`: `(X+1).0.0-beta`).
4. It creates the Backlog milestone `X.(Y+1)` (`(X+1).0` with `--next-major`) when it does not exist.
5. It runs the checks.
6. It commits `update: version X.(Y+1)-beta` with `backlog/`. The commit stays local.

`--no-commit` stops after the version change.

### Guard of the version files

Before the bump, every tracked text file that carries the beta version (`X.Y.0-beta`) must be one the script updates.

- Not searched:
  - `doc/versions/`;
  - `README.md`;
  - the archived documents `doc/archive/`, which are never updated;
  - the Backlog board `backlog/`, whose tasks quote versions.
- A beta version quoted as an example in code or documentation is written with a past version (`0.9.0-beta`), so that it never matches.
- A new file that carries it (another manifest, an installer that stops reading `Cargo.toml`) stops the release with its name. It must be added to `VERSION_FILES` and `set_version` of the script, and to the table of step 2.
- After the bump, no version file may still carry the beta.
- The release version `X.Y.0` is not looked for. It also appears as an example in code and documents, and as the version of dependencies.

### Kept in step

Any change of the procedure updates `release.sh` in the same task:

- a step of this document, `release.yml` or `ci.yml`;
- a version file;
- the format of the README, of the version history or of the release notes;
- the checks.

Conversely, any change of the script updates this section.

### Variables

| Variable | Use |
|---|---|
| `RELEASE_REMOTE` | the push target: `git@github.com:Eikoo33/D2RSaveManager.git` by default, or a local bare repository to try the script on a clone |
| `RELEASE_TRAILER` | a line appended to the commit messages (a `Co-Authored-By` line) |

### When Claude makes the release

The checks go through the test runners, as everywhere else:

1. `prepare --skip-checks`;
2. the runners;
3. `publish --skip-checks --yes`, once the user has explicitly asked for the push;
4. `beta --no-commit`;
5. the runners again;
6. the commit of the beta.

## Procedure

Before starting:
- the working tree of `main` is clean;
- only finished tasks go in, meaning tasks whose final green the runner has confirmed;
- work in progress stays out and is reported to the user.

### 1. Documentation

1. **README title**: `# D2R Save Manager — vX.Y`.
2. **Version history**:
   - an entry `## X.Y` is added at the top of [version-history.md](../versions/version-history.md). It summarises every commit since the previous tag (`git log --oneline <previous tag>..HEAD`): visible changes, API, configuration, fixes, CI, tests (counts);
   - the README gets, as `### X.Y` at the top of its "Version history" section, the text of the release note of the version (item 3 below), not the full entry. Its `## New features` and `## Bug fixes` headings are written in bold;
   - the README keeps only the last three versions: the oldest one is removed from it.
3. **Release note**: a file `doc/versions/release-notes/X.Y.md` (named after the tag) is written. It becomes the note of the GitHub release, read by its users.
   - It summarises what the version brings, in two sections: `## New features` then `## Bug fixes`. A section with nothing to say is left out.
   - One bullet per feature or fix, in the words of a user of the application: no crate, test count, CI or documentation change.
   - It is written from the entry of the version history, which stays the complete summary.
   - The workflow refuses to create a release whose note is missing or empty.
4. **Backlog milestone `X.Y`**: every task of the milestone is Done.
   - A delivered feature already is, since its merge.
   - A task that is not delivered moves to the next milestone, on the user's decision (`backlog task edit TASK-n -m <milestone>`).
   - `release.sh` checks it at `prepare` and `publish`, and creates the next one at `beta`.
   - A published milestone stays active, shown as complete.
5. **`README.md`, `doc/`, `llm.md` and `CLAUDE.md`**: checked against the changes of the version, and updated where they are out of date.
6. **User guide as a PDF**: after the version bump (step 2), `npm run user-guide:pdf` in `frontend/` regenerates `frontend/public/user-guide.pdf`, whose title page carries the version. It is committed with the release (see [development.md](development.md)).

### 2. Version bump

The new version goes everywhere:

| File | Field |
|---|---|
| `backend/Cargo.toml` | `version` of `[workspace.package]` (`X.Y.0`, replacing the beta `X.Y.0-beta`) |
| `backend/Cargo.lock` | refreshed by `cargo.exe update --workspace --offline` (only the lines of the workspace crates change) |
| `frontend/package.json` | `version` |
| `frontend/package-lock.json` | `version`, twice (root and `packages[""]`) |
| `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` | `info.version`; the two files stay identical (`cmp`) |
| installer | nothing to change: `installer/windows/build.sh` reads the version of `backend/Cargo.toml` and names the setup `D2RSaveManager-setup-<version>.exe` |

No golden file depends on the version: the replay records the `version` field of the status as `dev` and the `build` field of the scans as `1-dev`.

### 3. Full check

Every run goes through the runners. Their green report is mandatory before the commit.

1. `cargo xtask verify --without-mutants` (rust-test-runner).
   - The full mutation run is disabled for releases for now.
   - The mutations of each increment's diff remain the mutation check.
2. `npm run test:coverage`, then `npm run build` (frontend-test-runner), run alone: a front-end test run started while the Rust gates load the machine can fail on timing tests.

### 4. Commit, tag and push

```bash
git commit -m "release: D2R Save Manager vX.Y"   # body: one bullet per element, documents modified
git tag X.Y
git push git@github.com:Eikoo33/D2RSaveManager.git main X.Y
```

The push goes through SSH, since HTTPS has no credentials.

### 5. Following the workflow

`release.yml` starts on the push of the tag:

```mermaid
flowchart LR
    V[version] --> C[ci] --> W[windows] --> P[publish]
```

1. **`version`**:
   - the tag is compared with `backend/Cargo.toml`;
   - the tagged commit must be in the history of `main`;
   - the release note `doc/versions/release-notes/X.Y.md` must exist and not be empty, unless the release already exists: it then keeps its note.
2. **`ci`**: `ci.yml` is called with `mutations: false`. It runs the front end on Ubuntu and `cargo xtask verify --without-mutants` on Windows. This is the only check of the release commit: the CI run started by its push to `main` skips its jobs.
3. **`windows`**: builds the setup on `windows-latest`:
   - Rust toolchain of `rust-toolchain.toml`;
   - `cargo-about` 0.9.3;
   - Node 22;
   - Inno Setup;
   - `installer/windows/build.sh`.
4. **`publish`**: creates the GitHub release `D2R Save Manager X.Y`, with the setup attached and the release note of the version as its note. If the release already exists, the setup replaces the previous file and the note is left as it is.

Follow it with `gh` (`~/.local/opt/gh/bin`):

```bash
gh run list --workflow release.yml --limit 1
gh run watch <id> --exit-status
gh release view X.Y
```

### 6. If the workflow fails

| Failure | What to do |
|---|---|
| before `publish` (version, CI, setup build): nothing is published | fix the cause, then publish the same tag again, see below |
| in `publish` | run the workflow again (`gh run rerun <id> --failed`); the existing release is completed rather than duplicated |

**Failure before `publish`**:

1. Fix the cause on `main` (commit, runners).
2. Publish the same tag again from the Actions tab: `Release` › `Run workflow`, input `tag` = `X.Y` (`workflow_dispatch`).

Run by hand, the workflow file is taken from `main`, but the code it builds (`installer/windows/build.sh` included) is that of the tag.

- A fix of `release.yml` is therefore enough.
- A fix of the code or of the build script needs a new tagged commit: either a new version (`X.Y.1`), or, only with the user's agreement, the tag `X.Y` deleted and pushed again on the fixed commit.

### 7. Next beta version

Once the push of `main` and of the tag is done, `main` moves to the beta of the next version:

- `X.(Y+1).0-beta` (after `1.2` or `1.2.1`: `1.3.0-beta`);
- or `(X+1).0.0-beta`, if the release request asked to move to the next major version afterwards (after `1.2`: `2.0.0-beta`).

1. the files of the table of step 2, with the version `X.(Y+1).0-beta`, written the same way in each one. `Cargo.lock` is refreshed by `cargo.exe update --workspace --offline`, and the two `openapi.yaml` stay identical;
2. not changed: the README title, the version history, the release notes and the PDF of the user guide, which keep the last released version;
3. the runners check it (`cargo xtask verify --without-mutants`, then `npm run test:coverage` and `npm run build`);
4. commit on `main`: `update: version X.(Y+1)-beta`. It is pushed only on an explicit request, like any other commit. The next release request starts from it.

Then report to the user, with the release link, the new beta version and the documents modified.

## After the release

- **Pending phrases**: documents that announced the release as pending are updated (`release.yml` "has not run yet", "first release on request"…).
- **Installation**: the user installs the setup themselves. Its manual test procedure is [installer-manual-test.md](../procedures/installer-manual-test.md), run on a test account. Never run it on their machine without their consent: it installs the real application, launched at logon, on port 8080 by default.
