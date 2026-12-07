#!/usr/bin/env bash
# Construit l'archive d'installation Linux (Docker) : installer/dist/d2r-save-manager-linux-<version>.tar.gz
#
# Contenu de l'archive (dossier d2r-save-manager-<version>/) :
#   image.tar.gz        image Docker d2r-save-manager:<version> (docker save, compressée)
#   docker-compose.yml  service (restart: unless-stopped)
#   install.sh          installeur (questions ou options), uninstall.sh, VERSION, LISEZMOI.txt
# Prérequis : Docker (docker build). L'image est construite depuis les sources (installer/linux/Dockerfile).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
HERE="$ROOT/installer/linux"
DIST="$ROOT/installer/dist"
command -v docker >/dev/null || { echo "Docker est introuvable." >&2; exit 1; }

VERSION="$(sed -n '/<artifactId>d2r-save-manager<\/artifactId>/{n;s/.*<version>\(.*\)<\/version>.*/\1/p;q}' "$ROOT/backend/pom.xml")"
NAME="d2r-save-manager-$VERSION"
STAGE="$ROOT/installer/build/linux/$NAME"
echo "▸ Version $VERSION"

echo "▸ Construction de l'image d2r-save-manager:$VERSION…"
docker build -f "$HERE/Dockerfile" -t "d2r-save-manager:$VERSION" "$ROOT"

echo "▸ Préparation de l'archive…"
rm -rf "$STAGE"
mkdir -p "$STAGE" "$DIST"
docker save "d2r-save-manager:$VERSION" | gzip -6 > "$STAGE/image.tar.gz"
cp "$HERE/docker-compose.yml" "$HERE/install.sh" "$HERE/uninstall.sh" "$STAGE/"
chmod +x "$STAGE/install.sh" "$STAGE/uninstall.sh"
echo "$VERSION" > "$STAGE/VERSION"
cat > "$STAGE/LISEZMOI.txt" <<EOF
D2R Save Manager $VERSION — installation Linux (Docker)

Prérequis : Docker Engine et le plugin « docker compose », utilisables sans sudo (groupe docker).

  ./install.sh            installe et démarre (questions : dossier des sauvegardes, port, langues, scans,
                          mules, base de données) ; ./install.sh --help pour l'installation sans question
  <dossier>/uninstall.sh  désinstalle (dossier par défaut : ~/.local/share/d2r-save-manager)

L'application est ensuite sur http://127.0.0.1:8080/ (port choisi à l'installation). Le conteneur redémarre
tout seul, y compris au démarrage de la machine, tant qu'il n'a pas été arrêté à la main.
EOF
tar -czf "$DIST/d2r-save-manager-linux-$VERSION.tar.gz" -C "$(dirname "$STAGE")" "$NAME"
echo
echo "  ➜ $DIST/d2r-save-manager-linux-$VERSION.tar.gz"
