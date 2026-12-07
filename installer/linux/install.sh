#!/usr/bin/env bash
# Installe D2R Save Manager sous Docker (Linux) et le lance comme service : docker compose, restart: unless-stopped.
#
#   ./install.sh                       questions interactives (valeurs proposées : installation précédente ou défaut)
#   ./install.sh --yes [--clé=valeur]  sans question
#
# Options : --dir= --saves-dir= --port= --bind= --language=en|fr --item-language=en|fr --scan-interval= --live-scan=
#           --mule-regex= --backup-dir= --backup=0|1 --timezone= --db-type=h2|postgresql|mariadb|sqlserver --h2-path=
#           --db-host= --db-port= --db-name= --db-user= --db-password= --h2-console=0|1
# L'image vient de image.tar.gz (archive d'installation) ou, depuis le dépôt, est construite par docker build.
set -euo pipefail
PKG="$(cd "$(dirname "$0")" && pwd)"
IMAGE=d2r-save-manager
ROOT=""

# ---------------------------------------------------------------- options
declare -A OPT=()
YES=0
for a in "$@"; do
  case "$a" in
    --yes|-y) YES=1 ;;
    --help|-h) sed -n '2,11p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    --*=*) k="${a%%=*}"; OPT["${k#--}"]="${a#*=}" ;;
    *) echo "Option inconnue : $a" >&2; exit 2 ;;
  esac
done

die() { echo "✗ $*" >&2; exit 1; }
info() { echo "▸ $*"; }

command -v docker >/dev/null || die "Docker est introuvable. Installez Docker Engine (https://docs.docker.com/engine/install/)."
docker compose version >/dev/null 2>&1 || die "Le plugin « docker compose » est introuvable."
docker info >/dev/null 2>&1 || die "Docker ne répond pas, ou vous n'avez pas le droit de l'utiliser (sudo usermod -aG docker \$USER, puis reconnectez-vous)."

# ---------------------------------------------------------------- version et image
if [ -f "$PKG/VERSION" ]; then
  VERSION="$(cat "$PKG/VERSION")"
else
  ROOT="$(cd "$PKG/../.." && pwd)"
  [ -f "$ROOT/backend/pom.xml" ] || die "Ni archive d'installation (VERSION, image.tar.gz) ni dépôt source."
  VERSION="$(sed -n '/<artifactId>d2r-save-manager<\/artifactId>/{n;s/.*<version>\(.*\)<\/version>.*/\1/p;q}' "$ROOT/backend/pom.xml")"
fi

# ---------------------------------------------------------------- valeurs proposées
DEFAULT_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/d2r-save-manager"
DIR="${OPT[dir]:-$DEFAULT_DIR}"
# installation précédente : install.conf (sans le mot de passe)
PREV="$DIR/install.conf"
declare -A P=()
if [ -f "$PREV" ]; then
  while IFS='=' read -r k v; do [ -n "$k" ] && P["$k"]="$(printf '%b' "$v")"; done < <(sed -n 's/^\([a-z0-9-]*\)=\(.*\)$/\1=\2/p' "$PREV")
fi

# dossier des sauvegardes : Steam (Proton), puis Windows sous WSL
detect_saves() {
  local d
  for d in "$HOME"/.steam/steam/steamapps/compatdata/*/pfx/drive_c/users/steamuser/"Saved Games"/"Diablo II Resurrected" \
           "$HOME"/.local/share/Steam/steamapps/compatdata/*/pfx/drive_c/users/steamuser/"Saved Games"/"Diablo II Resurrected" \
           /mnt/c/Users/*/"Saved Games"/"Diablo II Resurrected"; do
    [ -d "$d" ] && { echo "$d"; return; }
  done
  echo "$HOME/Saved Games/Diablo II Resurrected"
}

# valeur : option, sinon installation précédente, sinon défaut
initial() { local k="$1" def="$2"; echo "${OPT[$k]:-${P[$k]:-$def}}"; }

# fuseau horaire de la machine : l'heure de la copie quotidienne est l'heure locale (UTC sinon, dans le conteneur)
detect_tz() {
  local tz=""
  tz="$(timedatectl show -p Timezone --value 2>/dev/null || true)"
  [ -n "$tz" ] || tz="$(readlink /etc/localtime 2>/dev/null | sed -n 's|.*/zoneinfo/||p')"
  [ -n "$tz" ] || tz="$(cat /etc/timezone 2>/dev/null || true)"
  echo "${tz:-UTC}"
}

