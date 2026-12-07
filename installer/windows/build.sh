#!/usr/bin/env bash
# Construit le setup Windows : installer/dist/D2RSaveManager-setup-<version>.exe (voir doc/windows-service.md)
#
# À lancer sous WSL (ou Linux avec accès à un Inno Setup Windows) :
#   1. compile le backend (jar) et le front (dist) ;
#   2. fabrique un Java 21 Windows réduit avec jlink, à partir des modules d'un JDK Windows de même version
#      que le JDK local (jlink sait produire une image pour une autre plateforme) ;
#   3. prépare installer/build/stage : runtime/, app/, web/, D2RSaveManagerService.exe (WinSW) ;
#   4. compile installer/windows/D2RSaveManager.iss avec ISCC.exe (Inno Setup 6).
# Les téléchargements (JDK Windows, WinSW) sont gardés dans installer/.cache.
# Variables : ISCC (chemin de ISCC.exe, sinon recherché dans les profils Windows), SKIP_BUILD=1 (garde jar et dist).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
INST="$ROOT/installer"
CACHE="$INST/.cache"
STAGE="$INST/build/stage"
DIST="$INST/dist"
WINSW_URL="https://github.com/winsw/winsw/releases/download/v2.12.0/WinSW-x64.exe"
# modules Java nécessaires à l'application (Spring Boot, JPA, pilotes JDBC, TLS, locales)
MODULES="java.base,java.compiler,java.desktop,java.instrument,java.logging,java.management,java.naming,java.net.http,\
java.prefs,java.rmi,java.scripting,java.security.jgss,java.security.sasl,java.sql,java.transaction.xa,java.xml,\
jdk.crypto.ec,jdk.crypto.cryptoki,jdk.localedata,jdk.management,jdk.naming.dns,jdk.net,jdk.security.auth,\
jdk.unsupported,jdk.zipfs"

# outils installés localement dans ~/.local/opt, sinon ceux du PATH (comme start.sh)
OPT="$HOME/.local/opt"
for d in "$OPT"/jdk-21*; do [ -x "$d/bin/java" ] && export JAVA_HOME="$d" && PATH="$d/bin:$PATH"; done
for d in "$OPT"/apache-maven-*; do [ -x "$d/bin/mvn" ] && PATH="$d/bin:$PATH"; done
for d in "$OPT"/node-v*; do [ -x "$d/bin/node" ] && PATH="$d/bin:$PATH"; done
export PATH
command -v jlink >/dev/null || { echo "jlink introuvable (JDK 21 requis)"; exit 1; }
command -v wslpath >/dev/null || { echo "wslpath introuvable : ce script se lance sous WSL"; exit 1; }

ISCC="${ISCC:-}"
if [ -z "$ISCC" ]; then
  for f in /mnt/c/Users/*/AppData/Local/Programs/"Inno Setup 6"/ISCC.exe "/mnt/c/Program Files (x86)/Inno Setup 6/ISCC.exe" "/mnt/c/Program Files/Inno Setup 6/ISCC.exe"; do
    [ -f "$f" ] && ISCC="$f" && break
  done
fi
[ -n "$ISCC" ] && [ -f "$ISCC" ] || { echo "ISCC.exe introuvable : installez Inno Setup 6 (https://jrsoftware.org/isdl.php) ou définissez ISCC"; exit 1; }

VERSION="$(sed -n '/<artifactId>d2r-save-manager<\/artifactId>/{n;s/.*<version>\(.*\)<\/version>.*/\1/p;q}' "$ROOT/backend/pom.xml")"
echo "▸ Version $VERSION"

# ---------------------------------------------------------------- 1. backend et front
if [ "${SKIP_BUILD:-0}" != 1 ]; then
  echo "▸ Compilation du backend…"
  (cd "$ROOT/backend" && mvn -q -B package -DskipTests)
  echo "▸ Compilation du front…"
  [ -d "$ROOT/frontend/node_modules" ] || (cd "$ROOT/frontend" && npm ci --no-audit --no-fund)
  (cd "$ROOT/frontend" && npm run build >/dev/null)
fi

# ---------------------------------------------------------------- 2. Java Windows
mkdir -p "$CACHE"
# version exacte du JDK local (ex. 21.0.13.1+2) : les modules Windows doivent être de la même version que jlink
JDK_VERSION="$(java -XshowSettings:properties -version 2>&1 | sed -n 's/^ *java.runtime.version = \([^-]*\).*/\1/p')"
JMODS="$(ls -d "$CACHE"/jdk-win-"$JDK_VERSION"/*/jmods 2>/dev/null | head -1 || true)"
if [ -z "$JMODS" ]; then
  echo "▸ Téléchargement du JDK $JDK_VERSION pour Windows…"
  ZIP="$CACHE/jdk-win-$JDK_VERSION.zip"
  curl -fSL -o "$ZIP" "https://api.adoptium.net/v3/binary/version/jdk-${JDK_VERSION/+/%2B}/windows/x64/jdk/hotspot/normal/eclipse"
  python3 -I - "$ZIP" "$CACHE/jdk-win-$JDK_VERSION" <<'EOF'
import sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
for n in z.namelist():
    if '/jmods/' in n or n.endswith('/release'):
        z.extract(n, sys.argv[2])
EOF
  rm -f "$ZIP"
  JMODS="$(ls -d "$CACHE"/jdk-win-"$JDK_VERSION"/*/jmods | head -1)"
fi
[ -f "$CACHE/WinSW-x64.exe" ] || { echo "▸ Téléchargement de WinSW…"; curl -fSL -o "$CACHE/WinSW-x64.exe" "$WINSW_URL"; }

# ---------------------------------------------------------------- 3. fichiers à installer
echo "▸ Préparation des fichiers…"
rm -rf "$STAGE"
mkdir -p "$STAGE/app" "$DIST"
jlink --module-path "$JMODS" --add-modules "$MODULES" --strip-debug --no-header-files --no-man-pages \
  --compress zip-6 --output "$STAGE/runtime"
cp "$ROOT/backend/target/d2r-save-manager.jar" "$STAGE/app/"
cp -r "$ROOT/frontend/dist" "$STAGE/web"
cp "$CACHE/WinSW-x64.exe" "$STAGE/D2RSaveManagerService.exe"

# ---------------------------------------------------------------- 4. setup
echo "▸ Compilation du setup…"
"$ISCC" /Q "/DAppVersion=$VERSION" "/DStageDir=$(wslpath -w "$STAGE")" "/DOutputDir=$(wslpath -w "$DIST")" \
  "$(wslpath -w "$INST/windows/D2RSaveManager.iss")"
echo
echo "  ➜ $DIST/D2RSaveManager-setup-$VERSION.exe"
