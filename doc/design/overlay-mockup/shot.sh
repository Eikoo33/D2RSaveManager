#!/bin/bash
# Takes one screenshot of the mockup with headless Edge, from WSL.
# usage: shot.sh <page> <out.png> [width] [height]
M="$(cd "$(dirname "$0")" && pwd)"
EDGE="/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
# the Edge profile stays outside the repository
PROFILE='C:\Users\Public\layout-shots\prof-overlay'
rm -f "$M/$2"
"$EDGE" --headless=new --disable-gpu --hide-scrollbars --window-size=${3:-1920},${4:-1080} --virtual-time-budget=6000 \
  --user-data-dir="$PROFILE" --screenshot="$(wslpath -w "$M")\\$2" \
  "file:///$(wslpath -m "$M/$1")" </dev/null >/dev/null 2>&1
ls -la "$M/$2"
