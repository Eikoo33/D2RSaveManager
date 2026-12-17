# Configuration

[← Index](../../llm.md)

Properties of the backend (`d2r-server`, module `config`) and `settings.json`. The order of precedence (`RG-REG-01` of the [functional specification](../functional/functional-specification.md)) is described in [business-rules.md](../functional/business-rules.md).

## Properties

Each property is read, in this order:
1. its last `--name=value` argument;
2. else its last `-Dname=value` argument (a form kept for the Windows setup, which passes the settings file that way);
3. else its environment variable;
4. else its default.

An invalid value (a port or an interval that is not an integer, a boolean other than `true` / `false` / `on` / `off` / `yes` / `no` / `1` / `0`, a log size under 1) refuses to start, with the name of the property and the value (`Invalid value of d2r.port: 'abc'`). Integers are trimmed and may be signed. Unknown arguments are ignored, the names read by versions up to 0.17 included (`server.port`, `server.address`, `spring.web.resources.static-locations` and their variables `SERVER_PORT`, `PORT`, `SERVER_ADDRESS`, `SPRING_WEB_RESOURCES_STATIC_LOCATIONS`) too: they were renamed without compatibility (user decision, 2026-12-10). The configuration is tested without starting the server.

| Property | Variable | Default |
|---|---|---|
| `d2r.saves-dir` | `D2R_SAVES_DIR` | automatic detection: `%USERPROFILE%\Saved Games\Diablo II Resurrected`, else that folder under the home folder |
| `d2r.language` | `D2R_LANGUAGE` | `en` (interface; user decision, 2026-12-17). A language is read regardless of case, surrounding spaces and region (`FR`, `fr-CA`); an unknown one, here or in `settings.json`, is English, with a warning in the log; a blank one is the default here, and leaves the configured one in `settings.json` |
| `d2r.item-language` | `D2R_ITEM_LANGUAGE` | `en` (items) |
| `d2r.scan.interval-minutes` | `D2R_SCAN_INTERVAL` | `10` (minutes, 0 = disabled) |
| `d2r.scan.live-seconds` | `D2R_LIVE_SCAN_SECONDS` | `2` (live scan while the game is running, 0 = disabled) |
| `d2r.mule-regex` | `D2R_MULE_REGEX` | `^(Mule\|Toto)` |
| `d2r.backup.enabled` | `D2R_BACKUP_ENABLED` | `false` (automatic backup of the saves) |
| `d2r.backup.dir` | `D2R_BACKUP_DIR` | empty (backup folder) |
| `d2r.backup.on-startup` | `D2R_BACKUP_ON_STARTUP` | `true` |
| `d2r.backup.game-interval-minutes` | `D2R_BACKUP_GAME_INTERVAL` | `30` (minutes, during the game; 0 = no game-related backup) |
| `d2r.backup.daily-time` | `D2R_BACKUP_DAILY_TIME` | `22:00` (local time of the machine, `H:mm` or `HH:mm`, served and written back as `HH:mm`: `7:05` becomes `07:05`; empty = none; invalid = `22:00`) |
| `d2r.backup.git` | `D2R_BACKUP_GIT` | `false` (commit and push of the saves folder after each backup, if it is in a git repository; only if automatic backup is enabled) |
| `d2r.backup.git-message` | `D2R_BACKUP_GIT_MESSAGE` | empty = the default message of the interface language, `D2R backup of {date} at {time} ({trigger})` in English, `Sauvegarde D2R du {date} à {time} ({trigger})` in French (template of the commit message); a value equal to the default of another language is read as the default of the interface language |
| `d2r.git` | `D2R_GIT` | empty = `git` from the `PATH` (git executable for the commit / push) |
| `d2r.settings-file` | `D2R_SETTINGS_FILE` | `%USERPROFILE%\.d2r-save-manager\settings.json`; its folder is the **data folder** (see [storage.md](storage.md)) |
| `d2r.log.max-size-mb` | `D2R_LOG_MAX_SIZE_MB` | `10` (size of the log file before it rolls, in MiB, at least 1) |
| `d2r.tray` | `D2R_TRAY` | `true` (notification-area icon; `false` for the tests or a run without a session) |
| `d2r.port` | `D2R_PORT` | `8080` (0 = any free port) |
| `d2r.address` | `D2R_ADDRESS` | `127.0.0.1` |
| `d2r.web-dir` | `D2R_WEB_DIR` | none: the backend only serves the API. A folder (`C:/app/web/` or `C:/app/web`, final slash optional; no `file:` prefix) serves the compiled front end of that folder on every path outside `/api`, with a `Cache-Control` per file (see [architecture.md](architecture.md)) |

Other variables read:
- `GIT_SSH_COMMAND`: if it is present (even empty), the push without an SSH key keeps it and does not add `BatchMode=yes` (see [business-rules.md](../functional/business-rules.md));
- `USERPROFILE`: Windows profile where the saves folder is looked for.

## Settings editable in the interface (`settings.json`)

Stored in `settings.json` of the data folder:
- ⚙ Settings: `savesDir`, `language`, `itemLanguage`, `muleRegex`, `showMiscItems` (`false` by default, no property: whether the miscellaneous items, potions, tomes, scrolls…, are listed in the item lists; an input of the scan: changing it scans the saves again, `RG-OBJ-01`);
- **Scans** tab: `scanIntervalMinutes`, `liveScanSeconds`;
- **Backups** tab: `backupEnabled`, `backupDir`, `backupOnStartup`, `backupGameIntervalMinutes`, `backupDailyTime` (a valid time of the file is normalized to `HH:mm`, an invalid one is ignored), `backupGit`, `backupGitMessage`, `backupGitSshKey` (SSH private key for the push, path used as typed; empty = the machine's ssh; no property).

The properties only give the default values: a key present in `settings.json` wins (except `d2r.saves-dir`, which wins over the saved folder). The file (`d2r-infra` `JsonSettingsStore`) is written one key per line, non-ASCII characters escaped (`é`), with `\r\n` line endings, through a temporary file (`settings.json.tmp`) then renamed. The Windows installer re-reads it line by line to keep the keys it does not set (see [windows-installer.md](../installation/windows-installer.md)): do not change this format. Unknown keys are not kept; a value of the wrong type is ignored. A mule pattern is validated by the `regex` crate: a pattern with lookaround or a back-reference is refused. An entered path is used as typed, trimmed of the Unicode whitespace (`str::trim`: no-break spaces included, control characters kept).

## Logs

Written to the console (`d2r-server.exe`; `d2r-save-manager.exe` only when its output is redirected) and to `logs/d2r-save-manager.log` in the data folder, from the INFO level, with the local time (`2026-12-09T22:01:35.823+01:00`) and messages in English. Beyond `d2r.log.max-size-mb`, the file becomes `d2r-save-manager.1.log`, the older ones shift up to `.5.log` and the oldest is lost. If the file cannot be opened, the logs stay on the console, with a warning. The level cannot be set.

## Single instance

Only one backend runs per data folder: it holds an exclusive lock on `d2r-save-manager.lock` of that folder (the system releases it when the process ends, even abruptly; the file stays and can be deleted). A second launch on the same folder starts nothing: it opens the interface of the running one in the default browser (`http://<d2r.address>:<d2r.port>/` of its own configuration, `127.0.0.1` / `::1` for a generic address `0.0.0.0` / `::`) and ends with success.

## Notification-area icon

`d2r.tray` / `D2R_TRAY` (`true` by default). Its menu (open the interface, back up now, rescan, status of the game and of the last backup, quit) follows the interface `language`. A failure to show the icon is logged and the server goes on without it.