# valeur d'un réglage de l'installation précédente (settings.json, une clé par ligne)
setting() { sed -n "s/^ *\"$1\" *: *\(.*[^,]\),\{0,1\} *$/\1/p" "$DIR/data/settings.json" 2>/dev/null | head -1; }

# question : affiche la valeur proposée, Entrée la garde
ask() {
  local var="$1" label="$2" def="$3" ans
  if [ "$YES" = 1 ] || [ ! -t 0 ]; then printf -v "$var" '%s' "$def"; return; fi
  read -r -p "  $label [$def] : " ans
  printf -v "$var" '%s' "${ans:-$def}"
}
ask_secret() {
  local var="$1" label="$2" def="$3" ans
  if [ "$YES" = 1 ] || [ ! -t 0 ]; then printf -v "$var" '%s' "$def"; return; fi
  read -r -s -p "  $label : " ans; echo
  printf -v "$var" '%s' "${ans:-$def}"
}
in_range() { [[ "$1" =~ ^[0-9]+$ ]] && [ "$1" -ge "$2" ] && [ "$1" -le "$3" ]; }

echo "D2R Save Manager $VERSION — installation Docker"
echo
echo "Application"
ask DIR "Dossier d'installation (compose, configuration)" "$DIR"
ask SAVES "Dossier des sauvegardes de Diablo II: Resurrected" "$(initial saves-dir "$(detect_saves)")"
ask PORT "Port" "$(initial port 8080)"
ask BIND "Adresse d'écoute (127.0.0.1 = cette machine seulement)" "$(initial bind 127.0.0.1)"
echo "Langues (en / fr)"
ask LANGUAGE "Langue de l'interface" "$(initial language fr)"
ask ITEM_LANGUAGE "Langue des objets" "$(initial item-language en)"
echo "Scans et mules"
ask SCAN "Intervalle entre deux scans, en minutes (0 = désactivé, 1440 au plus)" "$(initial scan-interval 10)"
# le conteneur ne voit pas les processus de l'hôte : le jeu n'est jamais détecté, d'où 0 par défaut
ask LIVE "Scan en continu pendant le jeu, en secondes (sans effet sous Docker : 0)" "$(initial live-scan 0)"
ask MULES "Motif des mules (expression régulière, insensible à la casse)" "$(initial mule-regex '^(Mule|Toto)')"
echo "Copie des sauvegardes (dossiers datés AAAAMMJJ ; réglages des horaires dans l'onglet « Sauvegardes »)"
ask BACKUP_DIR "Dossier des copies sur cette machine" "$(initial backup-dir "$DIR/backups")"
PREV_BACKUP="$( [ "$(setting backupEnabled)" = true ] && echo 1 || echo 0 )"
ask BACKUP "Copie automatique : 1 = activée, 0 = désactivée" "${OPT[backup]:-$PREV_BACKUP}"
ask TZ_NAME "Fuseau horaire (heure de la copie quotidienne)" "$(initial timezone "$(detect_tz)")"
echo "Base de données"
ask DB_TYPE "Type : h2, postgresql, mariadb (aussi MySQL), sqlserver" "$(initial db-type h2)"
DATA="$DIR/data"
case "$DB_TYPE" in
  h2)
    ask H2_PATH "Fichier de la base H2, sans extension" "$(initial h2-path "$DATA/db/d2r")"
    ask H2_CONSOLE "Console H2 (/h2-console) : 1 = activée, 0 = désactivée" "$(initial h2-console 0)"
    DB_HOST="" DB_PORT="" DB_NAME="" DB_USER="sa" DB_PASSWORD="" ;;
  postgresql|mariadb|sqlserver)
    case "$DB_TYPE" in postgresql) dp=5432 ;; mariadb) dp=3306 ;; *) dp=1433 ;; esac
    ask DB_HOST "Serveur (host.docker.internal = la machine hôte)" "$(initial db-host host.docker.internal)"
    ask DB_PORT "Port" "$(initial db-port $dp)"
    ask DB_NAME "Nom de la base" "$(initial db-name d2r)"
    ask DB_USER "Utilisateur" "$(initial db-user d2r)"
    ask_secret DB_PASSWORD "Mot de passe" "${OPT[db-password]:-}"
    H2_PATH="$DATA/db/d2r" H2_CONSOLE=0 ;;
  *) die "Type de base inconnu : $DB_TYPE" ;;
esac

