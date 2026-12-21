#!/bin/bash
# Takes one screenshot of the mockup with headless Edge, from WSL.
# usage: shot.sh <page.html> <out.png> [width] [height] [scale]
M="$(cd "$(dirname "$0")/.." && pwd)"
EDGE="/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
# the Edge profile stays outside the repository, in the Windows temporary folder
PROFILE="$(cmd.exe /c "echo %TEMP%" 2>/dev/null | tr -d "\r")\\mockup-edge-profile"
rm -f "$M/$2"
"$EDGE" --headless=new --disable-gpu --hide-scrollbars \
  --user-data-dir="$PROFILE" \
  --force-device-scale-factor=${5:-1} --window-size=${3:-1440},${4:-900} --virtual-time-budget=3000 --run-all-compositor-stages-before-draw \
  --screenshot="$(wslpath -w "$M")\\$2" "file:///$(wslpath -m "$M/$1")" >/dev/null 2>&1
ls -la "$M/$2"
