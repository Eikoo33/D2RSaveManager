# Configuration

[← Index](../../llm.md)

The properties of the backend and the file `settings.json`. The module `config` of `d2r-server` reads the properties and builds the configuration of the server. The order of precedence ([`RG-REG-01`](../functional/functional-specification.md#rg-reg-01) of the [functional specification](../functional/functional-specification.md)) is described in [business-rules.md](../functional/business-rules.md).

## Properties

Each property is read, in this order:
1. its last `--name=value` argument;
2. else its last `-Dname=value` argument;
3. else its environment variable;
4. else its default.

**Invalid values.** The server refuses to start on an invalid value. The message gives the name of the property and the value (`Invalid value of d2r.port: 'abc'`). Invalid values are:

- a port or an interval that is not an integer;
- a boolean other than `true` / `false` / `on` / `off` / `yes` / `no` / `1` / `0`;
- a log size or a number of log files under 1.

Integers are trimmed and may be signed.

**Unknown arguments** are ignored. So are the names of versions up to 0.17 included, which are not read:

- `server.port`, `server.address`, `spring.web.resources.static-locations`;
- their variables `SERVER_PORT`, `PORT`, `SERVER_ADDRESS`, `SPRING_WEB_RESOURCES_STATIC_LOCATIONS`.

The configuration is tested without starting the server.

| Property | Variable | Default and meaning |
|---|---|---|
| `d2r.saves-dir` | `D2R_SAVES_DIR` | automatic detection: `%USERPROFILE%\Saved Games\Diablo II Resurrected`, else that folder under the home folder |
| `d2r.language` | `D2R_LANGUAGE` | `en`: the interface language, see [Languages](#languages) |
| `d2r.item-language` | `D2R_ITEM_LANGUAGE` | `en`: the language of the items |
| `d2r.scan.interval-minutes` | `D2R_SCAN_INTERVAL` | `10`: minutes between two scheduled scans; 0 = disabled |
| `d2r.scan.live-seconds` | `D2R_LIVE_SCAN_SECONDS` | `2`: the live scan while the game is running; 0 = disabled |
| `d2r.mule-regex` | `D2R_MULE_REGEX` | `^(Mule\|Toto)`: the pattern of the names of the mules |
| `d2r.backup.enabled` | `D2R_BACKUP_ENABLED` | `false`: automatic backup of the saves |
| `d2r.backup.dir` | `D2R_BACKUP_DIR` | empty: the backup folder |
| `d2r.backup.on-startup` | `D2R_BACKUP_ON_STARTUP` | `true`: a backup at start-up |
| `d2r.backup.game-interval-minutes` | `D2R_BACKUP_GAME_INTERVAL` | `30`: minutes between two backups during the game; 0 = no game-related backup |
| `d2r.backup.daily-time` | `D2R_BACKUP_DAILY_TIME` | `22:00`: the time of the daily backup, see [Daily time](#daily-time) |
| `d2r.backup.git` | `D2R_BACKUP_GIT` | `false`: commit and push of the saves folder after each backup, if it is in a git repository; only if automatic backup is enabled |
| `d2r.backup.git-message` | `D2R_BACKUP_GIT_MESSAGE` | empty = the default message: the template of the commit message, see [Commit message](#commit-message) |
| `d2r.git` | `D2R_GIT` | empty = `git` from the `PATH`: the git executable for the commit / push |
| `d2r.settings-file` | `D2R_SETTINGS_FILE` | `%USERPROFILE%\.d2r-save-manager\settings.json`: the settings file, see below the table |
| `d2r.log.max-size-mb` | `D2R_LOG_MAX_SIZE_MB` | `10`: the size of the log file before it rolls, in MiB, at least 1 |
| `d2r.log.max-files` | `D2R_LOG_MAX_FILES` | `5`: the number of rolled log files kept, at least 1 |
| `d2r.tray` | `D2R_TRAY` | `true`: the notification-area icon; `false` for the tests or a run without a session |
| `d2r.port` | `D2R_PORT` | `8080`; 0 = any free port |
| `d2r.address` | `D2R_ADDRESS` | `127.0.0.1` |
| `d2r.web-dir` | `D2R_WEB_DIR` | none: the backend only serves the API. See [Web folder](#web-folder) |

The settings file:

- The folder of `d2r.settings-file` is the **data folder** (see [storage.md](storage.md)).
- The Windows setup sets the variable `D2R_SETTINGS_FILE` for the user, to the data folder chosen during the installation (see [windows-installer.md](../installation/windows-installer.md#data-folder)).

### Languages

`d2r.language` is the interface language.

- A language is read regardless of case, surrounding spaces and region (`FR`, `fr-CA`).
- An unknown language, here or in `settings.json`, is English, with a warning in the log.
- A blank language here is the default, and leaves the language configured in `settings.json`.

### Daily time

`d2r.backup.daily-time` is in the local time of the machine.

- It is written `H:mm` or `HH:mm`.
- It is served and written back as `HH:mm`: `7:05` becomes `07:05`.
- Empty = none.
- Invalid = `22:00`.

### Commit message

`d2r.backup.git-message` is the template of the commit message. Empty, it is the default message of the interface language:

| Language | Default message |
|---|---|
| English | `D2R backup of {date} at {time} ({trigger})` |
| French | `Sauvegarde D2R du {date} à {time} ({trigger})` |

A value equal to the default of another language is read as the default of the interface language.

### Web folder

`d2r.web-dir` is a folder, such as `C:/app/web/` or `C:/app/web`. The final slash is optional, and there is no `file:` prefix. The backend serves the compiled front end of that folder on every path outside `/api`, with a `Cache-Control` per file (see [architecture.md](architecture.md)).

### Other variables read

| Variable | What it does |
|---|---|
| `GIT_SSH_COMMAND` | if it is present (even empty), the push without an SSH key keeps it and does not add `BatchMode=yes` (see [business-rules.md](../functional/business-rules.md)) |
| `USERPROFILE` | the Windows profile where the saves folder is looked for |

## Settings editable in the interface (`settings.json`)

These settings are stored in `settings.json` of the data folder. The labels are those of the English interface (`frontend/src/locales/en.ts`). "…" stands for the field typed in.

[`maxFloatingCards`](#maxfloatingcards) has no field in the interface. The user changes it in the file only.

[`overlayOpacity`](#overlayopacity) and [`overlayStartWithGame`](#overlaystartwithgame) are the settings of the overlay above the game. Their fields are in the [settings view of the overlay](frontend.md#settings-view-of-the-overlay), not in the Settings window of the application.

[`overlayPlace`](#overlayplace) and [`overlayShortcut`](#overlayshortcut) also belong to the overlay. Their fields are in the same view. A change of either one made in this view takes effect at once. Any other change of either one in the file takes effect within about 5 s. The overlay needs no restart.

Each key has one anchor in the table below. Every other mention of a key links to it, here and in the other documents (see [documentation.md](../development/documentation.md#a-new-setting-key)).

| Where in the interface | Label in the interface (en) | Key | Meaning |
|---|---|---|---|
| ⚙ Settings | "Saves folder" | <a id="savesdir"></a>`savesDir` | the saves folder. A folder given at the start wins over it, see [Priority](#priority) |
| ⚙ Settings | "Interface language" | <a id="language"></a>`language` | the interface language |
| ⚙ Settings | "Item language" | <a id="itemlanguage"></a>`itemLanguage` | the language of the items |
| ⚙ Settings | "Mule pattern" | <a id="muleregex"></a>`muleRegex` | the pattern of the names of the mules |
| ⚙ Settings | "Log level" | <a id="loglevel"></a>`logLevel` | the lowest level written to the logs: `error`, `warn`, `info` (default) or `debug`; no property |
| ⚙ Settings | "Show miscellaneous items in the item lists" | <a id="showmiscitems"></a>`showMiscItems` | whether the miscellaneous items (potions, tomes, scrolls…) are listed in the item lists; `false` by default, no property |
| ⚙ Settings | "Dated collections" ("Collections datées" in French) | <a id="datedcollections"></a>`datedCollections` | whether the dated collections are used. `true` by default, no property. Unticking it asks for a confirmation before the save ([`EF-COL-16`](../functional/functional-specification.md#ef-col-16)) |
| ⚙ Settings | "Lock the game mode" | <a id="gamemodelocked"></a>`gameModeLocked` | while `true`, the game mode shown cannot be changed; `false` by default, no property |
| header | the selector of the kind of game | <a id="gamekind"></a>`gameKind` | the kind of game of the mode chosen: `expansion` or `rotw` (default); no property |
| header | the selector "Softcore" / "Hardcore" | <a id="hardcore"></a>`hardcore` | whether the mode chosen is hardcore; `false` by default, no property |
| **Scans** tab | "Automatic scan every … minutes" | <a id="scanintervalminutes"></a>`scanIntervalMinutes` | minutes between two scheduled scans |
| **Scans** tab | "Continuous scan while the game is running, every … seconds" | <a id="livescanseconds"></a>`liveScanSeconds` | the interval of the live scan |
| **Backups** tab | "Back up the saves automatically" | <a id="backupenabled"></a>`backupEnabled` | automatic backup |
| **Backups** tab | "Backup folder" | <a id="backupdir"></a>`backupDir` | the backup folder |
| **Backups** tab | "When the application starts" | <a id="backuponstartup"></a>`backupOnStartup` | a backup at start-up |
| **Backups** tab | "While the game is running: at launch, every … minutes and when it closes" | <a id="backupgameintervalminutes"></a>`backupGameIntervalMinutes` | minutes between two backups during the game |
| **Backups** tab | "Every day at" | <a id="backupdailytime"></a>`backupDailyTime` | the time of the daily backup |
| **Backups** tab | "After each backup, commit and push the game saves folder" | <a id="backupgit"></a>`backupGit` | commit and push after each backup |
| **Backups** tab | "Commit message" | <a id="backupgitmessage"></a>`backupGitMessage` | the template of the commit message |
| **Backups** tab | "SSH key (push)" | <a id="backupgitsshkey"></a>`backupGitSshKey` | the SSH private key for the push, path used as typed; empty = the machine's ssh; no property |
| **Backups** tab | "Dated backups kept per game mode" | <a id="backupkeptcopies"></a>`backupKeptCopies` | the number of dated backups kept for each game mode ([`EF-COP-04`](../functional/functional-specification.md#ef-cop-04), [`RG-COP-08`](../functional/functional-specification.md#rg-cop-08)); `10` by default, `0` = keep everything; no property |
| none: in the file only | none | <a id="maxfloatingcards"></a>`maxFloatingCards` | the highest number of cards open at the same time, counted apart in [each place](#number-of-floating-cards); `10` by default, at least `1`, no property |
| settings of the overlay | "Opacity" | <a id="overlayopacity"></a>`overlayOpacity` | the opacity of the surfaces of the overlay, in percent, from `10` to `100`; `50` by default, no property |
| settings of the overlay | "Start the overlay with the game" | <a id="overlaystartwithgame"></a>`overlayStartWithGame` | whether the overlay starts with the game; `true` by default, no property. At the end of the game, the application asks the overlay to stop, whatever the value |
| settings of the overlay | "Place on the top edge" | <a id="overlayplace"></a>`overlayPlace` | where the band and the panel of the overlay sit at the top of the screen: `left`, `centre` (default) or `right`; no property. The overlay shows only once it has read this place. A change made in its settings view takes effect at once, without a restart. See [Place on the top edge](../design/overlay-study.md#place-on-the-top-edge) |
| settings of the overlay | "Open and fold" | <a id="overlayshortcut"></a>`overlayShortcut` | the keyboard shortcut that opens and folds the overlay; `Ctrl+Space` by default, no property. See [Shortcut of the overlay](#shortcut-of-the-overlay) |

Details of some keys:

| Key | Detail |
|---|---|
| [`logLevel`](#loglevel) | applied at once, without a restart (see [Logs](#logs)) |
| [`showMiscItems`](#showmiscitems) | an input of the scan: changing it scans the saves again ([`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01)) |
| [`datedCollections`](#datedcollections) | when `false`, the dated collection in progress is paused. The trophies stay as they are. The scans record nothing in the dated collection until the key is `true` again. What they find meanwhile never counts. A change of the key from the interface starts a scan at once. Turning the key off or on is logged at `INFO` (see [business-rules.md](../functional/business-rules.md#the-pause-of-a-dated-collection)) |
| [`gameModeLocked`](#gamemodelocked) | while `true`, a change of [`gameKind`](#gamekind) or [`hardcore`](#hardcore) is refused, and the header hides its selectors |
| [`gameKind`](#gamekind) | [`gameKind`](#gamekind) and [`hardcore`](#hardcore) together form the game mode, an input of the scan. A change of either key alone scans the saves again |
| [`gameKind`](#gamekind), [`hardcore`](#hardcore) | the Windows setup writes both keys when `settings.json` does not hold them (see [windows-installer.md](../installation/windows-installer.md#game-mode-page)) |
| [`backupDailyTime`](#backupdailytime) | a valid time of the file is normalized to `HH:mm`; an invalid one is ignored |
| [`backupKeptCopies`](#backupkeptcopies) | the folders without a mode form a group of their own; a negative value of the file is read as `0` (see [api.md](api.md#backups-kept)) |
| [`maxFloatingCards`](#maxfloatingcards) | see [Number of floating cards](#number-of-floating-cards) |
| [`overlayOpacity`](#overlayopacity) | in the file, a value below `10` is read as `10`, and a value above `100` as `100` |
| [`overlayOpacity`](#overlayopacity) | the API refuses a value below `10` or above `100` (see [api.md](api.md#settings)) |
| [`overlayOpacity`](#overlayopacity) | a change is logged at `INFO` |
| [`overlayStartWithGame`](#overlaystartwithgame) | the application asks the overlay to stop when the game closes, whatever the value (see [When the overlay runs](../design/overlay-study.md#when-the-overlay-runs)) |
| [`overlayStartWithGame`](#overlaystartwithgame) | read at each start of the game. A change during a game counts from the next one |
| [`overlayStartWithGame`](#overlaystartwithgame) | no effect when [`d2r.tray`](#notification-area-icon) is `false`, or without `d2r-overlay.exe` |
| [`overlayStartWithGame`](#overlaystartwithgame) | turning the key off or on is logged at `INFO` |
| [`overlayPlace`](#overlayplace), [`overlayShortcut`](#overlayshortcut) | an unknown value of the file is ignored, with a warning in the log |
| [`overlayPlace`](#overlayplace), [`overlayShortcut`](#overlayshortcut) | the API refuses an unknown value (see [api.md](api.md#settings)) |
| [`overlayPlace`](#overlayplace), [`overlayShortcut`](#overlayshortcut) | a change is logged at `INFO` |
| [`overlayOpacity`](#overlayopacity), [`overlayStartWithGame`](#overlaystartwithgame), [`overlayPlace`](#overlayplace), [`overlayShortcut`](#overlayshortcut) | not inputs of the scan: a change does not scan the saves again |

### Shortcut of the overlay

[`overlayShortcut`](#overlayshortcut) is one text. Its parts are joined by `+`, without spaces.

| Part | Values |
|---|---|
| modifiers, at least `Ctrl` or `Alt` | `Ctrl`, `Alt`, `Shift`, always in this order |
| key, exactly one | `Space`, `Tab`, `A` to `Z`, `0` to `9`, `F1` to `F12` |

- Only this exact form is accepted. `ctrl+space` and `Shift+Ctrl+A` are refused. They are not corrected.
- `Esc` is refused, because this key folds the panel. `Enter` is refused, because this key opens a result of the search.
- `Shift` without `Ctrl` or `Alt` is refused. Such a shortcut would take the capital letters from every program.
- `Alt` with `Tab` or `F4` is refused, even with `Ctrl` or `Shift`. Windows uses these keys to change or close a window.
- The [settings view of the overlay](frontend.md#capture-of-the-shortcut), the API and the file follow the same rule.
- The application does not check whether another program already uses the shortcut. The overlay finds out when it tries to take the shortcut.
- The overlay reads the setting at its start, then every 5 s. It also reads the setting as soon as its settings view has saved a change. A change needs no restart.
- When Windows refuses the new shortcut, the overlay keeps the former one. If Windows has granted it no shortcut since its start, the overlay goes on without one. In both cases, it tries again at each reading.
- The log of the overlay says which shortcut works and which one is refused (see [What the logs record](#what-the-logs-record)).

### Number of floating cards

The limit applies to the cards of each of these places. Each place counts its own cards.

- the sheet of a character ([`EF-PERS-12`](../functional/functional-specification.md#ef-pers-12));
- the collection wall ([`EF-COL-07`](../functional/functional-specification.md#ef-col-07));
- the Move sub-tab of the Transfer tab ([`EF-DEP-04`](../functional/functional-specification.md#ef-dep-04));
- the Favourites sub-tab of the Transfer tab ([`EF-FAV-02`](../functional/functional-specification.md#ef-fav-02));
- the overlay ([`EF-OVL-04`](../functional/functional-specification.md#ef-ovl-04)).

The user changes [`maxFloatingCards`](#maxfloatingcards) by hand in `settings.json`. It is the only key that the API does not change.

| Value in the file | Value used |
|---|---|
| a whole number from 1 | that number |
| a decimal number from 1 | its whole part (`4.7` gives `4`) |
| `0` or a negative number | `1` |
| no key, or a value of another type, at the start | `10` |
| no key, or a value of another type, at a save | the value in memory |

The application takes a change of the file into account in this order:

1. The application reads the key at its start.
2. It reads the key again before each save of the settings or of the backup settings. So a save keeps a value typed while the application runs.
3. When the value changed, the version of the settings goes up by 1.
4. The interface gets the new value with the settings (`GET /api/settings`).

If the application cannot read the file before a save, the save keeps the value in memory. The application writes a warning to the log ([What the logs record](#what-the-logs-record)).

`PUT /api/settings` accepts the field and ignores it (see [api.md](api.md#settings)).

### Priority

The properties only give the default values. A key present in `settings.json` wins over them. The exception is `d2r.saves-dir`: it wins over the saved folder.

**Saves folder given at the start.** `--d2r.saves-dir` or `D2R_SAVES_DIR` gives this folder. The application uses it until it stops.

In the API:

- `GET /api/settings` answers the folder in use, in [`savesDir`](#savesdir).
- The same answer holds `savesDirImposed`, which is then true. This field is not a key of `settings.json`.
- `PUT /api/settings` ignores another folder. It answers the folder in use. The application writes a line to the log ([What the logs record](#what-the-logs-record)).
- The other settings and the backup settings can still be saved.

In `settings.json`:

| Case | Saves folder in the file |
|---|---|
| a save, and the file holds a folder | the file keeps its folder |
| a save, and the file holds no folder or cannot be read | the save writes the folder given at the start |
| an import of the data | the import writes the `settings.json` of the zip as it is ([Settings of an import](#settings-of-an-import)). The next save then follows one of the two rows above |

So the file always holds a folder after a save that succeeds. The application uses the folder of the file again when it starts without a given folder.

### Format of the file

`d2r-infra` `JsonSettingsStore` reads and writes the settings. It writes the file:

- one key per line;
- non-ASCII characters escaped (`é`);
- `\r\n` line endings;
- through a temporary file (`settings.json.tmp`), then renamed.

The Windows installer re-reads it line by line, to keep the keys it does not set (see [windows-installer.md](../installation/windows-installer.md)). Do not change this format.

### Settings of an import

An import of the data ([`EF-DON-02`](../functional/functional-specification.md#ef-don-02), see [storage.md](storage.md#import-of-the-data)) writes the `settings.json` of the zip as it is. The application then reads it again at once, as after a save from the interface:

| Settings | Taken into account |
|---|---|
| [`language`](#language), [`itemLanguage`](#itemlanguage), [`muleRegex`](#muleregex), [`showMiscItems`](#showmiscitems), [`gameKind`](#gamekind), [`hardcore`](#hardcore), [`gameModeLocked`](#gamemodelocked) | at once: the version of the settings goes up by 1, and the scan follows its inputs |
| [`datedCollections`](#datedcollections) | at once: the version of the settings goes up by 1. A change from the interface starts a scan at once, and that scan follows the new value. It is not an input of the scan |
| [`logLevel`](#loglevel) | at once |
| [`maxFloatingCards`](#maxfloatingcards) | at once: the version of the settings goes up by 1 when the value changes. Without the key in the zip, the value is `10` |
| [`overlayOpacity`](#overlayopacity), [`overlayStartWithGame`](#overlaystartwithgame), [`overlayPlace`](#overlayplace), [`overlayShortcut`](#overlayshortcut) | at once: the version of the settings goes up by 1 when a value changes. Without the key in the zip, the value is the default one |
| [`scanIntervalMinutes`](#scanintervalminutes), [`liveScanSeconds`](#livescanseconds) | at once: the next scheduled scan is planned again |
| [`backupDailyTime`](#backupdailytime) | at once: the next daily backup is planned again |
| the other backup settings | at the next backup, which reads them |
| [`backupOnStartup`](#backuponstartup) | at the next start, by nature |
| [`savesDir`](#savesdir) | at once, unless a saves folder is given at the start (`d2r.saves-dir`, `D2R_SAVES_DIR`). The folder given at the start then stays in use, see [Priority](#priority) |

The port and the address are not in `settings.json`, so an import never changes them. After every import, with or without settings, the saves are scanned once (trigger `CHANGE`).

### Reading the file

- Unknown keys are not kept.
- A value of the wrong type is ignored.
- An unknown [`logLevel`](#loglevel) is ignored, with a warning in the log (`Unknown log level ignored: <value>`): the level stays `info`.
- An unknown [`overlayPlace`](#overlayplace) is ignored, with a warning in the log (`Unknown overlay place ignored: <value>`). The place stays `centre`.
- An unknown [`overlayShortcut`](#overlayshortcut) is ignored, with a warning in the log (`Unknown overlay shortcut ignored: <value>`). The shortcut stays `Ctrl+Space`.
- A mule pattern is validated by the `regex` crate: a pattern with lookaround or a back-reference is refused.
- An entered path is used as typed. Only the Unicode whitespace around it is trimmed (`str::trim`): no-break spaces are trimmed, control characters are kept.

## Logs

The logs are written:

- to the console of `d2r-server.exe`, and to the console of `d2r-save-manager.exe` only when its output is redirected;
- to `logs/d2r-save-manager.log` in the data folder: a single file for the whole application.

The overlay is another process. It writes its own file, `logs/d2r-overlay.log`, beside the first one. The format, the size and the number of files kept are the same. The overlay always writes from the level `info`. The setting [`logLevel`](#loglevel) has no effect on it. The application can read this file ([Reading the logs](#reading-the-logs)).

The messages are short English sentences.

### Format of a line

```
2026-12-18 13:20:56.508 INFO  [scan]       Scan (SCHEDULED): 89 characters, 2868 items in 58 ms
2026-12-18 13:21:02.113 WARN  [git]        git push failed (128):
    fatal: unable to access 'https://github.com/me/saves.git/'
    Could not resolve host: github.com
```

| Part | Content |
|---|---|
| Date and time | local time with milliseconds, without the offset from UTC |
| Level | `ERROR`, `WARN`, `INFO` or `DEBUG`, aligned on five characters |
| Category | between brackets, aligned on twelve characters: the part of the application that wrote the line (table below) |
| Message | the text of the event |
| Continuation lines | the next lines of a message of several lines, each indented by four spaces |

A line that starts with a date is always a new event.

### Categories

| Category | What writes it |
|---|---|
| `scan` | the scans of the saves |
| `backup` | the backups of the saves, the detection of the game |
| `git` | the git commands of the backup |
| `move` | the item moves and the move buffer |
| `settings` | the settings |
| `archive` | the archive folders |
| `favourites` | the favourite lists |
| `collection` | the collections of the items found, one per game mode |
| `data` | the export and the import of the data of the data folder |
| `history` | the histories of the scans and of the backups |
| `http` | the requests received by the API |
| `server` | the start, the stop, the timers, the notification-area icon, the start and the stop of the overlay by the application |
| `overlay` | the overlay above the game, in its own file |
| `app` | everything else |

### Level

The setting [`logLevel`](#loglevel) gives the lowest level written. It is applied when the settings are read at start-up, then each time the settings are saved, without a restart.

| Level | What it adds |
|---|---|
| `error` | the failures of the application |
| `warn` | what failed without stopping the application: a git command, a move, a file that cannot be read |
| `info` (default) | the scans, the backups, each git command with its exit code, each item moved or refused, the changes of settings |
| `debug` | one line per request received by the API: method, path with its query, status, duration (`GET /api/items?q=shako 200 12 ms`) |

- Two kinds of start-up lines are written at `info` whatever the level:
  - the lines written before the settings are read (`Data folder: …`);
  - the lines written while they are read (`Saves folder: …`).
- `debug` is for a diagnosis: the interface sends many requests.

### What the logs record

| Event | Level | Line |
|---|---|---|
| The start of the overlay, once its hidden panel is created | `INFO` | `Overlay started on <address of the backend>` (category `overlay`, like every line of the overlay) |
| The screen of the overlay at its start | `INFO` | `Overlay on the screen of the game: <width> x <height> at <left>, <top>`. When no window of the game is found, the line is `Overlay on the main screen, no window of the game found: <width> x <height> at 0, 0`. The figures are in physical pixels, from the corner of the main screen |
| The overlay goes to another screen when its panel opens, or just before its band shows for the first time | `INFO` | `Overlay moved to the screen of the game: …` or `Overlay moved to the main screen, no window of the game found: …`, with the same figures. Nothing is logged when the screen does not change |
| The band shows for the first time. The overlay has just read its place in the settings | `INFO` | `Overlay shown` (detail under the table) |
| The icon or the shortcut asks to open the overlay before the band shows. Nothing opens | `INFO` | `Opening of the overlay ignored: its place is not known yet` (detail under the table) |
| The stop of the overlay | `INFO` | `Overlay stopped` |
| The backend no longer answers. The overlay stops | `INFO` | `The backend no longer answers, the overlay stops: <error of the last request>` |
| A second overlay starts on the same data folder. It ends without any window | `INFO` | `The overlay already runs on this data folder` |
| The lock of the overlay cannot be taken. The overlay stops | `ERROR` | `Cannot lock the data folder of the overlay: <error>` |
| The overlay receives an order of the notification-area icon | `INFO` | `Order of the notification-area icon received: <open-settings or stop>` |
| The overlay refuses a message written on its pipe | `WARN` | `Order of the notification-area icon refused: <reason>`. The reason is `unknown order`, `not whole within 1s` or the error of Windows. The line never holds the refused text |
| The pipe of the overlay cannot be opened or stops working. The overlay goes on without the orders of the icon | `WARN` | `Cannot listen to the notification-area icon: <error>` |
| The page of the panel stops the overlay | `INFO` | `Order of the panel page received: quit` |
| The overlay takes the shortcut of the settings, at its start or after a change | `INFO` | `The overlay listens to the shortcut <shortcut>` |
| The overlay goes to another place of the top edge ([`overlayPlace`](#overlayplace)), after a change or at its start | `INFO` | `Overlay place: <left, centre or right>`, in the log of the overlay (detail under the table) |
| Windows refuses the shortcut to the overlay. The overlay keeps the former one | `WARN` | `Shortcut <shortcut> refused, the overlay keeps <former shortcut>: <reason>`. The reason is `another program uses it already` or the error of Windows. The overlay remembers only the last refusal. It does not write the line again while the same shortcut stays refused. It writes the line again if the setting held another shortcut in between |
| Windows refuses the shortcut to the overlay. Windows has granted it none since its start. The overlay goes on without any | `WARN` | `Shortcut <shortcut> refused, the overlay has none: <reason>` |
| WebView2 is not found at the start of the overlay. The overlay stops | `ERROR` | `WebView2 is missing, the overlay cannot start: <error>` |
| The panel of the overlay cannot be created. The overlay stops | `ERROR` | `Cannot create the windows of the overlay: <error>` |
| The band of the overlay or its button cannot be created. The overlay stops with the [exit code 1](architecture.md#exit-code-of-a-stop) | `ERROR` | `Cannot show the band of the overlay: <error>` |
| Windows refuses the foreground to the panel. The panel is shown without the keyboard | `WARN` | `Windows refused the keyboard to the panel of the overlay` |
| A page of the overlay asks for an address other than the backend | `WARN` | `Page refused, not the backend: <scheme and host>` |
| A page of the overlay asks for a new window | `WARN` | `New window refused: <scheme and host>` |
| A page of the overlay sends a message outside the list | `WARN` | `Message of the <band, panel, copies or card> page refused: <reason>`. `copies` is the list of the copies |
| The overlay cannot show or change the panel, a card or the list of the copies. Or it cannot send an order to one of its pages. The overlay goes on | `ERROR` | `Cannot <action> of the overlay: <error>` (actions under the table) |
| A new card of the overlay goes beyond the limit ([`maxFloatingCards`](#maxfloatingcards)). The oldest card closes | `INFO` | `Oldest card closed: at most <n> cards are open` |
| A card or the list of the copies has the keyboard. This window closes, or the overlay folds. Windows refuses to give the keyboard to the panel | `WARN` | `Windows left the keyboard to <a card or the list of the copies> of the overlay` |
| The application starts the overlay | `INFO` | `Overlay started from the menu of the notification-area icon` / `Overlay started with the game`. The category is `server`, as for the next lines on the overlay |
| The application does not start the overlay, because one already runs | `INFO` | `Overlay not started again: it already runs` |
| The program of the overlay is not beside the executable when the application starts | `INFO` | `The overlay is not installed: the application runs without it`. It is written once per start, and never when [`d2r.tray`](#notification-area-icon) is `false` |
| The program of the overlay cannot be started, or has gone since the start of the application | `WARN` | `Cannot start the overlay: <path of the program>: <error>` |
| Windows refuses the job that would end the overlay with the application ([When the overlay runs](../design/overlay-study.md#when-the-overlay-runs)). The overlay starts all the same | `WARN` | `The overlay will not end at once if the application is killed: <error>`. The line of the start follows |
| The application sends the order `stop`, and the overlay receives it | `INFO` | `Stop of the overlay asked: <menu of the notification-area icon, the application quits or the game closed>`. Nothing is logged when no overlay runs |
| A stop is asked again while the overlay started by the application still closes | `INFO` | `Stop of the overlay already asked: <reason of the stop>` |
| The overlay started by the application takes no order. The application ends its process | `WARN` | `Overlay ended by force, it took no order: <reason of the stop>` |
| The overlay started by the application still runs 5 s after its stop was asked. The application ends its process | `WARN` | `Overlay ended by force, it still ran 5s after its stop was asked` |
| An overlay started without the application takes no order. It goes on | `WARN` | `Cannot stop the overlay (<reason of the stop>): <error>` |
| The menu of the icon opens the settings of the overlay | `INFO` | `Settings of the overlay asked`, or `Settings of the overlay not opened: it does not run`. The first line only says that the overlay took the order (detail under the table) |
| The overlay runs but does not take the order that opens its settings | `WARN` | `Cannot open the settings of the overlay: <error>` |
| The application started the overlay. The user stops it from its panel, or something closes its open panel. The application does not start it again by itself before the next start of the game. The user can start it again from the menu of the icon | `INFO` | `Overlay stopped: asked by the user from the panel` |
| The overlay started by the application ends. Neither the application nor the user in the panel asked for it. The application does not start it again by itself before the next start of the game. The user can start it again from the menu of the icon | `WARN` | `The overlay stopped without being asked (exit code: <code>)`. The table [Exit code of a stop](architecture.md#exit-code-of-a-stop) gives the codes |
| A look at the game for the overlay fails. The next ones go on | `WARN` | `Check of the game for the overlay failed: <error>` |
| The start of the application | `INFO` | `Data folder: <folder of settings.json>` (category `server`), the folder of the settings, the histories, the logs and the lock |
| The saves folder in use, at the start | `INFO` | `Saves folder: <folder>` (category `settings`). The line ends with ` (given at the start)` when `d2r.saves-dir` or `D2R_SAVES_DIR` gives the folder |
| Another saves folder sent while one was given at the start | `INFO` | `Change of the saves folder ignored: it was given at the start` (category `settings`). Nothing is logged when the folder sent is the one in use |
| The game mode chosen changes | `INFO` | `Game mode: <Expansion or Reign of the Warlock>, <softcore or hardcore>` (category `settings`) |
| The game mode is locked or unlocked | `INFO` | `Game mode locked` / `Game mode unlocked` (category `settings`) |
| The dated collections turned off or on ([`datedCollections`](#datedcollections), [`EF-COL-16`](../functional/functional-specification.md#ef-col-16)) | `INFO` | `Dated collections turned off: the dated collection in progress records nothing until they are turned on again` / `Dated collections turned on` (category `settings`). Nothing is logged when the value does not change |
| The opacity of the overlay changes ([`overlayOpacity`](#overlayopacity)) | `INFO` | `Overlay opacity: <n>%` (category `settings`). Nothing is logged when the value does not change |
| The start of the overlay with the game turned off or on ([`overlayStartWithGame`](#overlaystartwithgame)) | `INFO` | `Start of the overlay with the game turned off` / `Start of the overlay with the game turned on` (category `settings`). Nothing is logged when the value does not change |
| The place of the overlay changes ([`overlayPlace`](#overlayplace)) | `INFO` | `Overlay place: <left, centre or right>` (category `settings`), in the log of the application. Nothing is logged when the value does not change |
| The shortcut of the overlay changes ([`overlayShortcut`](#overlayshortcut)) | `INFO` | `Overlay shortcut: <shortcut>` (category `settings`). Nothing is logged when the value does not change |
| A change of the settings or of the backup settings sent with an outdated version number | `INFO` | `Settings change refused: the settings changed since they were read (version <sent> sent, version <current> current)` (category `settings`) |
| `settings.json` that cannot be read just before a save | `WARN` | `Settings unreadable before their save, maxFloatingCards kept from memory: <reason>` (category `settings`). The save is made |
| The old value `warlock` of [`gameKind`](#gamekind) found in `settings.json` at start-up | `INFO` | `The old game kind warlock of the settings is read as rotw` (category `settings`); the file is rewritten with `rotw` at the next save of the settings |
| A move buffer of an older version replaced at the first write of its mode | `INFO` | `The old move buffer <old file> is replaced by <new file>` (category `move`) |
| An old move buffer that cannot be deleted | `WARN` | `The old move buffer <name> cannot be removed: <error>` (category `move`) |
| The favourite lists of `warlock-hardcore` renamed at their first use | `INFO` | `The favourite lists of warlock-hardcore are moved to rotw-hardcore` (category `favourites`) |
| The same renaming that fails | `WARN` | `The favourite lists of warlock-hardcore cannot be moved to rotw-hardcore: <error>` (category `favourites`) |
| Favourite lists found at the root of `favourites/` moved to `favourites/rotw/` at a use of the lists of Reign of the Warlock softcore | `INFO` | `The favourite lists at the root are moved to rotw: <number>` (category `favourites`), only when at least one list is moved |
| A list of the root moved under another name, its name being taken in `favourites/rotw/` | `INFO` | `The favourite list <name> is moved to rotw as <name> (<n>): its name is taken` (category `favourites`) |
| A file of the root of `favourites/` that cannot be read, left there | `WARN` | `The favourite list <file> at the root cannot be read, it stays there: <reason>` (category `favourites`). Written once per file while the application runs |
| A list of the root of `favourites/` that cannot be moved, left there | `WARN` | `The favourite list <file> at the root cannot be moved to rotw, it stays there: <error>` (category `favourites`). Written once per file while the application runs |
| The collection of a game mode that cannot be read (not JSON, another version, unknown origin, a key written twice, not a file, cannot be opened) | `WARN` | `The collection of <mode> cannot be read: <file>: <reason>`, the mode as `Reign of the Warlock, softcore` (category `collection`); the file is left untouched |
| The dated collection of a game mode that cannot be read (the same cases, an item of the snapshot that is not an identity) | `WARN` | `The dated collection of <mode> cannot be read: <file>: <reason>` (category `collection`). The file is left untouched |
| The trophies of a game mode that cannot be read (the same cases, a start date written twice) | `WARN` | `The trophies of <mode> cannot be read: <file>: <reason>` (category `collection`). The file is left untouched |
| A complete dated collection that cannot be kept as a trophy: its trophies cannot be read, or a write fails ([`EF-COL-14`](../functional/functional-specification.md#ef-col-14)) | `ERROR` | `The dated collection of <mode> cannot be kept as a trophy, it is kept as it is: <error>` (category `collection`). Each scan tries again |
| The same, failing again at the next scans, until it succeeds | `DEBUG` | `The dated collection of <mode> still cannot be kept as a trophy: <error>` (category `collection`) |
| A dated collection kept as a trophy ([`EF-COL-14`](../functional/functional-specification.md#ef-col-14)) | `INFO` | `Dated collection of <mode> complete: kept as a trophy with <n> finds` (category `collection`) |
| A dated collection started by the user ([`EF-COL-12`](../functional/functional-specification.md#ef-col-12)) | `INFO` | `Dated collection of <mode> started: <n> items in its snapshot` (category `collection`) |
| A start of a dated collection refused ([`EF-COL-12`](../functional/functional-specification.md#ef-col-12)) | `INFO` | `Start of a dated collection of <mode> refused: ` then `the dated collections are turned off`, `a dated collection is in progress`, `the dated collection is complete but not a trophy yet`, `the save <save> cannot be read`, `the game mode has no save`, `a backup is running`, `a backup deletion is running`, `a restore of the collection is running` or `an import of the data is running` (category `collection`). `<save>` is a character (`Lydia`, `Archive/Lydia`) or the file of a shared stash |
| A dated collection that cannot be written: at its start, after a scan, or when its novelties are cleared | `ERROR` | `The dated collection of <mode> cannot be written: <error>` (category `collection`) |
| The same write after a scan, failing again. Each scan writes it again until a write succeeds | `DEBUG` | `The dated collection of <mode> still cannot be written: <error>` (category `collection`) |
| A scan that records at least one new find, or a find that takes the date of the Chronicle, in the dated collection of a game mode, shown or not ([`EF-COL-13`](../functional/functional-specification.md#ef-col-13)) | `INFO` | `Dated collection of <mode>: <n> new finds, <n> updated from the Chronicle` (category `collection`) |
| A rune not found yet in the dated collection that a scan takes as made in the Horadric Cube ([`EF-COL-13`](../functional/functional-specification.md#ef-col-13)) | `INFO` | `Dated collection of <mode>: <rune> (<code>) taken as made in the Horadric Cube, not recorded` (category `collection`) |
| The first scan made with the dated collections off, for a dated collection in progress ([`EF-COL-16`](../functional/functional-specification.md#ef-col-16)) | `INFO` | `Dated collection of <mode> paused: nothing found counts until the dated collections are turned on again` (category `collection`) |
| The first scan that reads every save of the mode once the dated collections are on again ([`EF-COL-16`](../functional/functional-specification.md#ef-col-16)) | `INFO` | `Dated collection of <mode> resumed: <n> items added to its snapshot` (category `collection`) |
| A scan with the dated collections on postpones the resume of a paused dated collection, because a save of the mode cannot be read ([`EF-COL-16`](../functional/functional-specification.md#ef-col-16)) | `INFO` | `Resume of the dated collection of <mode> postponed: a save of the mode cannot be read` (category `collection`) |
| The same, at the next scans, until a scan reads every save | `DEBUG` | `Resume of the dated collection of <mode> still postponed: a save of the mode cannot be read` (category `collection`) |
| The novelties of a dated collection cleared once seen | `DEBUG` | `Dated collection of <mode>: <n> novelties seen` (category `collection`) |
| A dated collection deleted by the user ([`EF-COL-15`](../functional/functional-specification.md#ef-col-15)) | `INFO` | `Dated collection of <mode> deleted: <n> finds lost; set aside in <file>` (category `collection`). `unreadable` replaces the part before the semicolon when the dated collection could not be read. `nothing set aside` replaces the part after it when the dated collection had no file |
| A deletion of a dated collection refused ([`EF-COL-15`](../functional/functional-specification.md#ef-col-15)) | `INFO` | `Deletion of the dated collection of <mode> refused: ` then `the dated collections are turned off`, `there is no dated collection`, `a backup is running`, `a backup deletion is running`, `a restore of the collection is running` or `an import of the data is running` (category `collection`). With the dated collections turned off, a deletion is refused when the dated collection can be read or when there is none. An unreadable dated collection is still deleted |
| A deletion of a dated collection that fails, nothing deleted ([`EF-COL-15`](../functional/functional-specification.md#ef-col-15)) | `ERROR` | `Deletion of the dated collection of <mode> failed: ` then `it cannot be set aside in <file>: <error>` or `it cannot be deleted: <error>` (category `collection`) |
| An unknown kind of game in `settings.json` at start-up (`classic` included) | `WARN` | `Unknown game kind ignored: <value>` |
| An unknown place of the overlay in `settings.json` ([`overlayPlace`](#overlayplace)) | `WARN` | `Unknown overlay place ignored: <value>` (category `settings`) |
| An unknown shortcut of the overlay in `settings.json` ([`overlayShortcut`](#overlayshortcut)) | `WARN` | `Unknown overlay shortcut ignored: <value>` (category `settings`) |
| A Classic character save found by a scan | `WARN` | `Classic character ignored in the saves folder: <file> (Classic is not supported)`, or `… in the archive folder <folder>: <file> …` (category `scan`). Written once while the file stays there |
| An item of a base unknown to the kind of game of its save, ignored ([`RG-OBJ-07`](../functional/functional-specification.md#rg-obj-07)): the Crafted Sunder Charm `cs2` in a save of the Expansion | `WARN` | `<save>: item <number> (<code>) ignored, its base is unknown to the <kind> tables`, `<save>` as `Character <name>` or `Shared stash <file>`, `<kind>` as `expansion` (category `scan`). Written when the save is read: at start-up, then each time its file changes |
| A shared stash file found in an archive folder | `WARN` | `Shared stash ignored in the archive folder <folder>: <file> (the game only keeps shared stashes in the saves folder)` (category `scan`). Written once while the file stays there, and again if it disappears then comes back |
| A backup of the saves | `INFO` (`WARN` when it failed) | `Backup of the saves (<trigger>) to <dated folders filled, one per game mode>: <n> file(s) copied, <n> unchanged` (category `backup`). When no dated folder was filled, the line names the backup folder alone. A mode without files but with a collection, a dated collection or trophies to copy fills its dated folder too. A backup that failed writes its first cause instead of the counts: `Backup of the saves (<trigger>) to <dated folders>: <first cause>`. A file that failed is written `<file>: <reason>` in English, `<file> : <reason>` in French. When its temporary file could not be deleted, the text goes on with `; temporary file not deleted: <file>.d2rtmp (<reason>)`. A character save that cannot be read is written the same way: `Mules\Lydia.d2s: Not a valid .d2s file`. Its file does not open, its date cannot be read, or its content cannot be read. When its content cannot be read, the reason is in the interface language. With several causes, the line ends with ` (and <n> more failure(s), kept in the history of the backups)` |
| A backup of the saves that copied the collection of at least one game mode ([`EF-COL-10`](../functional/functional-specification.md#ef-col-10)); nothing when the backup already held each collection up to date | `INFO` | `Collections copied by the backup (<trigger>): <modes, separated by semicolons>`, each mode as `Reign of the Warlock, softcore` (category `backup`) |
| A backup of the saves that leaves out at least one game mode ([`EF-COL-10`](../functional/functional-specification.md#ef-col-10)). Such a mode has no character and nothing to copy. At least one of its two collections, global or dated, is left out because it is empty. A mode with a shared stash or another file to copy gets its dated folder, so the line does not name it | `INFO` | `Game modes left out of the backup (<trigger>), without character and with an empty collection: <modes, separated by semicolons>` (category `backup`). Each backup writes one line while a mode is in this case |
| A collection a backup cannot read, not copied ([`EF-COL-10`](../functional/functional-specification.md#ef-col-10)) | `WARN` | `The collection of <mode> cannot be read, not copied to the backup <dated folder>: <reason>` (category `backup`) |
| A collection the backup fails to copy into its dated folder ([`EF-COL-10`](../functional/functional-specification.md#ef-col-10)) | `WARN` | `The collection of <mode> could not be copied to the backup <dated folder>: <error>` (category `backup`); the backup ends with this failure as its error |
| A dated collection or trophies the backup cannot read ([`EF-COL-10`](../functional/functional-specification.md#ef-col-10)) | `WARN` | the line of the store, once per backup: `The dated collection of <mode> cannot be read: …` or `The trophies of <mode> cannot be read: …` (category `collection`). The backup adds no line of its own |
| A dated collection or trophies the backup fails to copy ([`EF-COL-10`](../functional/functional-specification.md#ef-col-10)) | `WARN` | `The dated collection of <mode> could not be copied to the backup <dated folder>: <error>`, or `The trophies of <mode> …` (category `backup`). The backup ends with this failure as its error |
| The older copy of a character removed from the backup of the day | `INFO` | `Older copy of <name> removed from the backup <dated folder>: <folder> (<n> file(s)), kept in <folder>`; the root is written `the active characters` (category `backup`) |
| A file of an older copy that cannot be removed | `WARN` | `Older copy of <name> not removed from the backup <dated folder>: <file>: <reason>` (category `backup`) |
| The older backups removed after a backup ([`RG-COP-08`](../functional/functional-specification.md#rg-cop-08)) | `INFO` | `Older backups removed, the <n> newest of each game mode kept: <folders removed, separated by commas>` (category `backup`) |
| An older backup that cannot be removed | `WARN` | `The older backup <folder> could not be removed: <reason>` (category `backup`) |
| The backup folder that cannot be listed to remove the older backups | `WARN` | `Older backups not removed: <cause>` (category `backup`) |
| A backup deleted by the user ([`EF-RST-04`](../functional/functional-specification.md#ef-rst-04)) | `INFO` | `Backup <day> deleted by the user: sent to the Recycle Bin` (category `backup`) |
| A backup that the Recycle Bin refuses | `WARN` | `The backup <day> could not be sent to the Recycle Bin: <reason>` (category `backup`) |
| A deletion of a backup refused while something else runs ([`RG-RST-08`](../functional/functional-specification.md#rg-rst-08)) | `INFO` | `Deletion of the backup <day> refused: ` then `a backup is running`, `a backup deletion is running`, `an import of the data is running` or `a restore of the collection is running` (category `backup`) |
| The backup folder or a dated backup opened in the Explorer ([`EF-RST-03`](../functional/functional-specification.md#ef-rst-03)) | `INFO` | `Backup folder opened in the Explorer: <folder>` (category `backup`) |
| The same opening refused: no backup folder set, a backup folder missing on the disk, or a day that is not a backup listed | `INFO` | `Backup folder not opened in the Explorer: <reason>`, the reason being `no backup folder is set`, `backup folder not found: <folder>` or `no backup of the day <day>` (category `backup`) |
| The Explorer that cannot be launched on a folder (logs or backups) | `WARN` | `Cannot open <folder> with explorer.exe: <error>` (category `server`) |
| A restore refused because of the game mode | `INFO` | `Restore of <name> from the backup <folder> refused: its save is not of the game mode shown (<mode>)` (category `backup`) |
| A git command that ended | `INFO` | `git <arguments>: <exit code>`. A code other than 0 can be a normal answer (`git diff --cached --quiet` answers 1 when there are changes) |
| A git command that made the synchronisation fail | `WARN` | `<command> failed (<code>):` followed by the error output of git, after the `INFO` line of the command |
| git that does not start or does not answer | `WARN` | `git <arguments>: git could not be started: <cause>` or `…: git did not answer in time` |
| An item moved | `INFO` | `Item moved: <English name>, <owner>/<place> -> <owner>/<place>` |
| A move refused by a rule | `INFO` | `Move refused (<API code>): <item> -> <destination>: <reason>` |
| A move that failed ([`IO_ERROR`](api.md#io-error), [`MOVE_FAILED`](api.md#move-failed)) | `WARN` | `Move failed (<API code>): …` |
| An item put into the move buffer | `INFO` | `Item added to the buffer: <English name>, <owner>/<place>` (`Buffer addition refused` / `failed` otherwise) |
| Favourites chosen in a list and sent to the move buffer | `INFO` | `Favourites of the list <name> sent to the buffer: <n> asked, <n> added, <n> already there, <n> not found` (category `favourites`), after the line of each item. `asked` counts the identifiers of the request. An identifier that is not in the list is in none of the three other numbers |
| The global collection of a game mode started by the first scan that finds saves of it, shown or not ([`EF-COL-01`](../functional/functional-specification.md#ef-col-01)) | `INFO` | `Global collection of <mode> started by take-over: <n> finds from the Chronicle, <n> found before` (category `collection`) |
| A Chronicle that cannot be read during a take-over | `WARN` | `The Chronicle of <stash> cannot be read, the take-over goes on with the scan alone: <error>` (category `collection`); `<stash>` is the identifier of the shared stash, `/<file>` |
| Finds of a Chronicle that no entry of the catalogue holds, at a take-over or after a scan | `DEBUG` | `<n> finds of the Chronicle of <stash> are not in the catalogue of <mode>, ignored` (category `collection`) |
| A collection that cannot be written: after a scan, its start included (written again at the next scan), when its novelties are cleared (`POST /api/collection/seen`) | `ERROR` | `The collection of <mode> cannot be written: <error>` (category `collection`); the route that answers the refusal (500 [`IO_ERROR`](api.md#io-error)) logs nothing more |
| The same write after a scan, failing again: each scan writes it again while the disk refuses, until a write succeeds | `DEBUG` | `The collection of <mode> still cannot be written: <error>` (category `collection`); the next failure after a successful write is an `ERROR` again |
| A scan that records at least one new find, or a find that takes the date of the Chronicle, in the collection of a game mode, shown or not ([`EF-COL-03`](../functional/functional-specification.md#ef-col-03)): one line per collection changed; nothing when nothing changes | `INFO` | `Collection of <mode>: <n> new finds, <n> updated from the Chronicle` (category `collection`) |
| A rune not found yet that a scan takes as made in the Horadric Cube from the runes just below, so does not record ([`EF-COL-09`](../functional/functional-specification.md#ef-col-09)) | `INFO` | `Collection of <mode>: <rune> (<code>) taken as made in the Horadric Cube, not recorded` (category `collection`), the rune by its English name, as `Gul Rune (r25)` |
| A Chronicle that cannot be read after a scan | `DEBUG` | `The Chronicle of <stash> cannot be read, the scan records the items alone: <error>` (category `collection`) |
| The novelties of a collection cleared once seen ([`EF-COL-04`](../functional/functional-specification.md#ef-col-04)) | `DEBUG` | `Collection of <mode>: <n> novelties seen` (category `collection`) |
| An export of the data ([`EF-DON-01`](../functional/functional-specification.md#ef-don-01)) | `INFO` | `Data exported: <n> files, <n> bytes` (category `data`). The first number counts the files of the data folder in the zip, the logs of the overlay included. It does not count the manifest. The second number is the size of the zip |
| A history of the scans or of the backups that cannot be read, at start-up or after an import of the data: it starts empty | `WARN` | `The history of the <scans or backups> cannot be read, it starts empty: <reason>` (category `history`) |
| A history of the scans or of the backups that cannot be written: the record stays in memory | `WARN` | `Cannot write the history of the <scans or backups>: <reason>` (category `history`) |
| A log of the overlay that cannot be read during an export of the data. The export succeeds without this file | `WARN` | `Log of the overlay left out of the data export: <path>: <reason>` (category `data`), `<path>` in the data folder (`logs/d2r-overlay.log`). One line per file left out |
| An export of the data that fails: another file, or a folder, of the data folder cannot be read | `ERROR` | `The data cannot be exported: <path>: <reason>` (category `data`), `<path>` in the data folder (`history/scans.json`); the route that answers the refusal (500 [`DATA_EXPORT_FAILED`](api.md#data-export-failed)) logs nothing more |
| An import of the data inspected ([`EF-DON-02`](../functional/functional-specification.md#ef-don-02)) | `INFO` | `Data import inspected: <n> files, exported by version <version>` (category `data`). The number does not count the manifest nor the logs of the overlay |
| An import of the data refused by a rule | `INFO` | `The data import is refused: <reason>` (category `data`): `not an export of the data: <reason>`, `the file <path> cannot be read: <reason>`, `another import of the data is running`, `a backup is running`, `a backup deletion is running`, `a restore of the collection is running` or `the zip holds another dated collection than the one in progress for <modes, separated by semicolons>: a choice is required` |
| A collection replaced by an import | `INFO` | `Collection of <mode> replaced by the import: <before> before, <n> finds after` (category `data`), `<before>` being `<n> finds`, `not started` or `unreadable` |
| The trophies of a mode merged by an import | `INFO` | `Trophies of <mode> merged by the import: <n> before, <n> after, <n> added` (category `data`) |
| A dated collection of the zip put back, replaced, kept or already a trophy, or a dated collection in progress ended by a trophy of the zip ([`EF-DON-02`](../functional/functional-specification.md#ef-don-02)) | `INFO` | the lines of a restore, in this table and in the table after it, `<from>` being `the import` (category `collection`) |
| An import of the data done | `INFO` | `Data imported: <n> files (settings: <yes or no>, collections: <n>, favourite lists: <n>, histories: <n>)` (category `data`) |
| An import of the data stopped by a file that cannot be written | `ERROR` | `The data import stopped: the file <path> cannot be written: <reason>; files written before: <paths>` (category `data`); the application reads its data again from the disk. The reason may also be `the trophies in place cannot be read: <reason>` or `the dated collection in progress cannot be set aside in <file>: <error>`. Then nothing was written. The reason may also be `the dated collection in progress cannot be deleted: <error>`. This one comes after every file was written. Then the dated collection in progress stays, though it was already won |
| A collection restored from a backup ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)) | `INFO` | `Collection of <mode> restored from the backup <dated folder>: <before> before, <n> finds after; the collection replaced set aside in <file>`, or `; no collection replaced` when the mode had no file; `<before>` is `<n> finds`, `not started` or `unreadable` (category `collection`) |
| A restore of a collection refused ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)) | `INFO` | `Restore of the collection of <mode> from the backup <dated folder> refused: ` then `it does not hold the collection`, `the collection kept in it cannot be read: <reason>`, `a backup is running`, `a backup deletion is running`, `an import of the data is running`, `a restore of the collection is running`, `the backup holds another dated collection than the one in progress: a choice is required` or `the trophies of the mode cannot be read: <reason>` (category `collection`) |
| A restore of a collection that fails, nothing changed or the collection not written ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)) | `ERROR` | `Restore of the collection of <mode> from the backup <dated folder> failed: ` then `the current collection cannot be set aside in <file>: <error>`, `the dated collection in progress cannot be set aside in <file>: <error>`, `the trophies cannot be written: <error>`, `the dated collection cannot be written: <error>`, `the dated collection in progress cannot be deleted: <error>` or `the collection cannot be written: <error>` (category `collection`) |
| A dated collection or trophies kept in a backup that cannot be read, at a restore ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)) | `WARN` | `The dated collection kept in the backup <dated folder> cannot be read, it is not put back for <mode>: <reason>`, or `The trophies kept in the backup <dated folder> cannot be read, none is added to those of <mode>: <reason>` (category `collection`). The rest is restored |
| The trophies added by a restore ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)), when the backup brings at least one new trophy | `INFO` | `Trophies of <mode> restored from the backup <dated folder>: <n> added` (category `collection`) |
| What became of the dated collection of a backup ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)) or of a zip ([`EF-DON-02`](../functional/functional-specification.md#ef-don-02)) | `INFO` | one line per case, given in the table after this one (category `collection`). Nothing when there is none to bring back |
| A dated collection in progress ended by a restore ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)) or an import ([`EF-DON-02`](../functional/functional-specification.md#ef-don-02)). The restore or the import brings a trophy with its start date, so the dated collection in progress was already won | `INFO` | `Dated collection of <mode> in progress ended: a trophy of <from> has its start date; the one in progress set aside in <file>` (or `; nothing set aside`), `<from>` as in the sentence after this table (category `collection`). Logged before the line of the dated collection brought, if any |
| A request received by the API | `DEBUG` | `<method> <path and query> <status> <duration> ms` |

- The line `Overlay place` exists in two logs:
  - The overlay writes it when the overlay goes to another place. Before it shows, its place is the centre. So it writes nothing at its start when the setting is the centre.
  - The application writes it when the setting changes.
- The user can ask for the settings of the overlay before the band shows. Two logs then speak of this request:
  - The log of the application holds `Settings of the overlay asked`. The application does not know that nothing opened.
  - The log of the overlay holds `Opening of the overlay ignored: its place is not known yet`. Only this log says that the request is lost.
- The line `Opening of the overlay ignored` nearly always comes from the menu of the icon. The overlay takes its shortcut from the first answer of the backend, just before its place.
- Between the lines `Overlay started on` and `Overlay shown`, the overlay mostly waits for the settings. A long time between them means that the backend was late to answer.
- A mode is written `<Expansion or Reign of the Warlock>, <softcore or hardcore>`.
- An owner is the name of a character or of a shared stash, preceded by its archive folder (`Archive/Lydia`).
- A place is `inventory`, `stash`, `cube`, `tab <n>` of a shared stash, `equipped (<slot>)` or `mercenary (<slot>)`. A hand of a character also names its weapon set, the tab of the game: `equipped (right hand, weapon set II)`.
- A refused or failed move names the item by its identifier (`Lydia#2`): its file may not have been read.
- The previews of a move, and the files of the interface served by the backend, are not logged.
- In the lines of the collections, `<file>` is the full path of the file set aside. It ends with `-2`, `-3`… when its name was already taken in that second ([storage.md](storage.md#versions-set-aside-by-a-restore)).

The line `Cannot <action> of the overlay: <error>` has one row in the table for all the actions below. The other lines of this form have their own row.

| `<action>` | What fails | What follows |
|---|---|---|
| `show the panel` | the panel is not shown | the overlay goes on |
| `change the view of the panel` | the panel does not change its view | the overlay goes on |
| `show a card`, `change a card` | the card is not shown or not changed | this card closes |
| `show the list of the copies`, `change the list of the copies` | the list is not shown or not changed | the list closes |
| `tell the shortcut to the settings` | the page does not learn the shortcut | the overlay goes on |
| `tell a closed card to the panel` | the page does not learn that a card closed | the overlay goes on |
| `tell a closed list of the copies to the panel` | the page does not learn that the list closed | the overlay goes on |
| `tell a key to the list of the copies` | the list does not get this key of the panel. The key does nothing | the overlay goes on |
| `tell the state of the panel to a page` | the page does not learn the state of the panel | the overlay goes on |
| `tell the opacity to a page` | the page does not follow the slider of the opacity. It takes the saved opacity later | the overlay goes on |

What becomes of a dated collection brought back by a restore or an import: one line per case. `<from>` is `the backup <dated folder>` or `the import`.

| Case | Line |
|---|---|
| put back | `Dated collection of <mode> put back from <from>` |
| it replaces the one in progress | `Dated collection of <mode> replaced by the one of <from>; the one in progress set aside in <file>` (or `; nothing set aside`) |
| not put back: the user kept the one in progress | `Dated collection of <mode> in progress kept, as the user chose: the one of <from> is not put back` |
| not put back: a trophy has its start date | `Dated collection of <from> not put back for <mode>: a trophy has its start date` |

### Personal data

- **Folder of the Windows user.** In every line, in the file and on the console, the folder of the user is written `%USERPROFILE%`, whatever its case. This folder is the value of `USERPROFILE` read at start-up. It is replaced only as a whole folder name: with `C:\Users\Me`, the path `C:\Users\Me2` is left as it is. The short form of a path (`C:\Users\ALEXAN~1`) is not recognised.
- **git.** A user name, a password or a token in an `http://` or `https://` address is removed from the arguments and from the output of git before they are written (`https://me:token@host/…` becomes `https://host/…`).
- The names of the characters and the other paths are written as they are, because the application never sends the logs anywhere. The zip of an [export of the data](storage.md#export-of-the-data) holds the log of the overlay.

### Rolling

- Beyond `d2r.log.max-size-mb`, the file becomes `d2r-save-manager.1.log` and the older ones shift up.
- `d2r.log.max-files` rolled files are kept (`.1.log` to `.5.log` by default). The oldest is lost.
- A log file that cannot be opened leaves the logs on the console, with a warning.

### Reading the logs

- The **Log** tab of the Settings window shows the last events (see [frontend.md](frontend.md)). It shows 200 at first and 1000 at most. It reads them with `GET /api/logs` (see [api.md](api.md#logs)).
- The same route reads the log of the overlay, with the parameter `source=overlay`.
- The [export of the data](storage.md#export-of-the-data) holds the log of the overlay. It does not hold the log of the application.
- Two commands open the folder `logs` in the Explorer:
  - the button "Open the logs folder" of that tab;
  - the entry of the same name in the menu of the notification-area icon.
- The folder is created first when it does not exist.

## Single instance

Only one backend runs per data folder. It holds an exclusive lock on `d2r-save-manager.lock` of that folder. The system releases the lock when the process ends, even abruptly. The file stays and can be deleted.

A second launch on the same folder starts nothing:

1. it opens the interface of the running one in the default browser, at `http://<d2r.address>:<d2r.port>/` of its own configuration. A generic address `0.0.0.0` / `::` becomes `127.0.0.1` / `::1`;
2. it ends with success.

Only one overlay runs per data folder too. It holds a lock of its own, on `d2r-overlay.lock`. A second overlay opens nothing and ends with success.

## Notification-area icon

`d2r.tray` / `D2R_TRAY` (`true` by default).

- Its menu follows the interface [`language`](#language).
- Its menu holds: open the interface, back up now, rescan, the commands of the overlay, status of the game, of the overlay and of the last backup, open the logs folder, quit.
- The commands of the overlay start it, stop it and open its settings (see [One icon](../design/overlay-study.md#one-icon)).
- The program of the overlay is `d2r-overlay.exe`, beside the executable. Without it, the menu has no command and no status of the overlay.
- Quit stops the overlay, then the application. Its wait depends on who started the overlay:
  - If the application started the overlay, Quit waits for its end. If the overlay still runs 5 s after its stop was asked, Quit ends it by force.
  - For an overlay started without the application, Quit only waits until the overlay takes the order. It waits 2 s at most.
- If the application ends without Quit, Windows ends at once the overlay that the application started (see [When the overlay runs](../design/overlay-study.md#when-the-overlay-runs)).
- A failure to show the icon is logged and the server goes on without it. The overlay still follows the game. Only the value of `d2r.tray` counts.
- With `false`, the application neither starts nor stops the overlay, not even with the game. Give `false` to every test server. Otherwise the overlay would open above the game of the person who plays.
