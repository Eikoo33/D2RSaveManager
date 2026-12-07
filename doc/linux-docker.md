# Installation Linux (Docker)

[← Index](../llm.md)

Sous Linux, l'application tourne dans un conteneur Docker, géré par `docker compose` comme un service : `restart: unless-stopped`. L'installeur `install.sh` pose les mêmes questions que le setup Windows (voir [windows-service.md](windows-service.md)). Il est livré dans l'archive `d2r-save-manager-linux-<version>.tar.gz`, construite par `installer/linux/build.sh`.

## Fichiers (`installer/linux/`)

| Fichier | Rôle |
|---|---|
| `Dockerfile` | image en trois étapes : front (`node:22`), jar (`maven:3.9-eclipse-temurin-21`), exécution (`eclipse-temurin:21-jre`). Contexte : la racine du dépôt (`.dockerignore` n'y laisse que `backend/` et `frontend/`) |
| `docker-compose.yml` | le service `app` (conteneur `d2r-save-manager`) : port, volumes, utilisateur, `app.env`, `host.docker.internal` |
| `install.sh` | installeur interactif, ou sans question (`--yes` et options `--clé=valeur`) |
| `uninstall.sh` | copié dans le dossier d'installation ; `--purge` supprime aussi l'image et les données, sans question |
| `build.sh` | construit l'image, puis l'archive `installer/dist/d2r-save-manager-linux-<version>.tar.gz` (image `docker save` compressée, compose, scripts, `VERSION`, `LISEZMOI.txt`) |

## Image

- **Le backend sert le front.** `SPRING_WEB_RESOURCES_STATIC_LOCATIONS=file:/app/web/` : un seul port, 8080 dans le conteneur.
- **Écoute.** `SERVER_ADDRESS=0.0.0.0` : dans le conteneur, l'application écoute sur toutes les interfaces. C'est la publication du port, sur `127.0.0.1` par défaut, qui limite l'accès à la machine hôte.
- **Volumes.** `/saves` reçoit les sauvegardes (`D2R_SAVES_DIR=/saves`), `/data` les réglages, le cache et les journaux (`HOME=/data`, `-Dd2r.settings-file=/data/settings.json`), `/db` le dossier de la base H2, et `/backups` les copies datées des sauvegardes (`D2R_BACKUP_DIR=/backups`).
- **Fuseau horaire.** `TZ` (dans `app.env`) donne l'heure locale de la JVM, donc l'heure de la copie quotidienne et la date du dossier `AAAAMMJJ`. Sans lui, le conteneur est en UTC.
- **Utilisateur.** Le conteneur tourne sous n'importe quel UID : `user:` dans le compose prend celui qui installe. Les fichiers déplacés par l'archivage lui appartiennent donc.
- **`HEALTHCHECK`.** Il interroge `/api/status` (avec `wget`, sinon `curl`).

## Installation

```bash
tar xzf d2r-save-manager-linux-0.11.0.tar.gz && cd d2r-save-manager-0.11.0
./install.sh                     # questions
./install.sh --yes --saves-dir="$HOME/saves" --port=8090 --db-type=postgresql --db-password=…
installer/linux/install.sh       # depuis le dépôt : l'image est construite par docker build
```

Prérequis : Docker Engine et le plugin `docker compose`, utilisables sans `sudo` (groupe `docker`).

Questions et options :

| Question | Option | Défaut |
|---|---|---|
| Dossier d'installation | `--dir` | `${XDG_DATA_HOME:-~/.local/share}/d2r-save-manager` |
| Dossier des sauvegardes | `--saves-dir` | détecté : Steam / Proton (`compatdata/*/pfx/drive_c/users/steamuser/Saved Games/…`), puis `/mnt/c/Users/*/Saved Games/…` (WSL) |
| Port, adresse d'écoute | `--port`, `--bind` | 8080, `127.0.0.1` |
| Langues | `--language`, `--item-language` | `fr`, `en` |
| Scans, mules | `--scan-interval`, `--live-scan` (0–3600), `--mule-regex` | 10, **0**, `^(Mule\|Toto)` |
| Copie des sauvegardes | `--backup-dir` (dossier de l'hôte monté sur `/backups`, absolu, hors des sauvegardes), `--backup=0\|1` | `<dir>/backups`, valeur de l'installation précédente (`backupEnabled` de `settings.json`) sinon 0 |
| Fuseau horaire | `--timezone` | détecté : `timedatectl`, lien `/etc/localtime`, `/etc/timezone`, sinon `UTC` |
| Base | `--db-type=h2\|postgresql\|mariadb\|sqlserver` | `h2` |
| H2 | `--h2-path` (fichier sans extension, absolu), `--h2-console=0\|1` | `<dir>/data/db/d2r`, 0 |
| Autre base | `--db-host`, `--db-port`, `--db-name`, `--db-user`, `--db-password` | `host.docker.internal` (la machine hôte), port du type, `d2r`, `d2r` |

Le scan en continu vaut 0 par défaut : le conteneur ne voit pas les processus de l'hôte, donc le jeu n'est jamais détecté.

Fichiers écrits dans le dossier d'installation :

| Fichier | Contenu |
|---|---|
| `docker-compose.yml`, `uninstall.sh` | copiés de l'archive |
| `.env` | interpolation du compose : version de l'image, UID / GID, adresse et port, dossiers des sauvegardes, des données, de la base H2 et des copies (`D2R_BACKUP_DIR`) |
| `app.env` (droits 600) | variables de l'application : `D2R_LIVE_SCAN_SECONDS`, `TZ`, `D2R_DB_URL`, `D2R_DB_USER`, `D2R_DB_PASSWORD`, `D2R_H2_CONSOLE` |
| `install.conf` | valeurs de l'installation, proposées à la suivante (jamais le mot de passe ; pas l'utilisateur `sa` de H2) |
| `data/settings.json` | langues, intervalle, scan en continu, motif des mules, `backupEnabled` ; `savesDir` vaut `/saves` et `backupDir` `/backups` |

Règles :
- **Apostrophes.** Les valeurs de `.env` et `app.env` sont entre apostrophes, prises telles quelles par compose (`$` compris). Une valeur ne peut donc pas contenir d'apostrophe.
- **Réécriture de `settings.json`.** Les clés posées par l'installeur sont réécrites à chaque installation. Les autres (horaires des copies : `backupOnStartup`, `backupGameIntervalMinutes`, `backupDailyTime`…) sont reprises du fichier existant, ligne à ligne (`sed`, une clé par ligne).
- **Copies.** Le dossier des copies est créé par `install.sh` (il appartient donc à l'utilisateur, pas à root). Dans l'interface, il faut garder `/backups` : un autre chemin serait dans le conteneur, perdu à sa recréation. `uninstall.sh` ne supprime jamais les copies et rappelle leur emplacement.
- **Démarrage.** L'installation recrée le conteneur (`docker compose up -d --force-recreate`), puis attend jusqu'à 2 minutes que `/api/status` réponde.
- **Désinstallation.** `docker compose down`. Sur confirmation, l'image est supprimée, ainsi que les données. Seuls les fichiers créés par l'application sont supprimés (`settings.json`, `parse-cache.bin`, fichiers `.mv.db` / `.trace.db` / `.lock.db` de la base), puis les dossiers devenus vides.

## Construire l'archive

```bash
installer/linux/build.sh         # Docker requis ; installer/dist/d2r-save-manager-linux-<version>.tar.gz
```

Sans Docker, on peut tester `install.sh` avec une fausse commande `docker` placée en tête du `PATH`, qui note ses arguments. On peut aussi tester l'application comme dans le conteneur : lancer le jar avec les variables du `Dockerfile` et des dossiers temporaires.