# ---------------------------------------------------------------- validation
in_range "$PORT" 1 65535 || die "Le port doit être un nombre entre 1 et 65535."
in_range "$SCAN" 0 1440 || die "L'intervalle doit être un nombre entre 0 et 1440."
in_range "$LIVE" 0 3600 || die "Le scan en continu doit être un nombre de secondes entre 0 et 3600."
[[ "$BACKUP" =~ ^[01]$ ]] || die "La copie automatique vaut 0 ou 1."
case "$BACKUP_DIR" in /*) ;; *) die "Le dossier des copies doit être un chemin absolu." ;; esac
case "$BACKUP_DIR/" in "${SAVES%/}/"*) die "Le dossier des copies doit être en dehors du dossier des sauvegardes." ;; esac
[[ "$TZ_NAME" =~ ^[A-Za-z0-9_+/-]+$ ]] || die "Fuseau horaire invalide : $TZ_NAME"
[[ "$LANGUAGE" =~ ^(en|fr)$ && "$ITEM_LANGUAGE" =~ ^(en|fr)$ ]] || die "Les langues sont en ou fr."
[[ "$H2_CONSOLE" =~ ^[01]$ ]] || die "La console H2 vaut 0 ou 1."
if [ "$DB_TYPE" != h2 ]; then
  [ -n "$DB_HOST" ] && [ -n "$DB_NAME" ] && [ -n "$DB_USER" ] && in_range "$DB_PORT" 1 65535 \
    || die "Indiquez le serveur, le port, le nom de la base et l'utilisateur."
fi
# app.env : valeurs entre apostrophes (prises telles quelles par docker compose)
for v in "$MULES" "$DB_PASSWORD" "$DB_USER" "$DB_NAME" "$DB_HOST" "$SAVES" "$DIR" "$H2_PATH" "$BACKUP_DIR"; do
  [[ "$v" != *"'"* ]] || die "Les valeurs ne peuvent pas contenir d'apostrophe (')."
done
if [ ! -d "$SAVES" ]; then
  if [ "$YES" = 1 ] || [ ! -t 0 ]; then echo "  ! Le dossier des sauvegardes n'existe pas : $SAVES"
  else read -r -p "  Le dossier des sauvegardes n'existe pas. Continuer quand même ? [o/N] " r; [[ "$r" =~ ^[oOyY]$ ]] || exit 1; fi
fi
case "$H2_PATH" in /*) ;; *) die "Le chemin de la base H2 doit être absolu." ;; esac

# ---------------------------------------------------------------- image
if docker image inspect "$IMAGE:$VERSION" >/dev/null 2>&1 && [ ! -f "$PKG/image.tar.gz" ]; then
  info "Image $IMAGE:$VERSION déjà présente"
elif [ -f "$PKG/image.tar.gz" ]; then
  info "Chargement de l'image…"
  gunzip -c "$PKG/image.tar.gz" | docker load >/dev/null
else
  [ -n "$ROOT" ] || die "image.tar.gz manquant dans l'archive d'installation."
  info "Construction de l'image depuis les sources (quelques minutes la première fois)…"
  docker build -f "$PKG/Dockerfile" -t "$IMAGE:$VERSION" "$ROOT"
fi

# ---------------------------------------------------------------- fichiers
info "Écriture de la configuration dans $DIR"
H2_DIR="$(dirname "$H2_PATH")"
mkdir -p "$DIR" "$DATA" "$H2_DIR" "$BACKUP_DIR"
cp "$PKG/docker-compose.yml" "$DIR/docker-compose.yml"
cp "$PKG/uninstall.sh" "$DIR/uninstall.sh"
chmod +x "$DIR/uninstall.sh"

case "$DB_TYPE" in
  h2) URL="jdbc:h2:file:/db/$(basename "$H2_PATH")" ;;
  postgresql) URL="jdbc:postgresql://$DB_HOST:$DB_PORT/$DB_NAME" ;;
  mariadb) URL="jdbc:mariadb://$DB_HOST:$DB_PORT/$DB_NAME" ;;
  sqlserver) URL="jdbc:sqlserver://$DB_HOST:$DB_PORT;databaseName=$DB_NAME;encrypt=true;trustServerCertificate=true" ;;
esac
CONSOLE=false; [ "$H2_CONSOLE" = 1 ] && CONSOLE=true

# .env : interpolation de docker-compose.yml
cat > "$DIR/.env" <<EOF
D2R_VERSION=$VERSION
D2R_UID=$(id -u)
D2R_GID=$(id -g)
D2R_BIND=$BIND
D2R_PORT=$PORT
D2R_SAVES_DIR='$SAVES'
D2R_DATA_DIR='$DATA'
D2R_H2_DIR='$H2_DIR'
D2R_BACKUP_DIR='$BACKUP_DIR'
EOF
# app.env : variables de l'application (mot de passe compris) : lisible par vous seul
( umask 077; cat > "$DIR/app.env" <<EOF
D2R_LIVE_SCAN_SECONDS=$LIVE
TZ='$TZ_NAME'
D2R_DB_URL='$URL'
D2R_DB_USER='$DB_USER'
D2R_DB_PASSWORD='$DB_PASSWORD'
D2R_H2_CONSOLE=$CONSOLE
EOF
)
chmod 600 "$DIR/app.env"

# réglages modifiables ensuite dans l'interface : ceux posés par l'installeur sont réécrits à chaque installation,
# les autres (horaires des copies…) sont repris du fichier existant
json() { local s="${1//\\/\\\\}"; printf '%s' "${s//\"/\\\"}"; }
MANAGED='savesDir|language|itemLanguage|scanIntervalMinutes|liveScanSeconds|muleRegex|backupEnabled|backupDir'
KEEP=""
if [ -f "$DATA/settings.json" ]; then
  KEEP="$(sed -n 's/^ *\("[A-Za-z]*" *: *.*[^,]\),\{0,1\} *$/\1/p' "$DATA/settings.json" \
    | grep -Ev "^\"($MANAGED)\"" | sed 's/^/  /' | sed '$!s/$/,/' || true)"
fi
BACKUP_JSON=false; [ "$BACKUP" = 1 ] && BACKUP_JSON=true
{
  echo "{"
  echo "  \"savesDir\" : \"/saves\","
  echo "  \"language\" : \"$LANGUAGE\","
  echo "  \"itemLanguage\" : \"$ITEM_LANGUAGE\","
  echo "  \"scanIntervalMinutes\" : $SCAN,"
  echo "  \"liveScanSeconds\" : $LIVE,"
  echo "  \"muleRegex\" : \"$(json "$MULES")\","
  echo "  \"backupEnabled\" : $BACKUP_JSON,"
  if [ -n "$KEEP" ]; then echo "  \"backupDir\" : \"/backups\","; echo "$KEEP"; else echo "  \"backupDir\" : \"/backups\""; fi
  echo "}"
} > "$DATA/settings.json.new"
mv "$DATA/settings.json.new" "$DATA/settings.json"

# valeurs de cette installation, proposées à la prochaine (jamais le mot de passe)
conf() { printf '%s=%s\n' "$1" "$(printf '%s' "$2" | sed 's/\\/\\\\/g')"; }
{
  echo "# valeurs de la dernière installation (install.sh), sans le mot de passe"
  conf saves-dir "$SAVES"; conf port "$PORT"; conf bind "$BIND"; conf language "$LANGUAGE"
  conf item-language "$ITEM_LANGUAGE"; conf scan-interval "$SCAN"; conf live-scan "$LIVE"; conf mule-regex "$MULES"
  conf backup-dir "$BACKUP_DIR"; conf timezone "$TZ_NAME"
  conf db-type "$DB_TYPE"; conf h2-path "$H2_PATH"; conf h2-console "$H2_CONSOLE"; conf db-host "$DB_HOST"
  # avec H2, l'utilisateur est « sa » : il n'est pas proposé pour une autre base
  conf db-port "$DB_PORT"; conf db-name "$DB_NAME"; conf db-user "$([ "$DB_TYPE" = h2 ] || echo "$DB_USER")"
} > "$DIR/install.conf"

# ---------------------------------------------------------------- démarrage
info "Démarrage du conteneur…"
(cd "$DIR" && docker compose up -d --force-recreate >/dev/null)
URL_APP="http://$([ "$BIND" = 0.0.0.0 ] && echo 127.0.0.1 || echo "$BIND"):$PORT/"
if ! command -v curl >/dev/null; then
  echo "  ➜ Conteneur lancé : $URL_APP (curl absent : démarrage non vérifié)"
  exit 0
fi
for _ in $(seq 120); do
  if curl -fsS -o /dev/null "${URL_APP}api/status" 2>/dev/null; then
    echo
    echo "  ➜ D2R Save Manager est démarré : $URL_APP"
    echo "    Journaux : docker logs -f d2r-save-manager — désinstallation : $DIR/uninstall.sh"
    exit 0
  fi
  sleep 1
done
die "L'application n'a pas répondu en 2 minutes. Journaux : docker logs d2r-save-manager"
