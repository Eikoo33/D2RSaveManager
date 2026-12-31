#!/bin/bash
# Takes the screenshots of the states with headless Edge, from WSL, four at a time.
# usage: shots.sh [name...]   (all the screenshots without argument)
M="$(cd "$(dirname "$0")/.." && pwd)"
EDGE="/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
# name, page, state, height
SHOTS="start-owner,start,owner,684 start-shared,start,shared,724 start-filter,start,filter,684
trial-change,trial,change,1142 trial-several,trial,several,1440 trial-fine,trial,fine,1142
trial-two-handed,trial,two-handed,1142 trial-empty,trial,empty,1142 messages,messages,all,778"
shot() {
  IFS=, read -r name page state height <<<"$1"
  rm -f "$M/shots/$name.webp"
  # the Edge profiles stay outside the repository
  timeout 60 "$EDGE" --headless=new --disable-gpu --hide-scrollbars --window-size=1440,$height --virtual-time-budget=4000 \
    --user-data-dir="C:\\Users\\Public\\layout-shots\\prof-try-item-$2" --screenshot="$(wslpath -w "$M/shots")\\$name.webp" \
    "file:///$(wslpath -m "$M/$page.html")?start=$state" </dev/null >/dev/null 2>&1
  [ -s "$M/shots/$name.webp" ] || echo "no screenshot: $name"
}
i=0
for entry in $SHOTS; do
  [ $# = 0 ] || [[ " $* " == *" ${entry%%,*} "* ]] || continue
  shot "$entry" $((i % 4)) &
  i=$((i + 1))
  [ $((i % 4)) = 0 ] && wait
done
wait
