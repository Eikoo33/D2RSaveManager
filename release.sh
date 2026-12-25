#!/usr/bin/env bash
# Automates the mechanical steps of a release (doc/development/release.md), from WSL: a release X.Y on `main`,
# a patch release X.Y.Z on its branch `X.Y.x` (created from the tag X.Y by the command `branch`).
# The documentation of the version (README title and history, version-history.md entry, release note
# doc/versions/release-notes/<tag>.md, Backlog tasks of the milestone X.Y set to Done) is written beforehand: the script
# checks it, it does not write it. After a release of main it creates the next Backlog milestone; published milestones
# stay active, so that `backlog browser` keeps showing them (an archived milestone disappears from it).
#
# Usage (VERSION is X.Y on main, X.Y.Z on the branch X.Y.x):
#   ./release.sh VERSION [options]          the whole release: prepare, checks, publish, then the next beta
#   ./release.sh prepare VERSION [options]  checks the documentation, bumps the version, Cargo.lock, user guide PDF
#   ./release.sh publish VERSION [options]  commit "release: …", tag, confirmation, push of the branch and of the tag, workflow followed
#   ./release.sh beta VERSION [options]     next beta version after the release, committed (never pushed)
#   ./release.sh branch X.Y [options]       patch branch X.Y.x created from the tag X.Y, at version X.Y.1-beta, committed (never pushed)
# Options:
#   --skip-checks   do not run cargo xtask verify --without-mutants, npm run test:coverage, npm run build
#                   (the checks are then run separately, by the test runners when Claude makes the release)
#   --yes           push without asking for confirmation
#   --no-watch      do not follow the release.yml workflow after the push
#   --next-major    the next beta is (X+1).0.0-beta instead of X.(Y+1).0-beta (release of main only)
#   --no-commit     beta and branch only: bump the version without checks nor commit (checks and commit done separately)
# Variables: RELEASE_REMOTE (push target, git@github.com:Eikoo33/D2RSaveManager.git by default),
#            RELEASE_TRAILER (line appended to the commit messages, for example a Co-Authored-By line).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
REMOTE="${RELEASE_REMOTE:-git@github.com:Eikoo33/D2RSaveManager.git}"

die() { echo "✗ $*" >&2; exit 1; }
step() { echo "▸ $*"; }
usage() { sed -n '8,21p' "$0" | sed 's/^# \{0,1\}//'; exit "${1:-0}"; }

# ---- Arguments ----
COMMAND=all TAG="" CHECKS=1 YES=0 WATCH=1 MAJOR=0 COMMIT=1
case "${1:-}" in
  prepare|publish|beta|branch) COMMAND="$1"; shift ;;
  -h|--help|"") usage 0 ;;
esac
for arg in "$@"; do
  case "$arg" in
    --skip-checks) CHECKS=0 ;;
    --yes) YES=1 ;;
    --no-watch) WATCH=0 ;;
    --next-major) MAJOR=1 ;;
    --no-commit) COMMIT=0 ;;
    -h|--help) usage 0 ;;
    -*) die "unknown option: $arg" ;;
    *) [ -z "$TAG" ] || die "one version only: $TAG, $arg"; TAG="$arg" ;;
  esac
done
[ -n "$TAG" ] || usage 1
[[ "$TAG" =~ ^([0-9]+)\.([0-9]+)(\.([0-9]+))?$ ]] || die "version $TAG: expected X.Y or X.Y.Z"
MAJ="${BASH_REMATCH[1]}" MIN="${BASH_REMATCH[2]}" PATCH="${BASH_REMATCH[4]}"
VERSION="$MAJ.$MIN.${PATCH:-0}"   # tag 1.4 → version 1.4.0; tag 1.4.1 → 1.4.1
PATCH_BRANCH="$MAJ.$MIN.x"
if [ "$COMMAND" = branch ]; then
  # branch X.Y: the patch branch X.Y.x starts at X.Y.1-beta
  [ -z "$PATCH" ] || die "branch $TAG: expected X.Y, the tag the patch branch is created from"
  [ "$MAJOR" = 0 ] || die "--next-major does not apply to a patch branch"
  BRANCH="$PATCH_BRANCH" BETA_SHORT="$MAJ.$MIN.1" BETA="$MAJ.$MIN.1-beta"
