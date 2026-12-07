#!/usr/bin/env bash
# Désinstalle D2R Save Manager (Podman) : arrête le service, retire son unité Quadlet, puis, sur confirmation, l'image
# et les données. Copié par install.sh dans le dossier d'installation.
#   ./uninstall.sh          questions (données et image gardées par défaut)
#   ./uninstall.sh --purge  supprime aussi l'image et les données, sans question
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
SERVICE=d2r-save-manager
UNIT="${XDG_CONFIG_HOME:-$HOME/.config}/containers/systemd/$SERVICE.container"
PURGE=0
[ "${1:-}" = --purge ] && PURGE=1
[ -f "$DIR/install.conf" ] || { echo "✗ $DIR ne contient pas d'installation (install.conf)." >&2; exit 1; }

# valeurs de l'installation, notées par install.sh (\\ pour \)
conf() { sed -n "s/^$1=//p" "$DIR/install.conf" | sed 's/\\\\/\\/g'; }
DATA="$DIR/data"
BACKUPS="$(conf backup-dir)"
H2_PATH="$(conf h2-path)"
# image utilisée par le service
IMAGE="$(sed -n 's/^Image=//p' "$UNIT" 2>/dev/null)"

confirm() {
  [ "$PURGE" = 1 ] && return 0
  [ -t 0 ] || return 1
  local r; read -r -p "  $1 [o/N] " r; [[ "$r" =~ ^[oOyY]$ ]]
}

echo "▸ Arrêt du service et suppression du conteneur…"
systemctl --user stop "$SERVICE.service" 2>/dev/null || true
podman rm -f -i "$SERVICE" >/dev/null 2>&1 || true
rm -f "$UNIT"
systemctl --user daemon-reload 2>/dev/null || true

if [ -n "$IMAGE" ] && podman image exists "$IMAGE" && confirm "Supprimer aussi l'image $IMAGE ?"; then
  podman image rm "$IMAGE" >/dev/null && echo "▸ Image supprimée"
fi

# seuls les fichiers créés par l'application sont supprimés : les dossiers peuvent en contenir d'autres
if confirm "Supprimer aussi les données (base H2, réglages, cache) : $DATA${H2_PATH:+ et $H2_PATH.mv.db} ?"; then
  rm -f "$DATA/settings.json" "$DATA/parse-cache.bin"
  rm -f "$DATA"/db/d2r.mv.db "$DATA"/db/d2r.trace.db "$DATA"/db/d2r.lock.db
  [ -n "$H2_PATH" ] && rm -f "$H2_PATH.mv.db" "$H2_PATH.trace.db" "$H2_PATH.lock.db"
  rmdir "$DATA/db" "$DATA" 2>/dev/null || true
  [ -n "$H2_PATH" ] && rmdir "$(dirname "$H2_PATH")" 2>/dev/null || true
  echo "▸ Données supprimées"
  KEEP_DATA=0
else
  KEEP_DATA=1
fi

rm -f "$DIR/app.env" "$DIR/install.conf" "$DIR/uninstall.sh"
rmdir "$DIR" 2>/dev/null || true
echo
# les copies datées des sauvegardes ne sont jamais supprimées
[ -n "$BACKUPS" ] && [ -d "$BACKUPS" ] && echo "  Copies des sauvegardes gardées : $BACKUPS"
if [ "$KEEP_DATA" = 1 ]; then
  echo "  ➜ D2R Save Manager est désinstallé. Données gardées : $DATA"
else
  echo "  ➜ D2R Save Manager est désinstallé."
fi
# le « linger » activé par install.sh est laissé : d'autres services de l'utilisateur peuvent en dépendre
