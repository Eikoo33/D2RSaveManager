#!/bin/bash
# Takes one screenshot of the mockup with headless Edge, from WSL.
# usage: shot.sh <png name> <width> <height> [scale] [html name]
M="$(cd "$(dirname "$0")/.." && pwd)"
EDGE="/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
# the Edge profile stays outside the repository, in the Windows temporary folder
PROFILE="$(cmd.exe /c "echo %TEMP%" 2>/dev/null | tr -d "\r")\\mockup-edge-profile"
name=$1; w=$2; h=$3; scale=${4:-1}; html=${5:-backups.html}
rm -f "$M/$name"
"$EDGE" --headless=new --disable-gpu \
  --user-data-dir="$PROFILE" --force-device-scale-factor="$scale" \
  --screenshot="$(wslpath -w "$M")\\$name" --window-size="$w,$h" --virtual-time-budget=3000 \
  "file:///$(wslpath -m "$M/$html")" >/dev/null 2>&1
if [ -f "$M/$name" ]; then ls -la "$M/$name"; else echo "MISSING $name"; fi
