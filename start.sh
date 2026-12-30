#!/usr/bin/env bash
# Starts the Rust backend from WSL, on the user's real data (saves folder and data folder of the
# installed application), and serves the built front end on http://127.0.0.1:$D2R_PORT.
# Builds what is missing or out of date first: the Rust release build (cargo is incremental) and the
# front end (npm ci if node_modules is missing, npm run build if dist is missing or older than the sources).
# Variables: D2R_SAVES_DIR (saves folder, Windows path), D2R_PORT (default 8080), REBUILD=1 (rebuild the front end),
# D2R_OVERLAY=1 (also build the overlay and put it beside the server: start-overlay.sh sets it).
# Extra arguments are passed to the server (for example --d2r.settings-file=C:\\tmp\\settings.json --d2r.tray=false).
# The server runs in the foreground, in a console: Ctrl+C stops it cleanly.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
RUN="$ROOT/.run"
mkdir -p "$RUN"

# Tools: Node.js installed in ~/.local/opt first; cargo.exe from the Windows user's profile
OPT="$HOME/.local/opt"
for d in "$OPT"/node-v*; do [ -x "$d/bin/node" ] && PATH="$d/bin:$PATH"; done
if ! command -v cargo.exe >/dev/null; then
  PROFILE="$(wslpath "$(cmd.exe /c 'echo %USERPROFILE%' 2>/dev/null | tr -d '\r')")"
  PATH="$PROFILE/.cargo/bin:$PATH"
fi
export PATH
command -v cargo.exe >/dev/null || { echo "cargo.exe not found (install rustup under Windows)"; exit 1; }
command -v npm >/dev/null || { echo "Node.js not found"; exit 1; }

D2R_PORT="${D2R_PORT:-8080}"

echo "▸ Building the backend (cargo build --release)…"
PACKAGES=(-p d2r-server)
[ "${D2R_OVERLAY:-}" = 1 ] && PACKAGES+=(-p d2r-overlay)
(cd "$ROOT/backend" && cargo.exe build --release --locked "${PACKAGES[@]}")

DIST="$ROOT/frontend/dist"
if [ ! -d "$ROOT/frontend/node_modules" ]; then
  echo "▸ Installing the front-end dependencies…"
  (cd "$ROOT/frontend" && npm ci --no-audit --no-fund)
fi
if [ "${REBUILD:-0}" = 1 ] || [ ! -f "$DIST/index.html" ] \
  || [ -n "$(find "$ROOT/frontend/src" "$ROOT/frontend/public" "$ROOT/frontend/index.html" \
    "$ROOT/frontend/overlay.html" "$ROOT/frontend/package.json" "$ROOT/frontend/vite.config.ts" \
    "$ROOT/frontend/vite.overlay.config.ts" -newer "$DIST/index.html" -print -quit)" ]; then
  echo "▸ Building the front end (npm run build)…"
  (cd "$ROOT/frontend" && npm run build)
fi

# Run copies, so that a rebuild while the server runs does not disturb it
cp "$ROOT/backend/target/release/d2r-server.exe" "$RUN/d2r-server.exe"
# The server starts the overlay with the game only when d2r-overlay.exe is beside it: without
# D2R_OVERLAY=1, a copy left by an earlier start-overlay.sh is removed.
rm -f "$RUN/d2r-overlay.exe"
[ "${D2R_OVERLAY:-}" = 1 ] && cp "$ROOT/backend/target/release/d2r-overlay.exe" "$RUN/d2r-overlay.exe"
rm -rf "$RUN/web"
cp -r "$DIST" "$RUN/web"

ARGS=(--d2r.port="$D2R_PORT" "--d2r.web-dir=$(wslpath -m "$RUN/web")/")
[ -n "${D2R_SAVES_DIR:-}" ] && ARGS+=("--d2r.saves-dir=$D2R_SAVES_DIR")

echo "▸ Starting the backend on http://127.0.0.1:$D2R_PORT (Ctrl+C to stop)"
echo "  If the application already runs on the same data folder, its interface opens instead."
cd "$RUN"
# Ctrl+C typed in a WSL terminal does not stop a Windows process cleanly (it is ignored or kills it,
# depending on the terminal): the server runs in its own session, out of reach of Ctrl+C, and the
# script asks it to stop through its named pipe (--quit, same data folder as the extra arguments).
setsid ./d2r-server.exe "${ARGS[@]}" "$@" </dev/null &
SERVER=$!
trap 'echo "▸ Stopping the backend…"; ./d2r-server.exe --quit "$@"' INT TERM
wait "$SERVER" || true
trap - INT TERM
wait "$SERVER" 2>/dev/null || true
