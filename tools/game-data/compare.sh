#!/usr/bin/env bash
# Lists what a version of the game changed against the tables and texts embedded in the application.
# Usage: ./tools/game-data/compare.sh EXTRACTION   (a folder written by extract.sh, for example /mnt/c/dev/d2r-game-data/3.4.95032)
# Exit code: 0 no difference, 1 differences, 2 a folder that cannot be read.
set -euo pipefail
[ $# -ge 1 ] || { sed -n '2,4p' "$0" | sed 's/^# //'; exit 2; }
exec python3 "$(cd "$(dirname "$0")" && pwd)/compare.py" "$@"
