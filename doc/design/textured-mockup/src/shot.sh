#!/bin/bash
# Takes one screenshot of the mockup with headless Edge, from WSL.
# usage: shot.sh <page> <out.png> [width] [height]
M="$(cd "$(dirname "$0")/.." && pwd)"
EDGE="/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
# the Edge profile stays outside the repository
PROFILE='C:\Users\Public\layout-shots\prof-textured'
OUT="$2"
case "$OUT" in /*) ;; *) OUT="$M/$OUT" ;; esac
rm -f "$OUT"
"$EDGE" --headless=new --disable-gpu --hide-scrollbars --window-size=${3:-1440},${4:-900} --virtual-time-budget=6000 \
  --user-data-dir="$PROFILE" --screenshot="$(wslpath -w "$(dirname "$OUT")")\\$(basename "$OUT")" \
  "file:///$(wslpath -m "$M/$1")" </dev/null >/dev/null 2>&1
# an Edge failure must not go unnoticed
[ -s "$OUT" ] || { echo "no screenshot: $OUT" >&2; exit 1; }
ls -la "$OUT"
