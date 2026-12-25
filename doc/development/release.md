# Release procedure

[← Index](../../llm.md)

How a version of D2R Save Manager is published, from the request to the GitHub release.

- A release is made on an explicit request only ("release X.Y").
- A release `X.Y` is made from `main`.
- A patch release `X.Y.Z` is made from its patch branch `X.Y.x` (see [Patch releases](#patch-releases)).
- Pushing a tag publishes the release: there is no draft step.

## Versions and tags

- **Version numbers**: `X.Y.Z`. `Z` is the number of a patch release.
  - A release of `main` is written `X.Y` (for example `1.0`, `1.1`). It is the version `X.Y.0`.
  - A patch release is written `X.Y.Z` (for example `1.8.1`).
- **The tag carries the version**:
  - tag `X.Y` for version `X.Y.0`;
  - tag `X.Y.Z` for version `X.Y.Z`.

  The version is the `version` of `[workspace.package]` in `backend/Cargo.toml`. `release.yml` refuses a tag that does not match it.
- **The tagged commit must be on the branch of the release**. `release.yml` checks it and stops otherwise.
  - A tag `X.Y` must be on `main`.
  - A tag `X.Y.Z` must be on the patch branch `X.Y.x`.
- **Between two releases**, a branch carries its next version as a beta:

  | Branch | After | Beta | Example |
  |---|---|---|---|
  | `main` | the release `X.Y` | `X.(Y+1).0-beta` | `1.3.0-beta` after `1.2` |
  | `main` | the release `X.Y`, when the request asks for the next major version afterwards | `(X+1).0.0-beta` | `2.0.0-beta` after `1.2` |
  | `X.Y.x` | its creation from the tag `X.Y` | `X.Y.1-beta` | `1.8.1-beta` on `1.8.x` |
  | `X.Y.x` | the patch release `X.Y.Z` | `X.Y.(Z+1)-beta` | `1.8.2-beta` after `1.8.1` |

  - Step 2 of the release replaces the beta with the version of the release.
  - Step 7 sets the next beta, once the release is pushed.
  - A patch release does not change the version of `main`.
  - The beta is never tagged: `release.yml` only accepts a tag that matches the version.
- **History**: versions `0.1` to `0.17` belong to the Java backend. `1.0` is the first release of the Rust backend.

## Patch releases

A patch release fixes bugs of a published version. It does not contain the work in progress of `main`.

- A patch version exists only when the user asks for it.
- Its branch is named `X.Y.x`, for example `1.8.x`. It is always created from the tag `X.Y`.
- The branch carries the version `X.Y.1-beta` as soon as it is created.
- The branch is created as soon as the Backlog milestone `X.Y.1` is declared, without waiting for the first fix.
- Each bug is fixed in a work branch created from `X.Y.x`. The work branch is then merged back into `X.Y.x`.
- The tests, the runners and the documents follow the same rules as on `main`.
- The CI does not run on a push to `X.Y.x`. The release runs it through `release.yml`.
- The branch stays alive after a release, for the next bugs. It is deleted on the user's request only.

```mermaid
flowchart LR
    T[tag X.Y on main] --> B[branch X.Y.x<br/>X.Y.1-beta]
    B --> F[fixes merged<br/>into X.Y.x]
    F --> R[release X.Y.1<br/>tag on X.Y.x]
    R --> N[X.Y.x moves to<br/>X.Y.2-beta]
    R --> M[X.Y.x merged<br/>into main]
```

What differs from a release of `main`:

| Step | Release `X.Y` | Patch release `X.Y.Z` |
|---|---|---|
| branch | `main` | `X.Y.x` |
| Backlog milestone | `X.Y`, checked on `main` | `X.Y.Z`, checked on `X.Y.x` |
| push | `main` and the tag `X.Y` | `X.Y.x` and the tag `X.Y.Z` |
| next beta | `X.(Y+1).0-beta` on `main`, with its Backlog milestone | `X.Y.(Z+1)-beta` on `X.Y.x`, without a milestone |
| afterwards | nothing | `X.Y.x` is merged into `main` (step 8) |

The Backlog board lives on `main`:

- The milestone `X.Y.Z` is created on `main` when the user asks for the patch version (`backlog milestone add X.Y.Z`). The script never creates it.
- The tasks of the milestone are set to Done on `main`.
- Before the release, the board of `main` is copied to the branch: on `X.Y.x`, `git checkout main -- backlog`, committed alone (`docs:`). The script then checks the milestone on the branch.

The branch needs a `release.sh` and a `release.yml` that know the patch releases. A tag older than them does not carry them: their commit is then brought to the branch with `git cherry-pick`.

### Creating the patch branch

```bash
./release.sh branch X.Y [--skip-checks | --no-commit]
```

1. The script stops when the working tree has a change, or when the tag `X.Y` does not exist locally.
2. It creates the branch `X.Y.x` from the tag `X.Y` and switches to it. If the branch already exists, it must be the current branch.
3. It requires the version `X.Y.0` in the files.
4. It sets `X.Y.1-beta` in the files of step 2 of the procedure.
5. It runs the checks.
6. It commits `update: version X.Y.1-beta`. The commit stays local.

`--no-commit` stops after the version change.

## The `release.sh` script

`release.sh` sits at the root of the repository. It runs from WSL every mechanical step of the procedure below. Its checks are blocking. It asks for a confirmation before the push.

- The version given chooses the branch: `X.Y` is released from `main`, `X.Y.Z` from `X.Y.x`.
- In the commands below, `X.Y` stands for either form, except for `branch`, which takes the tag `X.Y`.
- The documentation of the version is step 1: README title and history, version history entry, release note, Backlog tasks of the milestone set to Done. It is written beforehand, from the commits. The script checks it but does not write it.
- It needs the `backlog` CLI (Backlog.md) on the `PATH`.
- It needs `python3` for `tools/doc_links.py`, the check of the links of the identifiers.

```bash
./release.sh X.Y [options]                       # the whole release, then the next beta (options of the commands below)
./release.sh prepare X.Y [--skip-checks]         # step 1 checked, step 2, PDF of the user guide, step 3
./release.sh publish X.Y [--yes] [--no-watch]    # step 4 (commit, tag, confirmation, push), step 5
./release.sh beta X.Y [--next-major] [--skip-checks | --no-commit]   # step 7, committed, never pushed
./release.sh branch X.Y [--skip-checks | --no-commit]                # patch branch X.Y.x at X.Y.1-beta, committed, never pushed
```

### `prepare`

It refuses:

- a branch other than the branch of the release (`main`, or `X.Y.x` for a patch release);
- a change outside `README.md`, `CLAUDE.md`, `llm.md`, `doc/` and `backlog/`;
- a tag that already exists, locally or on the remote;
- a missing or empty release note;
- a version history without `## X.Y`;
- a README whose title is not `# D2R Save Manager — vX.Y`;
- a README whose history does not start with `### X.Y`, or keeps more than three versions;
- an identifier of the documentation that is not a link to its definition, an error code of the contract that `api.md` does not define, or a key of `settings.json` that `configuration.md` does not define. `python3 tools/doc_links.py` lists the problems (see [documentation.md](documentation.md#links-of-the-identifiers));
- a missing Backlog milestone of the version, on the branch of the release;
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

1. It checks the version of every file and the milestone again. The release does not archive the milestone. An archived milestone disappears from `backlog browser`. The milestones of older releases are archived by hand, with `backlog milestone archive X.Y`.
2. It commits `release: D2R Save Manager vX.Y`: version files, `Cargo.lock`, PDF, the documents modified and `backlog/`.
3. It tags `X.Y`.
4. It shows the number of commits since the previous tag.
5. It asks `Push now? [y/N]`. With `--yes`, there is no question.
   - If the push is declined, it stops. The commit and the tag stay local. It prints the commands to push them or to undo them.
6. It pushes the branch of the release and the tag.
7. Once pushed, it follows `release.yml` with `gh` and prints the link of the release. With `--no-watch`, it does not follow the workflow.
   - A failed workflow ends the script with the code 2.
8. After a patch release, it prints a reminder to merge `X.Y.x` into `main` (step 8).

### `beta`

1. It refuses a branch other than the branch of the release, and any change in the working tree.
2. It requires the version of the release in the files.
3. It sets the next beta:

   | After | Next beta | Backlog milestone | Commit |
   |---|---|---|---|
   | a release of `main` | `X.(Y+1).0-beta` | `X.(Y+1)` | `update: version X.(Y+1)-beta`, with `backlog/` |
   | a release of `main`, with `--next-major` | `(X+1).0.0-beta` | `(X+1).0` | `update: version (X+1).0-beta`, with `backlog/` |
   | a patch release | `X.Y.(Z+1)-beta` | none | `update: version X.Y.(Z+1)-beta` |

   After a patch release, `--next-major` is refused.
4. It creates the Backlog milestone of the table when it does not exist.
5. It runs the checks.
6. It makes the commit of the table. The commit stays local.

`--no-commit` stops after the version change.

### Guard of the version files

Before the bump, the script looks for the beta version in every tracked text file. This version is `X.Y.0-beta` on `main` and `X.Y.Z-beta` on a patch branch. Each file that carries it must be one the script updates.

- Not searched:
  - `doc/versions/`;
  - `README.md`;
  - the archived documents `doc/archive/`, which are never updated;
  - the Backlog board `backlog/`, whose tasks quote versions.
- A beta version quoted as an example in code or documentation uses a past version (`0.9.0-beta`). That way it never matches.
- A new file may carry the beta version, for example another manifest, or an installer that stops reading `Cargo.toml`. Such a file stops the release, and the script prints its name. Add it to `VERSION_FILES` and `set_version` of the script, and to the table of step 2.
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

The steps describe a release `X.Y` of `main`. For a patch release:

- read `X.Y.x` instead of `main`, and `X.Y.Z` instead of `X.Y`;
- [Patch releases](#patch-releases) lists what differs;
- step 8 is added. It only applies to a patch release.

Before starting:
- the working tree of the branch of the release is clean;
- only finished tasks go in. A task is finished when the runner has confirmed its final green;
- work in progress stays out and is reported to the user.

### 1. Documentation

1. **README title**: `# D2R Save Manager — vX.Y`.
2. **Version history**:
   - an entry `## X.Y` goes at the top of [version-history.md](../versions/version-history.md). It summarises every commit since the previous tag (`git log --oneline <previous tag>..HEAD`). It covers visible changes, API, configuration, fixes, CI and tests (counts);
   - the README gets the text of the release note of the version (item 3 below), not the full entry. This text goes as `### X.Y` at the top of the README's "Version history" section. Its `## New features` and `## Bug fixes` headings are written in bold;
   - the README keeps only the last three versions: the oldest one is removed from it.
3. **Release note**: write a file `doc/versions/release-notes/X.Y.md`, named after the tag. It becomes the note of the GitHub release, which its users read.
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
6. **User guide as a PDF**: after the version bump (step 2), run `npm run user-guide:pdf` in `frontend/`. It regenerates `frontend/public/user-guide.pdf`. The title page of the PDF carries the version. The PDF is committed with the release (see [development.md](development.md)).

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

No golden file depends on the version. The replay records the `version` field of the status as `dev`, and the `build` field of the scans as `1-dev`.

### 3. Full check

Every run goes through the runners. Their green report is mandatory before the commit.

1. `cargo xtask verify --without-mutants` (rust-test-runner).
   - The full mutation run is disabled for releases for now.
   - The mutations of each increment's diff remain the mutation check.
2. `npm run test:coverage`, then `npm run build` (frontend-test-runner).
   - Run them alone. While the Rust gates load the machine, a front-end test run can fail on timing tests.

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
   - the release note `doc/versions/release-notes/X.Y.md` must exist and not be empty, unless the release already exists. An existing release keeps its note.
2. **`ci`**: `ci.yml` is called with `mutations: false`. It runs the front end on Ubuntu and `cargo xtask verify --without-mutants` on Windows. This is the only check of the release commit. For a release of `main`, the push of that commit to `main` also starts a CI run, but that run skips its jobs. The push of a patch branch starts no CI run.
3. **`windows`**: builds the setup on `windows-latest`:
   - Rust toolchain named by the `channel` of `backend/rust-toolchain.toml`;
   - `cargo-about` 0.9.3;
   - Node 22;
   - Inno Setup;
   - `installer/windows/build.sh`.
4. **`publish`**: creates the GitHub release `D2R Save Manager X.Y`. It attaches the setup and uses the release note of the version as its note. If the release already exists, the setup replaces the previous file and the note stays as it is.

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
| in `publish` | run the workflow again (`gh run rerun <id> --failed`). It completes the existing release instead of creating a second one |

**Failure before `publish`**:

1. Fix the cause on `main` (commit, runners).
2. Publish the same tag again from the Actions tab: `Release` › `Run workflow`, input `tag` = `X.Y` (`workflow_dispatch`).

A workflow run by hand takes its workflow file from the branch chosen in `Run workflow`. That branch is `main` by default. For a patch release, choose `X.Y.x`. The code it builds comes from the tag, `installer/windows/build.sh` included.

- A fix of `release.yml` is therefore enough.
- A fix of the code or of the build script needs a new tagged commit. There are two ways:
  - a new version, a patch release `X.Y.1` (see [Patch releases](#patch-releases));
  - only with the user's agreement, delete the tag `X.Y` and push it again on the fixed commit.

### 7. Next beta version

Once the push of `main` and of the tag is done, `main` moves to the beta of the next version:

- `X.(Y+1).0-beta` (after `1.2`: `1.3.0-beta`);
- or `(X+1).0.0-beta`, if the release request asked to move to the next major version afterwards (after `1.2`: `2.0.0-beta`).

After a patch release `X.Y.Z`, the branch `X.Y.x` moves to `X.Y.(Z+1)-beta` instead (after `1.2.1`: `1.2.2-beta`). `main` keeps its own beta.

1. the files of the table of step 2 get the version `X.(Y+1).0-beta`, written the same way in each one. `cargo.exe update --workspace --offline` refreshes `Cargo.lock`. The two `openapi.yaml` stay identical;
2. not changed: the README title, the version history, the release notes and the PDF of the user guide, which keep the last released version;
3. the runners check it (`cargo xtask verify --without-mutants`, then `npm run test:coverage` and `npm run build`);
4. commit on `main`: `update: version X.(Y+1)-beta`. It is pushed only on an explicit request, like any other commit. The next release request starts from it.

Then report to the user, with the release link, the new beta version and the documents modified.

### 8. Merge of a patch branch into `main`

This step only applies after a patch release. It brings the fixes of `X.Y.x` into `main`.

1. On `main`: `git merge --no-ff X.Y.x`.
2. Conflicts are expected where both branches carry a version:

   | File | What `main` keeps |
   |---|---|
   | the version files of step 2 | its own beta version |
   | `README.md`, title | `vX.Y.Z`, unless `main` has already published a later version: it then keeps its own title |
   | `README.md`, version history | the note `### X.Y.Z` in the order of the versions, and only the last three versions |
   | `doc/versions/version-history.md`, `doc/versions/release-notes/` | its own entries and notes, plus those of `X.Y.Z` |
   | `frontend/public/user-guide.pdf` | the PDF of `X.Y.x` when the user guide is the same on both branches. Otherwise the PDF is regenerated on `main` (`npm run user-guide:pdf`), and its title page carries the beta of `main` until the next release |
   | `backlog/` | its own board |
   | `doc/development/testing.md` | the figures given by the runners on the merged result |

3. The runners check the merged result (`cargo xtask verify --without-mutants`, then `npm run test:coverage` and `npm run build`).
4. The merge is committed. It is pushed only on an explicit request, like any other commit of `main`.

## After the release

- **Pending phrases**: update the documents that announced the release as pending (`release.yml` "has not run yet", "first release on request"…).
- **Installation**: the user installs the setup themselves. Its manual test procedure is [installer-manual-test.md](../procedures/installer-manual-test.md). It runs on a test account. Never run the setup on the user's machine without their consent. It installs the real application, launched at logon, on port 8080 by default.
