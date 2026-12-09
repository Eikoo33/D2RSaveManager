# Architecture

[← Index](../../llm.md)

How the code is organised, what each package is responsible for, and the scan cycle.

## Useful tree

```
backend/src/main/java/d2r/savemanager/
  config/       AppSettings (folder, language, itemLanguage, scanInterval, liveScanSeconds, muleRegex, Backup ; ~/.d2r-save-manager/settings.json), GameDataConfig
  backup/       BackupService (copy to <folder>/YYYYMMDD), BackupScheduler (startup, game, daily), GitSync (commit / push), BackupRun, BackupRunRepository
  gamedata/     TxtTable, StringTable, CodecTables, GameData (bases, affixes, uniques, sets, runewords, stats), Language
  parser/       BitReader, Huffman, D2sParser, D2iParser, ItemParser, ParsedItem
  describe/     ItemDescriber, DescribedItem, TextFormat
  library/      SaveLibrary, ParseCache, ScanScheduler, ArchiveService, SaveFiles, GameProcess, Models (DTO)
  persistence/  ScanStore, ScanRun, SaveFileEntity, CharacterEntity, StashEntity, StashTabEntity, ItemEntity, ItemStatEntity, ScanRunRepository
  web/          ApiController, ApiExceptionHandler
backend/src/test/java/d2r/savemanager/   JUnit tests per package (parser, gamedata, library, config, web), quality/ gates (see testing.md)
backend/src/test/resources/quality/      gate ledgers (coverage-ledger.txt, pit-survivors.txt)

frontend/src/
  api.ts            TypeScript types of the DTOs + REST client
  store.ts          global state: status, revision, toasts, navigate/openOwner, muleRegex()/isMule()
  i18n.ts           typed en/fr dictionaries, t(), formatNumber, formatDate
  itemIcons.ts      real images by item code: runes, gems, materials (assets/items), charms, rings, amulets and
                    jewels by image variant or by unique (assets/charms, assets/jewelry + index.json), own image
                    of uniques and set pieces (assets/uniques + index.json), base items (assets/bases + index.json)
  itemTypeIcons.ts  icon of an item type: real image (itemIcons.ts) or SVG category pictogram
  itemBadges.ts     status icons (ethereal, sockets, skill of a grand charm with the icon of its class, resistances, min and max damage, enhanced damage, attack speed, cast speed, mana per kill, life and mana steal, life, mana, run speed, poison damage, hit recovery, gold found and magic find of charms, jewels, rings and amulets): a list of rules; one rule can give several badges
  classIcons.ts     images, tints, abbreviations of the classes; classIndexFromName() recognises a class by its name (en / fr)
  freeSpace.ts      free cells and number of storable items per size (inventory + personal stash)
  components/       CharactersView, FolderSidebar, CharacterDetail, CharacterLayout, EquipmentDoll, ItemGrid, FreeSpacePanel, SizeSelect,
                    StashDetail, ItemsView, ItemTooltip, SetPanel, UniquePanel, OwnerLink, ItemBadges,
                    ItemTypeIcon, ItemSize, MoveMenu, SettingsDialog, BackupView, ScansView, HistoryPager, DialogHost  *.test.ts         Vitest tests next to the module under test (freeSpace.test.ts, store.test.ts…)
frontend/vitest.config.ts        Vitest (happy-dom, V8 coverage of all of src/)
frontend/scripts/coverage-gate.mjs  coverage gate, ledger frontend/coverage-ledger.txt (see testing.md)
```

```
installer/
  windows/build.sh            builds the Windows setup (jar, front end, Windows Java through jlink, WinSW, ISCC)
  windows/D2RSaveManager.iss  Inno Setup script: settings pages, service, settings.json (see windows-service.md)
```

## Scan cycle

