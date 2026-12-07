#!/usr/bin/env bash
# Désinstalle D2R Save Manager (Docker) : arrête et supprime le conteneur, puis, sur confirmation, l'image et les données.
# Copié par install.sh dans le dossier d'installation.
#   ./uninstall.sh          questions (données et image gardées par défaut)
#   ./uninstall.sh --purge  supprime aussi l'image et les données, sans question
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
PURGE=0
[ "${1:-}" = --purge ] && PURGE=1
[ -f "$DIR/docker-compose.yml" ] || { echo "✗ $DIR ne contient pas d'installation (docker-compose.yml)." >&2; exit 1; }

# chemins de l'installation (.env : valeurs entre apostrophes)
val() { sed -n "s/^$1='\{0,1\}\([^']*\)'\{0,1\}$/\1/p" "$DIR/.env"; }
VERSION="$(val D2R_VERSION)"
DATA="$(val D2R_DATA_DIR)"
BACKUPS="$(val D2R_BACKUP_DIR)"
# fichier de la base H2 (sans extension), noté par install.sh
H2_PATH="$(sed -n 's/^h2-path=//p' "$DIR/install.conf" 2>/dev/null | sed 's/\\\\/\\/g')"

confirm() {
  [ "$PURGE" = 1 ] && return 0
  [ -t 0 ] || return 1
  local r; read -r -p "  $1 [o/N] " r; [[ "$r" =~ ^[oOyY]$ ]]
}

echo "▸ Arrêt et suppression du conteneur…"
(cd "$DIR" && docker compose down) || true

if [ -n "$VERSION" ] && docker image inspect "d2r-save-manager:$VERSION" >/dev/null 2>&1 \
   && confirm "Supprimer aussi l'image Docker d2r-save-manager:$VERSION ?"; then
  docker image rm "d2r-save-manager:$VERSION" >/dev/null && echo "▸ Image supprimée"
fi

# seuls les fichiers créés par l'application sont supprimés : les dossiers peuvent en contenir d'autres
if confirm "Supprimer aussi les données (base H2, réglages, cache) : $DATA${H2_PATH:+ et $H2_PATH.mv.db} ?"; then
  if [ -n "$DATA" ]; then
    rm -f "$DATA/settings.json" "$DATA/parse-cache.bin"
    rm -f "$DATA"/db/d2r.mv.db "$DATA"/db/d2r.trace.db "$DATA"/db/d2r.lock.db
  fi
  [ -n "$H2_PATH" ] && rm -f "$H2_PATH.mv.db" "$H2_PATH.trace.db" "$H2_PATH.lock.db"
  rmdir "$DATA/db" "$DATA" 2>/dev/null || true
  [ -n "$H2_PATH" ] && rmdir "$(dirname "$H2_PATH")" 2>/dev/null || true
  echo "▸ Données supprimées"
  KEEP_DATA=0
else
  KEEP_DATA=1
fi

rm -f "$DIR/docker-compose.yml" "$DIR/.env" "$DIR/app.env" "$DIR/install.conf" "$DIR/uninstall.sh"
rmdir "$DIR" 2>/dev/null || true
echo
# les copies datées des sauvegardes ne sont jamais supprimées
[ -n "$BACKUPS" ] && [ -d "$BACKUPS" ] && echo "  Copies des sauvegardes gardées : $BACKUPS"
if [ "$KEEP_DATA" = 1 ]; then
  echo "  ➜ D2R Save Manager est désinstallé. Données gardées : $DATA"
else
  echo "  ➜ D2R Save Manager est désinstallé."
fi