elif [ -n "$PATCH" ]; then
  # patch release X.Y.Z: made from the branch X.Y.x, which then moves to X.Y.(Z+1)-beta
  [ "$PATCH" != 0 ] || die "version $TAG: the release X.Y.0 is tagged $MAJ.$MIN, on main"
  [ "$MAJOR" = 0 ] || die "--next-major does not apply to a patch release"
  BRANCH="$PATCH_BRANCH" BETA_SHORT="$MAJ.$MIN.$((PATCH + 1))" BETA="$MAJ.$MIN.$((PATCH + 1))-beta"
else
  BRANCH=main
  if [ "$MAJOR" = 1 ]; then BETA_SHORT="$((MAJ + 1)).0"; else BETA_SHORT="$MAJ.$((MIN + 1))"; fi
  BETA="$BETA_SHORT.0-beta"
fi

# ---- Tools: Node.js in ~/.local/opt, cargo.exe from the Windows profile, gh in ~/.local/opt/gh ----
OPT="$HOME/.local/opt"
for d in "$OPT"/node-v*; do [ -x "$d/bin/node" ] && PATH="$d/bin:$PATH"; done
[ -x "$OPT/gh/bin/gh" ] && PATH="$OPT/gh/bin:$PATH"
if ! command -v cargo.exe >/dev/null; then
  PROFILE="$(wslpath "$(cmd.exe /c 'echo %USERPROFILE%' 2>/dev/null | tr -d '\r')")"
  PATH="$PROFILE/.cargo/bin:$PATH"
fi
export PATH
command -v cargo.exe >/dev/null || die "cargo.exe not found (install rustup under Windows)"
command -v node >/dev/null || die "Node.js not found"
command -v python3 >/dev/null || die "python3 not found (tools/doc_links.py needs it)"
command -v backlog >/dev/null || die "backlog not found (the Backlog.md CLI, npm install -g backlog.md)"

cd "$ROOT"
VERSION_FILES=(backend/Cargo.toml backend/Cargo.lock frontend/package.json frontend/package-lock.json
  doc/technical/openapi.yaml backend/testdata/openapi.yaml)
PDF=frontend/public/user-guide.pdf

