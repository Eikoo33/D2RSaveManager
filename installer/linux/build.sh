#!/usr/bin/env bash
# Construit l'archive d'installation Linux (Podman) : installer/dist/d2r-save-manager-linux-<version>.tar.gz
#
# Contenu de l'archive (dossier d2r-save-manager-<version>/) :
#   image.tar.gz        image d2r-save-manager:<version> (podman save, compressée)
#   install.sh          installeur (questions ou options) : écrit l'unité Quadlet du service
#   uninstall.sh, VERSION, LISEZMOI.txt
# Prérequis : Podman (podman build). L'image est construite depuis les sources (installer/linux/Containerfile).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
HERE="$ROOT/installer/linux"
DIST="$ROOT/installer/dist"
command -v podman >/dev/null || { echo "Podman est introuvable." >&2; exit 1; }

VERSION="$(sed -n '/<artifactId>d2r-save-manager<\/artifactId>/{n;s/.*<version>\(.*\)<\/version>.*/\1/p;q}' "$ROOT/backend/pom.xml")"
NAME="d2r-save-manager-$VERSION"
STAGE="$ROOT/installer/build/linux/$NAME"
echo "▸ Version $VERSION"

echo "▸ Construction de l'image d2r-save-manager:$VERSION…"
podman build --format docker -f "$HERE/Containerfile" -t "d2r-save-manager:$VERSION" "$ROOT"

echo "▸ Préparation de l'archive…"
rm -rf "$STAGE"
mkdir -p "$STAGE" "$DIST"
podman save "localhost/d2r-save-manager:$VERSION" | gzip -6 > "$STAGE/image.tar.gz"
cp "$HERE/install.sh" "$HERE/uninstall.sh" "$STAGE/"
chmod +x "$STAGE/install.sh" "$STAGE/uninstall.sh"
echo "$VERSION" > "$STAGE/VERSION"
cat > "$STAGE/LISEZMOI.txt" <<EOF
D2R Save Manager $VERSION — installation Linux (Podman)

Prérequis : Podman 4.4 ou plus récent (sans root) et systemd (session utilisateur).

  ./install.sh            installe et démarre (questions : dossier des sauvegardes, port, langues, scans,
                          mules, base de données) ; ./install.sh --help pour l'installation sans question
  <dossier>/uninstall.sh  désinstalle (dossier par défaut : ~/.local/share/d2r-save-manager)

L'application est ensuite sur http://127.0.0.1:8080/ (port choisi à l'installation). Elle tourne comme service
systemd de votre utilisateur (systemctl --user status d2r-save-manager) : elle redémarre après un plantage et
démarre avec la machine (loginctl enable-linger, activé par l'installeur si possible).
EOF
tar -czf "$DIST/d2r-save-manager-linux-$VERSION.tar.gz" -C "$(dirname "$STAGE")" "$NAME"
echo
echo "  ➜ $DIST/d2r-save-manager-linux-$VERSION.tar.gz"
