#!/bin/bash
# Takes the screenshots of the states with headless Edge, from WSL, four at a time.
# usage: shots.sh [state...]   (all the states without argument)
M="$(cd "$(dirname "$0")/.." && pwd)"
EDGE="/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
STATES="rest search card commands settings missing reference rolls tryon set runes cube room spare buffer character collection goals session favourites pinned hud toast"
shot() {
  # the card and the pinned card need the whole screen, the other states only its middle
  case "$1" in card|pinned) size=1920,1080 query="start=$1" ;; *) size=1280,800 query="start=$1&crop" ;; esac
  rm -f "$M/shots/$1.webp"
  # the Edge profiles stay outside the repository
  timeout 60 "$EDGE" --headless=new --disable-gpu --hide-scrollbars --window-size=$size --virtual-time-budget=4000 \
    --user-data-dir="C:\\Users\\Public\\layout-shots\\prof-overlay-v1-$2" --screenshot="$(wslpath -w "$M/shots")\\$1.webp" \
    "file:///$(wslpath -m "$M/overlay.html")?$query" </dev/null >/dev/null 2>&1
  [ -s "$M/shots/$1.webp" ] || echo "no screenshot: $1"
}
i=0
for state in ${@:-$STATES}; do
  shot "$state" $((i % 4)) &
  i=$((i + 1))
  [ $((i % 4)) = 0 ] && wait
done
wait
