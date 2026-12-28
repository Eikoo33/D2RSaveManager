#!/usr/bin/env bash
# Extracts the tables and the texts of the installed game, from WSL (doc/procedures/game-data-extraction.md).
# The game folder is only read. Its archives are copied, the copy is read, then the copy is deleted.
#
# Usage: ./tools/game-data/extract.sh [options]
#   --game FOLDER   folder of the game (the one that holds .build.info); looked for on the disks when left out
#   --copy FOLDER   folder that receives the copy of the archives, about 30 GB; asked when left out
#   --out FOLDER    folder that receives the extracted files, in a sub-folder named after the version; asked when left out
#   --no-compare    do not compare the extracted files with those of the application
# A folder is written as Windows does (C:\dev) or as WSL does (/mnt/c/dev).
# Variables: CASCLIB_COMMIT (another version of CascLib, to try it: the full identifier of a commit),
#            D2R_CASC_EXTRACT (an extractor already built, instead of building it with CascLib).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
CASCLIB_URL=https://github.com/ladislav-zezula/CascLib.git
CASCLIB_COMMIT="${CASCLIB_COMMIT:-52f2edcfad3bf8ba5d88154ae6a1b79348fbe779}"   # the version used, chosen by hand
COPY_NAME=d2r-game-copy          # sub-folder of --copy, the only folder ever deleted there
MARKER=.made-by-extract-sh       # says that this script created the sub-folder

die() { echo "✗ $*" >&2; exit 1; }
step() { echo "▸ $*"; }
usage() { sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit "${1:-0}"; }

# A Windows path becomes a WSL path; the result is absolute.
absolute() {
  local path="$1"
  case "$path" in [A-Za-z]:*) path="$(wslpath -u "$path")" ;; esac
  realpath -m -- "$path"
}
ask() { # question, example
  local answer=""
  read -r -p "$1 (for example $2): " answer || true
  [ -n "$answer" ] || die "no folder given"
  echo "$answer"
}
on_windows() { [[ "$1" =~ ^/mnt/[a-z]/ ]]; }

# ---- Arguments ----
GAME="" COPY="" OUT="" COMPARE=1
while [ $# -gt 0 ]; do
  case "$1" in
    --game|--copy|--out)
      [ $# -ge 2 ] || die "$1: folder missing"
      case "$1" in --game) GAME="$2" ;; --copy) COPY="$2" ;; --out) OUT="$2" ;; esac
      shift 2 ;;
    --no-compare) COMPARE=0; shift ;;
    -h|--help) usage 0 ;;
    *) die "unknown option: $1" ;;
  esac
done

