# Configuration

[← Index](../../llm.md)

Environment variables, JVM properties and `settings.json`. The order of precedence (`RG-REG-01`, `RG-REG-02` of the [functional specification](../functional/functional-specification.md)) is described in [business-rules.md](../functional/business-rules.md).

| Variable | Default |
|---|---|
| `D2R_SAVES_DIR` | automatic detection |
| `D2R_LANGUAGE` | `fr` (interface) |
| `D2R_ITEM_LANGUAGE` | `en` (items) |
| `D2R_SCAN_INTERVAL` | `10` (minutes) |
| `D2R_LIVE_SCAN_SECONDS` | `2` (live scan while the game is running, 0 = disabled) |
| `D2R_MULE_REGEX` | `^(Mule\|Toto)` |
| `D2R_BACKUP_ENABLED` | `false` (automatic backup of the saves) |
| `D2R_BACKUP_DIR` | empty (backup folder) |
| `D2R_BACKUP_ON_STARTUP` | `true` |
| `D2R_BACKUP_GAME_INTERVAL` | `30` (minutes, during the game; 0 = no game-related backup) |
| `D2R_BACKUP_DAILY_TIME` | `22:00` (local time; empty = none) |
| `D2R_BACKUP_GIT` | `false` (commit and push of the saves folder after each backup, if it is in a git repository; only if automatic backup is enabled) |
| `D2R_BACKUP_GIT_MESSAGE` | `Sauvegarde D2R du {date} à {time} ({trigger})` (template of the commit message; empty = default) |
| `GIT_SSH_COMMAND` | Rust backend only: if present (even empty), the push without SSH key keeps it and does not add `BatchMode=yes` (see `business-rules.md`) |
| `D2R_GIT` | empty = `git` from the `PATH` (git executable for the commit / push; the Windows service sets the embedded MinGit here, `{app}\git\cmd\git.exe`) |
| `TZ` | the machine's time zone (the time of the daily backup is the JVM's local time) |
| `D2R_DB_URL` | `jdbc:h2:file:~/.d2r-save-manager/db/d2r` |
| `D2R_DB_USER` / `D2R_DB_PASSWORD` | `sa` / vide |
| `D2R_DB_DDL` | `update` |
| `D2R_H2_CONSOLE` | `false` (console on `/h2-console/`, also relayed by the front end) |
| `PORT` | 8080 |
| `SPRING_WEB_RESOURCES_STATIC_LOCATIONS` | none (the backend only serves the API); the Windows service sets `file:{app}/web/` here to serve the compiled front end |
| `SERVER_ADDRESS` | `127.0.0.1` |
| `FRONT_PORT` | 5173 |
| `REBUILD=1` | forces the backend to be recompiled |

JVM property: `-Dd2r.settings-file=<path>`, to use another `settings.json`, for example in tests.

The Rust backend (`d2r-server.exe`, migration) reads the same properties: each one from its last `--name=value` argument, else its last `-Dname=value` argument (the form the Windows setup passes to the JVM), else its environment variable, else the default above. Property names are those of `application.properties` (`d2r.saves-dir`, `d2r.settings-file`, `server.port`, `server.address`, `spring.web.resources.static-locations`…); `D2R_SETTINGS_FILE` is the variable of `d2r.settings-file`, and `SERVER_PORT` wins over `PORT`. `SPRING_WEB_RESOURCES_STATIC_LOCATIONS` (`file:<folder>/`) also serves the compiled front end there. The `D2R_DB_*` and `D2R_H2_CONSOLE` variables do not apply (no database). An invalid value (for example a port that is not a number) refuses to start, with the name of the property.

Logs of the Rust backend: written to the console and to `logs/d2r-save-manager.log` in the data folder (the folder of `settings.json`), at the INFO level, with the local time (`2026-12-09T22:01:35.823+01:00`) and messages in English. The file rolls by size, like the WinSW log of the Java service: beyond `d2r.log.max-size-mb` (variable `D2R_LOG_MAX_SIZE_MB`, an integer in MiB, at least 1, default 10; not in the Java) it becomes `d2r-save-manager.1.log`, the older ones shift up to `.5.log` and the oldest is lost. If the file cannot be opened, the logs stay on the console, with a warning. The level cannot be set.

Only one Rust backend runs per data folder: it holds an exclusive lock on `d2r-save-manager.lock` of that folder (the file stays after the stop and can be deleted). A second launch on the same folder opens the interface of the running one in the default browser (`http://<server.address>:<server.port>/` of its own configuration, `127.0.0.1` / `::1` for a generic address) and ends.

Notification-area icon of the Rust backend: `d2r.tray` / `D2R_TRAY` (boolean, `true` by default; `false` for a service or the tests). Its menu (open the interface, back up now, rescan, status of the game and of the last backup, quit) follows the interface `language`.

Settings editable in the interface, stored in `~/.d2r-save-manager/settings.json`:
- ⚙ Settings: `savesDir`, `language`, `itemLanguage`, `muleRegex`;
- **Scans** tab: `scanIntervalMinutes`, `liveScanSeconds`;
- **Backups** tab: `backupEnabled`, `backupDir`, `backupOnStartup`, `backupGameIntervalMinutes`, `backupDailyTime`, `backupGit`, `backupGitMessage`, `backupGitSshKey` (SSH private key for the push, entered path converted by `AppSettings.localPath`; empty = the machine's ssh; no environment variable).

Environment variables only give the default values: a key present in `settings.json` wins. The file is written by Jackson, one key per line, non-ASCII characters escaped (`\u00E9`): the Windows setup re-reads it line by line to keep the keys it does not manage (see [windows-service.md](../installation/windows-service.md)). Line endings are the system's (`\r\n` on Windows). The Rust backend (migration) writes the same format, but goes through a temporary file (`settings.json.tmp`) that is then renamed; it does not keep unknown keys either, and rejects a mule pattern with lookaround or backreference (validation by the `regex` crate). The Rust backend runs on Windows only: it always writes `\r\n` line endings, and an entered path is used as is (no `F:\…` → `/mnt/f/…` conversion, no search in `/mnt/c/Users`).

Windows service: `settings.json` is in `C:\ProgramData\D2RSaveManager`, written by the setup, and the variables are in `D2RSaveManagerService.xml` (see [windows-service.md](../installation/windows-service.md)).

In the same folder as `settings.json` (so also with `-Dd2r.settings-file`), `parse-cache.bin` keeps the saves already parsed. It can be deleted safely: everything will be re-read at the next launch. The Rust backend (migration) does not have this file: its cache stays in memory and is rebuilt at each startup (see the [migration plan](../migration/migration-plan.md), § 6). The Rust backend keeps, in the same folder, the scan and backup histories instead of the database: `history/scans.json` (with the reference of the next comparison: deleting it gives a full rewrite at the next scan) and `history/backups.json` (last 500 backups); an unreadable file is ignored with a warning and the history starts empty. With an SSH key (`backupGitSshKey`), `known_hosts` keeps the fingerprint of the git servers there, accepted on the first connection.