1. `SaveLibrary` walks the saves folder and its direct subfolders (the archive folders), ignoring hidden folders.
2. Each `.d2s` is read by `D2sParser` (items of the character, mercenary, corpse and golem). Each `.d2i` is read by `D2iParser`. The items are decoded by `ItemParser`.
3. `ItemDescriber` produces a `DescribedItem` in the **item language**. The location, tab and class labels are in the **interface language**.
4. The scan produces an immutable `Snapshot`: folders, characters, stashes, items per owner, hidden cells per owner, normalised index (accents and capitals removed). The API only serves this snapshot.
5. Triggers (`EF-SCAN-04`, `EF-SCAN-05`, `RG-LANG-01`): `STARTUP`, `SCHEDULED` (every N minutes, 10 by default, 0 = disabled), `MANUAL` (`POST /api/rescan`), `CHANGE` (move, change of folder or of language), `LIVE` (game running: `ScanScheduler.liveCheck` calls `SaveLibrary.refreshIfChanged` every `liveScanSeconds` s, a setting rescheduled on the fly by `ScanScheduler.rescheduleLive`; `quickFingerprint` compares the fingerprint without parsing anything, and a scan only takes place if it has changed).
6. Only the files whose date or size has changed are re-read (`EF-SCAN-06`); the others come from the `library/ParseCache` cache. This cache is saved to disk (`~/.d2r-save-manager/parse-cache.bin`, next to `settings.json`). At startup, only the saves modified since the last launch are therefore re-read. An archived or restored character keeps its date and size; it is found again by its name without being re-read. The cache is ignored if the parsing code (`parser` package) has changed, or if `ParseCache.FORMAT` is incremented. The code fingerprint is the CRC of the classes listed in `ParseCache.PARSER_CLASSES`: a class renamed without updating this list, or an unreadable one, makes startup fail (and `ParseCacheTest`) instead of being ignored. During a scan, each `.d2s` / `.d2i` only needs one disk access (date and size), and the other files none: under WSL, on the real saves, startup goes from about 2 s to 0.4 s. The fingerprint (path, date and size of the files) serves as `revision`.
7. `ScanStore` adds a row to `scan_run`, then copies the scan's `OwnerSource`s into the database (`ScanResult.sources`: sheet, raw reading and all the items of a file). Only the files whose signature (date, size…) differs from `save_file` are rewritten; vanished files are removed. Everything is rewritten if the folder, a language or the application version has changed (see [database.md](database.md)).
7b. Log: each re-read save gives an INFO line (`Personnage <dossier/>Nom relu (modifié le … | nouveau) en N ms`, `SaveLibrary.logReload`), at DEBUG level during a scan with an empty cache; each scan ends with a summary (files re-read, taken from the cache).
8. The front end polls `/api/status` every 10 s, or every 2 s if `gameRunning`, and reloads the views when `revision` changes (`EF-SCAN-07`, `ENF-03`).

## Backup of the saves

1. `BackupScheduler` (thread `backup-1`): at startup (`ApplicationReadyEvent`) a `STARTUP` backup if `backupOnStartup`; every 15 s, `gameCheck` polls `GameProcess` (only if the game interval is > 0) and triggers `GAME_START`, `GAME` or `GAME_STOP`; the daily backup is a `CronTrigger` rescheduled by `rescheduleDaily()` on each `PUT /api/backup`.
2. `BackupService.run(trigger)` (`synchronized`) walks the saves folder (`Files.walkFileTree`, hidden folders ignored), compares the size and date of each file with its copy in `<backupDir>/YYYYMMDD`, copies what is missing or has changed (`.d2rtmp` then rename, `COPY_ATTRIBUTES`; `.d2rtmp` deleted after a failure) and records a `BackupRun` (500 kept).
3. With the `git` option, `BackupService.run` then calls `GitSync.commitAndPush(saves folder, trigger)` and stores the result in the `BackupRun`. `GitSync` (built with `D2R_GIT` and `AppSettings`) runs `<git> -c safe.directory=* -c core.autocrlf=false -C <folder> …` (`ProcessBuilder`, `GIT_SSH_COMMAND` if an SSH key is set, output read in a virtual thread, timeout then `destroyForcibly` of the process and its children). The tests replace git with a script (`D2R_GIT`) and go through package-private injection points: `environment(Map)` (environment isolated from the machine's git configuration), `now()` (cache clock), `timeoutSeconds` / `pushTimeoutSeconds` / `outputSeconds` (timeouts). `GitSync.detectCached` (30 s) gives the repository displayed in the tab (`GET /api/backup`, polled every 5 s).
4. The settings are in `AppSettings.Backup` (immutable record, replaced as a whole by `updateBackup`).
