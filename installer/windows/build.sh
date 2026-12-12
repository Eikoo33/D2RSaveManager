#!/usr/bin/env bash
# Builds the Windows setup of the Rust backend: installer/dist/D2RSaveManager-setup-<version>.exe
#
# Run under WSL (cargo.exe through interoperability), or under Git Bash on Windows:
#   1. builds the backend (backend/target/release/d2r-save-manager.exe, without a console), the front end
#      (frontend/dist) and the licence notice of the embedded crates (backend/THIRD-PARTY-LICENSES.html, cargo about,
#      not versioned);
#   2. downloads MinGit (Git for Windows portable, for the commit / push of the saves: d2r.git);
#   3. prepares installer/build/stage: d2r-save-manager.exe, web/, git/ and the licences (LICENSE of the project,
#      LICENSE-*.txt of the game data, THIRD-PARTY-LICENSES.html), then checks it;
#   4. compiles installer/windows/D2RSaveManager.iss with ISCC.exe (Inno Setup 6).
# The setup version is the one of the Rust workspace (backend/Cargo.toml, [workspace.package]).
# Downloads (MinGit) are kept in installer/.cache.
# Variables: ISCC (path of ISCC.exe, else looked for in the Windows profiles), SKIP_BUILD=1 (keeps the
# executable, the front end and the notice already built).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
INST="$ROOT/installer"
CACHE="$INST/.cache"
STAGE="$INST/build/stage"
DIST="$INST/dist"
BACKEND="$ROOT/backend"
# the icon of the setup and the one embedded in the executables: two copies written by make_icon.py
ICON="$INST/windows/d2r-save-manager.ico"
EXE_ICON="$BACKEND/crates/d2r-server/icons/d2r-save-manager.ico"
# MinGit: Git for Windows portable, made to be embedded (git.exe, ssh.exe, sh). Version and SHA-256 of the
# official release (notes of https://github.com/git-for-windows/git/releases); change them together.
MINGIT_VERSION="2.56.1.2"
MINGIT_URL="https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/MinGit-$MINGIT_VERSION-64-bit.zip"
MINGIT_SHA256="e9a9cad9be796c049d2bf709aadb728d85615011675b8e0c67548bda66f30d28"
# licences of the game data (d2r-core holds them all: those of d2r-save, which embeds game data
# too, and LICENSE-d2data.txt for gems.txt and properties.txt)
GAME_LICENSES="$BACKEND/crates/d2r-core/donnees"

# Windows paths: wslpath under WSL, cygpath under Git Bash
if command -v wslpath >/dev/null; then
  winpath() { wslpath -w "$1"; }
  NATIVE=0
elif command -v cygpath >/dev/null; then
  winpath() { cygpath -w "$1"; }
  NATIVE=1
else
  echo "Neither wslpath nor cygpath: run this script under WSL or Git Bash (Windows)"; exit 1
fi

# cargo: the Windows one (cargo.exe of the Windows profiles under WSL); node: ~/.local/opt first (like start.sh)
for d in /mnt/c/Users/*/.cargo/bin; do [ -x "$d/cargo.exe" ] && PATH="$PATH:$d"; done
for d in "$HOME"/.local/opt/node-v*; do [ -x "$d/bin/node" ] && PATH="$d/bin:$PATH"; done
export PATH
if command -v cargo.exe >/dev/null; then CARGO=cargo.exe; else CARGO=cargo; fi
command -v "$CARGO" >/dev/null || { echo "cargo not found (Rust for Windows required)"; exit 1; }

ISCC="${ISCC:-}"
if [ -z "$ISCC" ]; then
  for f in /mnt/c/Users/*/AppData/Local/Programs/"Inno Setup 6"/ISCC.exe "/mnt/c/Program Files (x86)/Inno Setup 6/ISCC.exe" "/mnt/c/Program Files/Inno Setup 6/ISCC.exe" \
    "/c/Program Files (x86)/Inno Setup 6/ISCC.exe" "/c/Program Files/Inno Setup 6/ISCC.exe"; do
    [ -f "$f" ] && ISCC="$f" && break
  done
