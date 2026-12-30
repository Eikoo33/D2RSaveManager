#!/usr/bin/env bash
# Builds the Windows setup of the Rust backend: installer/dist/D2RSaveManager-setup-<version>.exe
#
# Run under WSL (cargo.exe through interoperability), or under Git Bash on Windows:
#   1. builds the backend (backend/target/release/d2r-save-manager.exe, without a console), the overlay
#      (backend/target/release/d2r-overlay.exe), the front end (frontend/dist) and the licence notice of the embedded crates (backend/THIRD-PARTY-LICENSES.html, cargo about,
#      not versioned);
#   2. prepares installer/build/stage: d2r-save-manager.exe, d2r-overlay.exe, web/ and the licences (LICENSE of the
#      project, LICENSE-*.txt of the game data, of the fonts and of the loader of WebView2, THIRD-PARTY-LICENSES.html), then checks it;
#   3. compiles installer/windows/D2RSaveManager.iss with ISCC.exe (Inno Setup 6).
# The setup version is the one of the Rust workspace (backend/Cargo.toml, [workspace.package]).
# Variables: ISCC (path of ISCC.exe, else looked for in the Windows profiles), SKIP_BUILD=1 (keeps the
# executables, the front end and the notice already built).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
INST="$ROOT/installer"
STAGE="$INST/build/stage"
DIST="$INST/dist"
BACKEND="$ROOT/backend"
# the icon of the setup and the one embedded in the executables: two copies written by make_icon.py
ICON="$INST/windows/d2r-save-manager.ico"
EXE_ICON="$BACKEND/crates/d2r-server/icons/d2r-save-manager.ico"
# licences of the game data (d2r-core holds them all: those of d2r-game-data, which embeds game data
# too, and LICENSE-d2data.txt for the values of the Reign of the Warlock tables and for gems.txt,
# properties.txt and experience.txt)
GAME_LICENSES="$BACKEND/crates/d2r-core/donnees"
# licences of the two fonts shipped with the front end (SIL Open Font License 1.1), kept next to the font files
FONTS="$ROOT/frontend/src/assets/fonts"
# licence of the loader of WebView2 (BSD 3-Clause, Microsoft): the crate webview2-com-sys links it into the overlay,
# but does not carry its text, so cargo about cannot find it
WEBVIEW2_LICENSE="$INST/windows/LICENSE-WebView2Loader.txt"

# Windows paths: wslpath under WSL, cygpath under Git Bash
if command -v wslpath >/dev/null; then
  winpath() { wslpath -w "$1"; }
elif command -v cygpath >/dev/null; then
  winpath() { cygpath -w "$1"; }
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
  (cd "$BACKEND" && "$CARGO" build --release --locked -p d2r-server -p d2r-overlay)
  echo "▸ Building the licence notice…"
  # from the overlay: it depends on d2r-server, so its crates include those of both executables
  (cd "$BACKEND" && "$CARGO" about generate --manifest-path crates/d2r-overlay/Cargo.toml --locked --fail \
    about.hbs -o THIRD-PARTY-LICENSES.html)
  echo "▸ Building the front end…"
  [ -d "$ROOT/frontend/node_modules" ] || (cd "$ROOT/frontend" && npm ci --no-audit --no-fund)
  (cd "$ROOT/frontend" && npm run build >/dev/null)
fi

# ---------------------------------------------------------------- 2. files to install
echo "▸ Preparing the files…"
rm -rf "$STAGE"
mkdir -p "$STAGE" "$DIST"
cp "$BACKEND/target/release/d2r-save-manager.exe" "$BACKEND/target/release/d2r-overlay.exe" "$STAGE/"
cp -r "$ROOT/frontend/dist" "$STAGE/web"
cp "$ROOT/LICENSE" "$BACKEND/THIRD-PARTY-LICENSES.html" \
  "$GAME_LICENSES"/LICENSE-*.txt "$WEBVIEW2_LICENSE" "$STAGE/"
# the installed name says what the text is: LICENSE-<font>.txt, taken by the LICENSE-*.txt line of the .iss
cp "$FONTS/cinzel-OFL.txt" "$STAGE/LICENSE-Cinzel.txt"
cp "$FONTS/sourcesans3-OFL.txt" "$STAGE/LICENSE-SourceSans3.txt"
# what the setup installs and the application needs: a missing file stops the build here
for f in d2r-save-manager.exe d2r-overlay.exe web/index.html web/overlay.html LICENSE THIRD-PARTY-LICENSES.html \
  LICENSE-d2s-rs.txt LICENSE-D2ItemToolkit.txt LICENSE-d2data.txt \
  LICENSE-Cinzel.txt LICENSE-SourceSans3.txt LICENSE-WebView2Loader.txt; do
  [ -s "$STAGE/$f" ] || { echo "Missing from the stage: $f" >&2; exit 1; }
done

# ---------------------------------------------------------------- 3. setup
echo "▸ Compiling the setup…"
# Git Bash would turn the "/Q", "/D…" options into paths: MSYS_NO_PATHCONV for ISCC only
MSYS_NO_PATHCONV=1 "$ISCC" /Q "/DAppVersion=$VERSION" "/DStageDir=$(winpath "$STAGE")" "/DOutputDir=$(winpath "$DIST")" \
  "$(winpath "$INST/windows/D2RSaveManager.iss")"
echo
echo "  ➜ $DIST/D2RSaveManager-setup-$VERSION.exe"
