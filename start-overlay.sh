#!/usr/bin/env bash
# Starts the Rust backend like start.sh, with the overlay above the game: it also builds
# d2r-overlay.exe and puts it beside the server, which then starts the overlay with the game
# (setting overlayStartWithGame) and stops it with itself. Runs on the user's real data, like
# start.sh; same variables and extra arguments. With --d2r.tray=false the server never starts the overlay.
set -euo pipefail
D2R_OVERLAY=1 exec "$(cd "$(dirname "$0")" && pwd)/start.sh" "$@"