fi
[ -n "$ISCC" ] && [ -f "$ISCC" ] || { echo "ISCC.exe not found: install Inno Setup 6 (https://jrsoftware.org/isdl.php) or set ISCC"; exit 1; }

VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version = "\(.*\)"/\1/p}' "$BACKEND/Cargo.toml")"
[ -n "$VERSION" ] || { echo "No version in [workspace.package] of backend/Cargo.toml"; exit 1; }
echo "▸ Version $VERSION"
cmp -s "$ICON" "$EXE_ICON" || { echo "The two copies of d2r-save-manager.ico differ: run installer/windows/make_icon.py"; exit 1; }

# ---------------------------------------------------------------- 1. backend, front end, notice
if [ "${SKIP_BUILD:-0}" != 1 ]; then
  echo "▸ Building the backend…"
  (cd "$BACKEND" && "$CARGO" build --release --locked -p d2r-server)
  echo "▸ Building the licence notice…"
  (cd "$BACKEND" && "$CARGO" about generate --manifest-path crates/d2r-server/Cargo.toml --locked --fail \
    about.hbs -o THIRD-PARTY-LICENSES.html)
  echo "▸ Building the front end…"
  [ -d "$ROOT/frontend/node_modules" ] || (cd "$ROOT/frontend" && npm ci --no-audit --no-fund)
  (cd "$ROOT/frontend" && npm run build >/dev/null)
fi

# ---------------------------------------------------------------- 2. MinGit
mkdir -p "$CACHE"
MINGIT_ZIP="$CACHE/MinGit-$MINGIT_VERSION-64-bit.zip"
[ -f "$MINGIT_ZIP" ] || { echo "▸ Downloading MinGit $MINGIT_VERSION…"; curl -fSL -o "$MINGIT_ZIP.part" "$MINGIT_URL" && mv "$MINGIT_ZIP.part" "$MINGIT_ZIP"; }
echo "$MINGIT_SHA256  $MINGIT_ZIP" | sha256sum -c --quiet - || { echo "MinGit: unexpected SHA-256" >&2; rm -f "$MINGIT_ZIP"; exit 1; }

# ---------------------------------------------------------------- 3. files to install
echo "▸ Preparing the files…"
rm -rf "$STAGE"
mkdir -p "$STAGE" "$DIST"
cp "$BACKEND/target/release/d2r-save-manager.exe" "$STAGE/"
cp -r "$ROOT/frontend/dist" "$STAGE/web"
cp "$ROOT/LICENSE" "$BACKEND/THIRD-PARTY-LICENSES.html" \
  "$GAME_LICENSES"/LICENSE-*.txt "$STAGE/"
# MinGit in git/: python under WSL, Expand-Archive under Git Bash (no python on the Windows runner)
if command -v python3 >/dev/null && [ "$NATIVE" = 0 ]; then
  python3 -I -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])' "$MINGIT_ZIP" "$STAGE/git"
else
  powershell.exe -NoProfile -Command "Expand-Archive -LiteralPath '$(winpath "$MINGIT_ZIP")' -DestinationPath '$(winpath "$STAGE/git")'"
fi
# what the setup installs and the backend needs: a missing file stops the build here
for f in d2r-save-manager.exe web/index.html git/cmd/git.exe LICENSE THIRD-PARTY-LICENSES.html \
  LICENSE-d2s-rs.txt LICENSE-D2ItemToolkit.txt LICENSE-d2data.txt; do
  [ -s "$STAGE/$f" ] || { echo "Missing from the stage: $f" >&2; exit 1; }
done

# ---------------------------------------------------------------- 4. setup
echo "▸ Compiling the setup…"
# Git Bash would turn the "/Q", "/D…" options into paths: MSYS_NO_PATHCONV for ISCC only
MSYS_NO_PATHCONV=1 "$ISCC" /Q "/DAppVersion=$VERSION" "/DStageDir=$(winpath "$STAGE")" "/DOutputDir=$(winpath "$DIST")" \
  "$(winpath "$INST/windows/D2RSaveManager.iss")"
echo
echo "  ➜ $DIST/D2RSaveManager-setup-$VERSION.exe"
