#!/bin/bash
# Takes the screenshots of the mockup with headless Edge, from WSL. Usage: shots.sh
M="$(cd "$(dirname "$0")/.." && pwd)"
EDGE="/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
# the Edge profile stays outside the repository, in the Windows temporary folder
PROFILE="$(cmd.exe /c "echo %TEMP%" 2>/dev/null | tr -d "\r")\\mockup-edge-profile"
shot() { # png (relative), size, page, extra flags
  rm -f "$M/$1"
  "$EDGE" --headless=new --disable-gpu $4 --user-data-dir="$PROFILE" \
    --screenshot="$(wslpath -w "$M")\\${1//\//\\}" --window-size=$2 --virtual-time-budget=3000 \
    "file:///$(wslpath -m "$M/$3")" >/dev/null 2>&1
  ls -la "$M/$1"
}
shot collection.png 1440,900 collection.html
shot collection-dated.png 1440,900 collection-dated.html
shot collection-docked.png 1440,900 collection-docked.html
shot narrow/collection-dated-1100.png 1100,900 collection-dated.html
shot narrow/collection-1100.png 1100,900 collection.html
# the close-up is cut out of the page at scale 2: the legend, the selected tile and its card
shot zz-full.png 1440,900 collection.html --force-device-scale-factor=2
python3 "$M/../transfer-tab-mockup/src/crop.py" "$M/zz-full.png" "$M/collection-detail.png" 524 400 2044 1720 && rm "$M/zz-full.png"
