#!/bin/bash
# Takes one screenshot of the mockup with headless Edge, from WSL.
# usage: shot.sh <page> <out.png> <width> <height> [scale]
M="$(cd "$(dirname "$0")" && pwd)"
EDGE="/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
# the Edge profile stays outside the repository, in the Windows temporary folder
PROFILE="$(cmd.exe /c "echo %TEMP%" 2>/dev/null | tr -d "\r")\\mockup-edge-profile"
rm -f "$M/$2"
"$EDGE" --headless=new --disable-gpu --hide-scrollbars --user-data-dir="$PROFILE" \
  --screenshot="$(wslpath -w "$M")\\$2" --window-size=$3,$4 ${5:+--force-device-scale-factor=$5} --virtual-time-budget=3000 \
  "file:///$(wslpath -m "$M/$1")" >/dev/null 2>&1
ls -la "$M/$2"