# ---- The game ----
if [ -z "$GAME" ]; then
  FOUND=()
  for info in /mnt/[a-z]/"Diablo II Resurrected"/.build.info /mnt/[a-z]/*/"Diablo II Resurrected"/.build.info; do
    if [ -f "$info" ]; then FOUND+=("$(dirname "$info")"); fi
  done
  [ "${#FOUND[@]}" -le 1 ] || die "several games found, choose one with --game: ${FOUND[*]}"
  if [ "${#FOUND[@]}" = 1 ]; then GAME="${FOUND[0]}"; else GAME="$(ask "Folder of the game" 'C:\Program Files (x86)\Diablo II Resurrected')"; fi
fi
GAME="$(absolute "$GAME")"
[ -f "$GAME/.build.info" ] && [ -d "$GAME/Data" ] || die "$GAME: not the folder of the game (.build.info and Data expected)"
VERSION="$(tr -d '\r' < "$GAME/.build.info" | awk -F'|' '
  NR == 1 { for (i = 1; i <= NF; i++) { split($i, n, "!"); at[n[1]] = i } next }
  $at["Active"] == 1 && !done { print $at["Version"]; done = 1 }')"
[[ "$VERSION" =~ ^[0-9]+(\.[0-9]+)+$ ]] || die "$GAME/.build.info: version of the game not found"
step "Game $VERSION: $GAME"

# ---- The two folders ----
[ -n "$COPY" ] || COPY="$(ask "Folder for the copy of the game files, deleted at the end" 'C:\dev')"
[ -n "$OUT" ] || OUT="$(ask "Folder for the extracted files" 'C:\dev\d2r-game-data')"
COPY="$(absolute "$COPY")" OUT="$(absolute "$OUT")"
for folder in "$COPY" "$OUT"; do
  case "$folder/" in "$GAME"/*) die "$folder is inside the game folder, which is only read" ;; esac
done
WORK="$COPY/$COPY_NAME" TARGET="$OUT/$VERSION" PARTIAL="$OUT/$VERSION.partial"
case "$OUT/" in "$WORK"/*) die "$OUT is inside the copy, which is deleted at the end" ;; esac
[ ! -e "$TARGET" ] || die "$TARGET already exists: version $VERSION is already extracted; delete this folder to extract it again"
if [ -e "$WORK" ] && [ ! -f "$WORK/$MARKER" ]; then
  die "$WORK already exists and was not created by this script: move it, or choose another folder"
fi

# ---- The extractor ----
EXTRACTOR="${D2R_CASC_EXTRACT:-}"
if [ -z "$EXTRACTOR" ]; then
  for tool in git g++ gcc; do command -v "$tool" >/dev/null || die "$tool not found (sudo apt install git g++)"; done
  CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/d2r-game-data"
  SOURCES="$CACHE/casclib-$CASCLIB_COMMIT"
  EXTRACTOR="$CACHE/casc_extract-${CASCLIB_COMMIT:0:7}-$(sha256sum < "$HERE/casc_extract.cpp" | cut -c1-16)"
  if [ ! -x "$EXTRACTOR" ]; then
    step "Building the extractor (CascLib ${CASCLIB_COMMIT:0:7})"
    if [ ! -f "$SOURCES/.complete" ]; then
      mkdir -p "$SOURCES"
      git init -q "$SOURCES"
      git -C "$SOURCES" fetch -q --depth 1 "$CASCLIB_URL" "$CASCLIB_COMMIT" \
        || die "CascLib $CASCLIB_COMMIT could not be downloaded: check the internet connection and the identifier of the commit"
      git -C "$SOURCES" checkout -q "$CASCLIB_COMMIT"
      touch "$SOURCES/.complete"
    fi
    BUILD="$CACHE/build-$CASCLIB_COMMIT"   # one per version: the objects of two versions never mix
    mkdir -p "$BUILD"
    # the sources listed by CascLib itself, its own copy of zlib included
    tr -d '\r' < "$SOURCES/CMakeLists.txt" | grep -oE '^ +src/[^ ]+\.(cpp|c)$' | tr -d ' ' | grep -v DllMain | sort -u > "$BUILD/sources" \
      || die "the sources of CascLib were not found in $SOURCES/CMakeLists.txt"
    # shellcheck disable=SC2016
    xargs -P "$(nproc)" -I{} sh -c '
      case "$1" in *.c) compiler=gcc ;; *) compiler=g++ ;; esac
      "$compiler" -O2 -w -I"$2/src" -c "$2/$1" -o "$3/$(echo "$1" | tr / _).o"' _ {} "$SOURCES" "$BUILD" < "$BUILD/sources" \
      || die "the build of CascLib failed: see the lines above"
    g++ -O2 -std=c++17 -w -I"$SOURCES/src" "$HERE/casc_extract.cpp" "$BUILD"/*.o -o "$EXTRACTOR.new" -lpthread
    mv "$EXTRACTOR.new" "$EXTRACTOR"
  fi
fi

# ---- The copy ----
mkdir -p "$COPY" "$OUT"
NEEDED="$(du -sk "$GAME/Data" | cut -f1)" FREE="$(df -Pk "$COPY" | awk 'NR == 2 { print $4 }')"
[ "$FREE" -gt "$NEEDED" ] || die "$COPY: $((NEEDED / 1048576)) GB needed, $((FREE / 1048576)) GB free"

# Deletes the two folders this script creates, and nothing else: at the end, on an error and on Ctrl+C.
cleanup() {
  if [ -f "$WORK/$MARKER" ]; then
    step "Deleting the copy: $WORK"
    rm -rf -- "${WORK:?}" || echo "✗ $WORK could not be deleted: delete it by hand" >&2
  fi
  rm -rf -- "${PARTIAL:?}"
}
trap cleanup EXIT
trap 'exit 130' INT TERM
cleanup   # what an interrupted run left

mkdir "$WORK"
touch "$WORK/$MARKER"
step "Copying the archives ($((NEEDED / 1048576)) GB) to $WORK"
cp "$GAME/.build.info" "$WORK/"
if on_windows "$GAME" && on_windows "$WORK" && command -v robocopy.exe >/dev/null; then
  # much faster than cp through WSL; its exit codes below 8 are successes
  CODE=0
  (cd /mnt/c && robocopy.exe "$(wslpath -w "$GAME/Data")" "$(wslpath -w "$WORK")\\Data" \
    /E /MT:8 /R:1 /W:1 /NFL /NDL /NJH /NJS /NP >/dev/null) || CODE=$?
  [ "$CODE" -lt 8 ] || die "the copy failed (robocopy, code $CODE)"
else
  cp -r "$GAME/Data" "$WORK/Data"
fi
cmp -s "$GAME/.build.info" "$WORK/.build.info" || die "the game was updated during the copy: start again"

# ---- The extraction ----
step "Extracting the tables and the texts"
mkdir -p "$PARTIAL"
"$EXTRACTOR" "$WORK" "$PARTIAL" || die "the extraction failed"
SUMS="$(cd "$PARTIAL" && find . -type f -printf '%P\0' | sort -z | xargs -0 sha256sum)"
printf 'version %s\ncasclib %s\n%s\n' "$VERSION" "$CASCLIB_COMMIT" "$SUMS" > "$PARTIAL/manifest.txt"
mv "$PARTIAL" "$TARGET"
step "Extracted: $TARGET"

# ---- The comparison ----
if [ "$COMPARE" = 1 ]; then
  step "Comparing with the tables of the application"
  CODE=0
  "$HERE/compare.sh" "$TARGET" > "$TARGET/comparison.txt" || CODE=$?
  [ "$CODE" -le 1 ] || die "the comparison failed: see $TARGET/comparison.txt"
  tail -1 "$TARGET/comparison.txt"
  step "Details: $TARGET/comparison.txt"
fi
