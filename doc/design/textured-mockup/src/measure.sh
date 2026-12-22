#!/bin/bash
# Measures the contrast of the texts of one page: measure.sh <current|textured-a|textured-b> <work folder> [<folder of Pillow and numpy>]
M="$(cd "$(dirname "$0")/.." && pwd)"
EDGE="/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
PROFILE='C:\Users\Public\layout-shots\prof-textured'
P="zz-probe-$1.html"
[ -f "$M/$P" ] || { echo "run build.py --probe first" >&2; exit 1; }
rm -f "$2/probe-$1.json" "$2/probe-$1.png"
"$EDGE" --headless=new --disable-gpu --hide-scrollbars --window-size=1440,900 --virtual-time-budget=6000 \
  --user-data-dir="$PROFILE" --dump-dom "file:///$(wslpath -m "$M/$P")" </dev/null 2>/dev/null \
  | python3 -I -c "import sys, re, html; t = sys.stdin.buffer.read().decode('utf-8'); m = re.search(r'<pre id=\"probe\"[^>]*>(.*?)</pre>', t, re.S); open(sys.argv[1], 'w', encoding='utf-8').write(html.unescape(m.group(1)))" "$2/probe-$1.json" || exit 1
"$M/src/shot.sh" "$P" "$2/probe-$1.png" >/dev/null || exit 1
python3 -I "$M/src/contrast.py" "$2/probe-$1.json" "$2/probe-$1.png" $3