# ---- Helpers ----
current_version() { sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' backend/Cargo.toml; }

# Every file of the working tree that differs from HEAD (modified, added, deleted or untracked)
changed_files() { git status --porcelain --untracked-files=all | sed 's/^...//; s/.* -> //'; }

# Fails when a change lies outside the paths given (glob patterns)
only_changes_in() {
  local file pattern ok bad=()
  while IFS= read -r file; do
    [ -n "$file" ] || continue
    ok=0
    for pattern in "$@"; do
      # shellcheck disable=SC2053
      [[ "$file" == $pattern ]] && { ok=1; break; }
    done
    [ "$ok" = 1 ] || bad+=("$file")
  done < <(changed_files)
  [ "${#bad[@]}" = 0 ] || die "changes outside the release, commit or set them aside first: ${bad[*]}"
}

# A release X.Y is made from main, a patch release X.Y.Z from its branch X.Y.x
require_branch() {
  local current
  current="$(git rev-parse --abbrev-ref HEAD)"
  [ "$current" = "$BRANCH" ] || die "the release $TAG is made from $BRANCH (current branch: $current)"
}

# Every tracked text file that carries the version must be one release.sh updates: a new one (another
# manifest, an installer that stops reading Cargo.toml…) stops the release until it is added to
# VERSION_FILES, set_version and doc/development/release.md (step 2). Binary files (the PDF) are left out.
# Only run on a beta version (prepare): X.Y.Z-beta is distinctive, while X.Y.Z also appears as an example
# in code and documents, and as the version of dependencies in the lockfiles.
check_version_files() {
  local v="$1" file known bad=()
  while IFS= read -r file; do
    known=0
    for f in "${VERSION_FILES[@]}"; do [ "$file" = "$f" ] && { known=1; break; }; done
    [ "$known" = 1 ] || bad+=("$file")
  done < <(git grep -l -I -F "$v" -- . ':!doc/versions' ':!doc/archive' ':!backlog' ':!README.md' || true)
  [ "${#bad[@]}" = 0 ] || die "version $v also found in ${bad[*]}: release.sh does not update it; add it to VERSION_FILES and set_version, and to step 2 of doc/development/release.md"
}

set_version() {
  local v="$1" old
  old="$(current_version)"
  [[ "$old" == *-beta ]] && check_version_files "$old"
  step "Version $v in Cargo.toml, package.json, package-lock.json and both openapi.yaml"
  sed -i '/^\[workspace.package\]/,/^\[/s/^version = ".*"$/version = "'"$v"'"/' backend/Cargo.toml
  node -e '
    const fs = require("fs"), v = process.argv[1];
    for (const f of ["frontend/package.json", "frontend/package-lock.json"]) {
      const text = fs.readFileSync(f, "utf8"), json = JSON.parse(text);
      json.version = v;
      if (json.packages && json.packages[""]) json.packages[""].version = v;
      fs.writeFileSync(f, JSON.stringify(json, null, 2) + (text.endsWith("\n") ? "\n" : ""));
    }' "$v"
  sed -i '0,/^  version: .*$/s//  version: '"$v"'/' doc/technical/openapi.yaml
  sed -i '0,/^  version: .*$/s//  version: '"$v"'/' backend/testdata/openapi.yaml
  step "Cargo.lock refreshed (cargo update --workspace --offline)"
  (cd backend && cargo.exe update --workspace --offline)
  check_version "$v"
  if [[ "$old" == *-beta ]] && git grep -q -I -F "$old" -- "${VERSION_FILES[@]}"; then
    die "version $old still present in: $(git grep -l -I -F "$old" -- "${VERSION_FILES[@]}" | paste -sd' ' -)"
  fi
}

check_version() {
  local v="$1" f
  [ "$(current_version)" = "$v" ] || die "backend/Cargo.toml: version $(current_version), expected $v"
  for f in frontend/package.json frontend/package-lock.json; do
    node -e '
      const j = require(require("path").resolve(process.argv[1])), v = process.argv[2];
      if (j.version !== v || (j.packages && j.packages[""] && j.packages[""].version !== v)) process.exit(1);' "$f" "$v" \
      || die "$f: version different from $v"
  done
  grep -q "^  version: $v\$" doc/technical/openapi.yaml || die "doc/technical/openapi.yaml: info.version different from $v"
  cmp -s doc/technical/openapi.yaml backend/testdata/openapi.yaml || die "the two openapi.yaml differ"
  grep -A2 '^name = "d2r-server"' backend/Cargo.lock | grep -q "^version = \"$v\"\$" \
    || die "backend/Cargo.lock: d2r-server is not at $v"
}

# The ID (m-N) of the Backlog milestone titled exactly $1, from the file names of backlog/milestones/ (m-N - <title>.md);
# empty when there is none. `backlog task list -m` matches the closest title, so the ID is looked up first.
milestone_id() {
  local f
  for f in backlog/milestones/m-*" - $1.md"; do
    [ -e "$f" ] && { basename "$f" | sed 's/ - .*//'; return; }
  done
  # without it, the failed test above is the result, and `set -e` stops the caller silently
  return 0
}

# Every task of the milestone of the release is Done. The Backlog lives on main: before a patch release, the Backlog
# commits of main are merged into the branch X.Y.x, so that its milestone X.Y.Z is checked there too.
check_milestone() {
  local id left
  id="$(milestone_id "$TAG")"
  if [ -z "$id" ]; then
    [ "$BRANCH" = main ] || die "no Backlog milestone \"$TAG\" on $BRANCH: copy the board of main first (git checkout main -- backlog, committed alone)"
    die "no Backlog milestone \"$TAG\" (backlog milestone list --plain)"
  fi
  step "Backlog milestone $TAG ($id): every task Done"
  left="$(backlog task list -m "$id" --exclude-status Done --count)"
  if [ "$left" != 0 ]; then
    backlog task list -m "$id" --exclude-status Done --plain >&2
    die "$left task(s) of the milestone $TAG are not Done: finish them or move them to the next milestone (backlog task edit TASK-n -m <milestone>)"
  fi
}

run_checks() {
  if [ "$CHECKS" = 0 ]; then
    step "Checks skipped (--skip-checks): run them before the commit"
    return
  fi
  step "Check: cargo xtask verify --without-mutants"
  (cd backend && cargo.exe xtask verify --without-mutants)
  step "Check: npm run test:coverage"
  (cd frontend && npm run test:coverage)
  step "Check: npm run build"
  (cd frontend && npm run build)
}

trailer() { [ -z "${RELEASE_TRAILER:-}" ] || printf '\n%s\n' "$RELEASE_TRAILER"; }

checks_line() {
  if [ "$CHECKS" = 1 ]; then
    echo "- Checks: cargo xtask verify --without-mutants, npm run test:coverage and npm run build passed (release.sh)"
  fi
}

# ---- prepare ----
prepare() {
  require_branch
  only_changes_in README.md CLAUDE.md llm.md 'doc/*' 'backlog/*'
  git rev-parse -q --verify "refs/tags/$TAG" >/dev/null && die "the tag $TAG already exists locally"
  if git ls-remote --exit-code --tags "$REMOTE" "refs/tags/$TAG" >/dev/null 2>&1; then
    die "the tag $TAG already exists on $REMOTE"
  fi

  step "Documentation of $TAG"
  local note="doc/versions/release-notes/$TAG.md"
  [ -s "$note" ] || die "$note is missing or empty (release note, see doc/development/release.md)"
  grep -q "^## $TAG\$" doc/versions/version-history.md || die "doc/versions/version-history.md has no entry \"## $TAG\""
  [ "$(head -1 README.md)" = "# D2R Save Manager — v$TAG" ] || die "README.md: the title is not \"# D2R Save Manager — v$TAG\""
  local history
  history="$(sed -n '/^## Version history/,/^## /p' README.md | grep '^### ' || true)"
  [ "$(head -1 <<<"$history")" = "### $TAG" ] || die "README.md: the version history does not start with \"### $TAG\""
  [ "$(wc -l <<<"$history")" -le 3 ] || die "README.md: the version history keeps the last three versions only"
  python3 tools/doc_links.py || die "the links of the identifiers of the documentation are not in step: see the lines above (python3 tools/doc_links.py --fix adds the missing links; an error code or a setting key gets its anchor by hand, see doc/development/documentation.md)"
  check_milestone

  set_version "$VERSION"
  step "User guide PDF (version $VERSION on its title page)"
  (cd frontend && npm run user-guide:pdf)
}

# ---- publish ----
publish() {
  require_branch
  check_version "$VERSION"
  only_changes_in README.md CLAUDE.md llm.md 'doc/*' 'backlog/*' "${VERSION_FILES[@]}" "$PDF"
  [ -s "doc/versions/release-notes/$TAG.md" ] || die "doc/versions/release-notes/$TAG.md is missing or empty"
  git rev-parse -q --verify "refs/tags/$TAG" >/dev/null && die "the tag $TAG already exists locally"
  check_milestone

  local previous docs
  previous="$(git describe --tags --abbrev=0 2>/dev/null || true)"
  git add -- "${VERSION_FILES[@]}" "$PDF" README.md CLAUDE.md llm.md doc backlog
  docs="$(git diff --cached --name-only -- README.md CLAUDE.md llm.md doc | { grep -v "^doc/technical/openapi.yaml$" || true; } | paste -sd, - | sed 's/,/, /g')"
  step "Commit \"release: D2R Save Manager v$TAG\""
  git commit -q -F - <<EOF
release: D2R Save Manager v$TAG

- Version $VERSION: backend/Cargo.toml and Cargo.lock, frontend/package.json and package-lock.json, both openapi.yaml
- User guide: version $VERSION on its title page, PDF regenerated
- Documents: ${docs:-none}
$(checks_line)
$(trailer)
EOF
  git tag "$TAG"

  echo
  echo "Release $TAG (version $VERSION), commit $(git rev-parse --short HEAD) tagged $TAG."
  if [ -n "$previous" ]; then
    echo "Commits since $previous: $(git rev-list --count "$previous..HEAD")"
  fi
  echo "Pushing $BRANCH and the tag $TAG to $REMOTE publishes the GitHub release."
  if [ "$YES" = 0 ]; then
    local answer
    read -r -p "Push now? [y/N] " answer
    if [[ ! "$answer" =~ ^[yYoO]$ ]]; then
      echo "Not pushed. To push later: git push $REMOTE $BRANCH $TAG"
      echo "To undo: git tag -d $TAG && git reset --hard HEAD~1"
      exit 1
    fi
  fi
  step "Push of $BRANCH and of the tag $TAG"
  git push "$REMOTE" "$BRANCH" "$TAG"
  watch_workflow
  if [ "$BRANCH" != main ]; then
    echo "Patch release: merge $BRANCH into main afterwards (doc/development/release.md, step 8)."
  fi
}

watch_workflow() {
  [ "$WATCH" = 1 ] || return 0
  command -v gh >/dev/null || { echo "gh not found: follow the release.yml workflow on GitHub"; return 0; }
  step "Following release.yml"
  local id="" i
  for i in $(seq 1 30); do
    id="$(gh run list --workflow release.yml --limit 5 --json databaseId,headBranch \
      --jq ".[] | select(.headBranch == \"$TAG\") | .databaseId" 2>/dev/null | head -1 || true)"
    [ -n "$id" ] && break
    sleep 5
  done
  [ -n "$id" ] || { echo "No release.yml run found for $TAG: look at the Actions tab"; WORKFLOW_FAILED=1; return 0; }
  if gh run watch "$id" --exit-status; then
    gh release view "$TAG" --json url --jq .url || true
  else
    echo "✗ release.yml failed (run $id): see doc/development/release.md, \"If the workflow fails\""
    WORKFLOW_FAILED=1
  fi
}

# ---- beta ----
beta() {
  require_branch
  only_changes_in
  [ "$(current_version)" = "$VERSION" ] || die "the next beta follows the release $VERSION (current version: $(current_version))"
  set_version "$BETA"
  # A patch version exists only on the user's request: no milestone is created for the next one
  if [ "$BRANCH" = main ] && [ -z "$(milestone_id "$BETA_SHORT")" ]; then
    step "Backlog milestone $BETA_SHORT created"
    backlog milestone add "$BETA_SHORT" -d "Next release ($BETA on main)." >/dev/null
  fi
  commit_beta
}

# Commits the beta version just set (checks first), or leaves it to the caller with --no-commit
commit_beta() {
  local milestone=""
  [ "$BRANCH" = main ] && milestone="- Backlog: milestone $BETA_SHORT"
  if [ "$COMMIT" = 0 ]; then
    step "Version $BETA set, not committed (--no-commit): run the checks, then commit \"update: version $BETA_SHORT-beta\"${milestone:+ with backlog/}"
    return
  fi
  run_checks
  git add -- "${VERSION_FILES[@]}"
  [ "$BRANCH" = main ] && git add -- backlog
  step "Commit \"update: version $BETA_SHORT-beta\" (not pushed)"
  git commit -q -F - <<EOF
update: version $BETA_SHORT-beta

- Version $BETA: backend/Cargo.toml and Cargo.lock, frontend/package.json and package-lock.json, both openapi.yaml
$milestone
$(checks_line)
$(trailer)
EOF
}

# ---- branch ----
# Patch branch X.Y.x: created from the tag X.Y when it does not exist yet, then set to X.Y.1-beta
branch() {
  only_changes_in
  git rev-parse -q --verify "refs/tags/$TAG" >/dev/null || die "the tag $TAG does not exist locally: a patch branch starts from it"
  if git rev-parse -q --verify "refs/heads/$BRANCH" >/dev/null; then
    require_branch
  else
    step "Branch $BRANCH created from the tag $TAG"
    git switch -q -c "$BRANCH" "$TAG"
  fi
  [ "$(current_version)" = "$VERSION" ] || die "the first beta of $BRANCH follows the release $VERSION (current version: $(current_version))"
  set_version "$BETA"
  commit_beta
}

WORKFLOW_FAILED=0
case "$COMMAND" in
  prepare) prepare; run_checks ;;
  publish) publish ;;
  beta) beta ;;
  branch) branch ;;
  all) prepare; run_checks; publish; beta ;;
esac
[ "$WORKFLOW_FAILED" = 0 ] || exit 2
echo "✓ Done ($COMMAND $TAG)."
