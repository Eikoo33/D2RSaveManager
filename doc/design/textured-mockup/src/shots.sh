#!/bin/bash
# Retakes the four screenshots of the mockup with headless Edge, from WSL. Each old file is deleted first.
S="$(cd "$(dirname "$0")" && pwd)"
set -e
"$S/shot.sh" textured-a.html textured-a-1440.png 1440 900
"$S/shot.sh" textured-b.html textured-b-1440.png 1440 900
# three panes of 1440 x 900 side by side, under a title line of 40 px
"$S/shot.sh" compare.html compare-1440.png 4320 940
"$S/shot.sh" textured-a.html textured-a-3840.png 3840 2160
