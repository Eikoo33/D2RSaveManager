# Installation Linux (Podman)

[← Index](../../llm.md)

Sous Linux, l'application tourne dans un conteneur **Podman sans root**, lancé comme service systemd de l'utilisateur par une unité **Quadlet** (`~/.config/containers/systemd/d2r-save-manager.container`). L'installeur `install.sh` pose les mêmes questions que le setup Windows (voir [windows-service.md](windows-service.md)). Il est livré dans l'archive `d2r-save-manager-linux-<version>.tar.gz`, construite par `installer/linux/build.sh`.

Jusqu'à la 0.11, l'installation passait par Docker et `docker compose` ; `install.sh` remplace une telle installation (voir « Migration depuis Docker »).

## Fichiers (`installer/linux/`)

| Fichier | Rôle |
|---|---|
| `Containerfile` | image en trois étapes : front (`node:22`), jar (`maven:3-eclipse-temurin-27`, il n'y a pas de tag `3.9-…` pour Java 27), exécution (`eclipse-temurin:27-jre`). Noms d'images complets (`docker.io/library/…`) : Podman ne résout pas les noms courts sans terminal. Contexte : la racine du dépôt (`.containerignore` n'y laisse que `backend/` et `frontend/`) |
| `install.sh` | installeur interactif, ou sans question (`--yes` et options `--clé=valeur`) ; écrit l'unité Quadlet et démarre le service |
| `uninstall.sh` | copié dans le dossier d'installation ; `--purge` supprime aussi l'image et les données, sans question |
| `build.sh` | construit l'image (`podman build --format docker`), puis l'archive `installer/dist/d2r-save-manager-linux-<version>.tar.gz` (image `podman save` compressée, scripts, `VERSION`, `LISEZMOI.txt`) |

## Image

- **Format.** `podman build --format docker` : le format OCI, par défaut sous Podman, ignore `HEALTHCHECK`. Les images construites ou chargées sont nommées `localhost/d2r-save-manager:<version>`.
- **Le backend sert le front.** `SPRING_WEB_RESOURCES_STATIC_LOCATIONS=file:/app/web/` : un seul port, 8080 dans le conteneur.
- **Écoute.** `SERVER_ADDRESS=0.0.0.0` : dans le conteneur, l'application écoute sur toutes les interfaces. C'est la publication du port (`PublishPort`), sur `127.0.0.1` par défaut, qui limite l'accès à la machine hôte.
- **Volumes.** `/saves` reçoit les sauvegardes (`D2R_SAVES_DIR=/saves`), `/data` les réglages, le cache et les journaux (`HOME=/data`, `-Dd2r.settings-file=/data/settings.json`), `/db` le dossier de la base H2, et `/backups` les copies datées des sauvegardes (`D2R_BACKUP_DIR=/backups`).
- **Fuseau horaire.** `TZ` (dans `app.env`) donne l'heure locale de la JVM, donc l'heure de la copie quotidienne et la date du dossier `AAAAMMJJ`. Sans lui, le conteneur est en UTC.
- **`HEALTHCHECK`.** Il interroge `/api/status` par `/dev/tcp` de bash et attend un code 200 : l'image `eclipse-temurin:27-jre` n'a ni `wget` ni `curl` ; `podman healthcheck run d2r-save-manager` le lance à la main.

## Service (unité Quadlet)

`install.sh` écrit `~/.config/containers/systemd/d2r-save-manager.container` (ou sous `$XDG_CONFIG_HOME`). Au `systemctl --user daemon-reload`, le générateur Quadlet en tire le service `d2r-save-manager.service`. Une unité Quadlet ne s'active pas (`systemctl enable`) : c'est sa section `[Install]` (`WantedBy=default.target`) qui la lance au démarrage de la session.

| Clé | Rôle |
|---|---|
| `Image=localhost/d2r-save-manager:<version>` | image chargée ou construite par l'installeur |
| `UserNS=keep-id` | le processus du conteneur a l'UID / GID de l'utilisateur : les fichiers déplacés dans les sauvegardes et les fichiers de `/data`, `/db`, `/backups` lui appartiennent |
| `SecurityLabelDisable=true` | pas de réétiquetage SELinux (`:Z`) des dossiers de l'utilisateur, sauvegardes du jeu comprises |
| `PublishPort=<adresse>:<port>:8080` | `127.0.0.1` par défaut |
| `Volume=<hôte>:/saves`, `/data`, `/db`, `/backups` | chemins écrits sans guillemets (Quadlet garderait les guillemets dans la valeur) ; une espace est permise |
| `EnvironmentFile=<dir>/app.env` | variables de l'application |
| `Restart=always`, `TimeoutStartSec=300` | redémarre après un plantage |

Commandes utiles : `systemctl --user status|restart|stop d2r-save-manager`, `journalctl --user -u d2r-save-manager -f`, `podman logs d2r-save-manager`.

**Démarrage avec la machine.** Les services d'un utilisateur ne tournent que pendant sa session, sauf avec le « linger ». `install.sh` l'active (`loginctl enable-linger`) s'il ne l'est pas ; s'il n'en a pas le droit, il affiche la commande `sudo` à lancer. `uninstall.sh` le laisse, car d'autres services peuvent en dépendre. `D2R_NO_LINGER=1` empêche l'installeur d'y toucher (tests).

## Installation

```bash
tar xzf d2r-save-manager-linux-0.17.0.tar.gz && cd d2r-save-manager-0.17.0
./install.sh                     # questions
./install.sh --yes --saves-dir="$HOME/saves" --port=8090 --db-type=postgresql --db-password=…
installer/linux/install.sh       # depuis le dépôt : l'image est construite par podman build
```

Prérequis : Podman 4.4 ou plus récent (Quadlet), utilisé sans root, et le systemd de l'utilisateur (`systemctl --user` ; sous WSL, `systemd=true` dans `/etc/wsl.conf`). `install.sh` refuse d'être lancé en root.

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
| Autre base | `--db-host`, `--db-port`, `--db-name`, `--db-user`, `--db-password` | `host.containers.internal` (la machine hôte, ajoutée par Podman dans `/etc/hosts` ; la base doit écouter sur une adresse autre que `127.0.0.1`), port du type, `d2r`, `d2r` |

Le scan en continu vaut 0 par défaut : le conteneur ne voit pas les processus de l'hôte, donc le jeu n'est jamais détecté.

Fichiers écrits :

| Fichier | Contenu |
|---|---|
| `~/.config/containers/systemd/d2r-save-manager.container` | l'unité Quadlet (voir plus haut), réécrite à chaque installation |
| `<dir>/uninstall.sh` | copié de l'archive |
| `<dir>/app.env` (droits 600) | variables de l'application : `D2R_LIVE_SCAN_SECONDS`, `TZ`, `D2R_DB_URL`, `D2R_DB_USER`, `D2R_DB_PASSWORD`, `D2R_H2_CONSOLE` |
| `<dir>/install.conf` | valeurs de l'installation, proposées à la suivante et relues par `uninstall.sh` (jamais le mot de passe ; pas l'utilisateur `sa` de H2) |
| `<dir>/data/settings.json` | langues, intervalle, scan en continu, motif des mules, `backupEnabled` ; `savesDir` vaut `/saves` et `backupDir` `/backups` |

Règles :
- **`app.env`.** `podman --env-file` prend chaque valeur telle quelle jusqu'à la fin de la ligne : pas d'apostrophes, et tous les caractères sont permis (y compris `'`, `"`, `$`, `#` dans un mot de passe), sauf le retour à la ligne.
- **Chemins.** Ils vont dans l'unité Quadlet, que systemd interprète : `%`, `$`, `\`, `"`, `'` et `:` (séparateur des volumes) y sont refusés.
- **Réécriture de `settings.json`.** Les clés posées par l'installeur sont réécrites à chaque installation. Les autres (horaires des copies : `backupOnStartup`, `backupGameIntervalMinutes`, `backupDailyTime`…) sont reprises du fichier existant, ligne à ligne (`sed`, une clé par ligne).
- **Copies.** Le dossier des copies est créé par `install.sh`, il appartient donc à l'utilisateur. Dans l'interface, il faut garder `/backups` : un autre chemin serait dans le conteneur, perdu à sa recréation. `uninstall.sh` ne supprime jamais les copies et rappelle leur emplacement. L'image n'a pas `git` : l'option git de l'onglet indique « commande git introuvable ».
- **Démarrage.** `systemctl --user daemon-reload`, vérification que le service a été généré (sinon l'erreur de Quadlet est affichée), `systemctl --user restart`, puis attente, jusqu'à 2 minutes, que `/api/status` réponde.
- **Désinstallation.** Arrêt du service, suppression du conteneur et de l'unité Quadlet, `daemon-reload`. Sur confirmation, l'image est supprimée, ainsi que les données. Seuls les fichiers créés par l'application sont supprimés (`settings.json`, `parse-cache.bin`, fichiers `.mv.db` / `.trace.db` / `.lock.db` de la base), puis les dossiers devenus vides.

## Migration depuis Docker

Si le dossier d'installation contient un `docker-compose.yml` (installation 0.11 ou antérieure), `install.sh` lance `docker compose down` (si Docker est encore là), retire `docker-compose.yml` et `.env`, puis installe le service Podman. `install.conf`, `data/` (réglages, base H2) et les copies sont repris tels quels : le conteneur Docker tournait déjà avec l'UID de l'utilisateur. L'image Docker n'est pas supprimée (`docker image rm d2r-save-manager:<version>`).

## Construire l'archive

```bash
installer/linux/build.sh         # Podman requis ; installer/dist/d2r-save-manager-linux-<version>.tar.gz
```

**Tester sans créer de service.** On peut tester `install.sh` / `uninstall.sh` sans rien installer dans systemd :
- placer en tête du `PATH` une fausse commande `systemctl`, qui génère le service avec `QUADLET_UNIT_DIRS=… /usr/libexec/podman/quadlet -dryrun -user` et lance directement sa ligne `ExecStart` (sans `--cidfile`, `--cgroups=split`, `--sdnotify=conmon`) ;
- prendre un `XDG_CONFIG_HOME` temporaire, des dossiers temporaires, un autre port que 8080, et `D2R_NO_LINGER=1`.
