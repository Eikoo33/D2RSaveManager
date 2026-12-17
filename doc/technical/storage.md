# Storage: data folder and history files

[← Index](../../llm.md)

The application has **no database** (user decision, 2026-12-09). The API serves an in-memory snapshot of the last scan, rebuilt from the saves; the content of the saves is never copied into it, except the characters replaced by a restore (`set-aside/`). What is kept between two launches is in the **data folder**: the settings, the histories of the scans and of the backups, the logs and a few technical files. Each of these files can be deleted with no risk to the saves; deleting `set-aside/` loses the versions replaced by the restores.

## Data folder

The data folder is the folder of `settings.json` (`JsonSettingsStore::data_dir`): `%USERPROFILE%\.d2r-save-manager\` by default, or the folder of the file given by `d2r.settings-file` / `D2R_SETTINGS_FILE` (see [configuration.md](configuration.md)).

```
<data folder>/
  settings.json              settings (one key per line, non-ASCII escaped; see configuration.md)
  d2r-save-manager.lock      lock of the running instance (single instance; harmless when left on disk)
  known_hosts                fingerprint of the git servers, only with an SSH key (backupGitSshKey)
  move-buffer.json           buffer of the items to move (item move, references only)
  favourites/
    <list name>.json         one favourite list per file (game identifiers, a snapshot of each item, where it was last seen)
  history/
    scans.json               history of the scans
    backups.json             history of the backups
  set-aside/
    YYYYMMDD/
      <Name>-HHMMSS/       files of a character replaced by a restore from a backup, at the date and time of the restore
  logs/
    d2r-save-manager.log     log, rolled by size (d2r-save-manager.1.log … .5.log)
```

## History files

Written by `d2r-infra` `JsonHistoryStore` (port `HistoryStore` of `d2r-app`):
- each file is a JSON object whose first field is `"version": 1`, then the content in camelCase, dates in milliseconds since 1970 and durations (`durationMillis`) in milliseconds; a negative duration, written by an older version if the system clock went back during a scan or a backup, is read as 0 (and written back as 0; user decision, 2026-12-10);
- each write goes to a temporary file of the same folder, then renamed: a file is never left half-written;
- the two files are independent: an unreadable file (not JSON, another version, unknown field) is logged as a warning and its history starts empty, without touching the other; a missing file is an empty history, without a warning;
- a write that fails is logged, and the record stays in memory until the next write.

| File | Content | Retention |
|---|---|---|
| `history/scans.json` | `lastWritten` (folder, languages and build of the last scan that changed something), `signatures` (signature of each save seen by the last scan, by owner: date and size of the save, and of the files of a character), `runs` (one record per scan, from the oldest: number, start, duration, trigger, folder, interface and item languages, build `1-<version>`, fingerprint, `changed`, saves written and removed, saves re-read and taken from the cache, `fullRewrite`, detail per save (`NEW`, `MODIFIED`, `REWRITTEN`, `REMOVED`, or `ERROR` with the typed error), counts of characters, stashes, items and errors) | the scans with changes are all kept; among those without changes, only those within the last 2,000 numbers (`RG-BD-02`) |
| `history/backups.json` | `runs`: one record per backup, from the oldest: number and run (start, duration, trigger `STARTUP` / `GAME_START` / `GAME` / `GAME_STOP` / `DAILY` / `MANUAL`, source folder, dated folder, folder created, files copied, up to date and failed, bytes copied, names copied (one per line, cut at 3,900 UTF-16 units with a final `…`), error (1,000 characters at most), git result (status, short hash of the commit, message of 1,000 characters at most), absent if the git option is off) | the last 500 |

Numbers start at 1 and follow the last one present in the file: after a purge or a deleted file, numbering restarts from the last number left.

The detail of a scan compares it with the `signatures` of the previous one: a save that is new, modified (another signature) or gone is detailed. Every save counts as `REWRITTEN` (`fullRewrite`) when the saves folder, one of the two languages or the build (`scan_history::BUILD`, `1-<version of the workspace>`) differs from `lastWritten`, or when `scans.json` is missing or unreadable (`RG-LANG-01`). The ERROR lines keep the typed error; their text is written when the history is read, in the interface language of that moment.

The API serves these histories through `GET /api/scans` and `GET /api/backup/runs` (pages, newest first) and the last backup in `GET /api/backup` (`lastRun`), in the flat shape described in [data-model.md](data-model.md) (ISO dates, `details` as text cut at about 3,900 characters).

## Move buffer

`move-buffer.json` (`d2r-infra` `JsonMoveBufferStore`, port `MoveBufferStore` of `d2r-app`; item move: created by the server in its data folder, served by the `/api/buffer` routes) keeps the **references** of the items put aside to be moved, never their content: an item stays in its save until it is dropped (decisions in the Backlog task TASK-8).

- a JSON object `{"version":1,"references":[…]}`, written compact through a temporary file then renamed (like the histories); the data folder is created if missing;
- each reference: `folder` (`""` for the root), `file`, `list` (`character`, `mercenary` or `stashTab` with `tab`), `start` and `end` (byte range of the item in its file), `identifier` (32-bit identifier of the item, `null` without), `hash` (FNV-1a fingerprint of the bytes of the item without its position, as 16 lower-case hexadecimal digits) and `name` (name of the item in the item language, for the messages);
- a missing file is an empty buffer; an unreadable one (not JSON, another version, unknown list, bad hash) is logged as a warning and the buffer starts empty; a duplicate in the file is ignored;
- when the buffer is listed, each reference is looked for in its file, then in the file of the same name at the root and in the archive folders: a reference whose item is nowhere, or was modified, is removed (and the file rewritten), one whose file cannot be read is kept as unverified;
- removing a reference compares its file, list, range, identifier and hash, not the name of the item.

## Versions set aside by a restore

`set-aside/YYYYMMDD/<Name>-HHMMSS/` (`d2r-app` `backup::restore`; `RG-RST-04`) holds the files of a character replaced by a restore from a backup, as they were in the saves (same names, dates and content). The folder is created at the first restore that replaces a character. The application never reads it back, shows it nor empties it: the user puts a version back, or deletes it, by hand. The uninstaller deletes it with the rest of the data folder only when the user accepts.

## Favourite lists

The folder `favourites/` (`d2r-infra` `JsonFavouritesStore`, port `FavouritesStore` of `d2r-app`; created by the server in its data folder at the first write, served by the `/api/favourites` routes; Backlog task TASK-26) holds one file per favourite list, named after the list: `<list name>.json`, the name as typed (trimmed). Like the buffer, a list never holds the content of an item, only what is needed to find it again and to show it when it is gone.

- each file is a JSON object `{"version":1,"name":…,"entries":[…]}`, written compact through a temporary file `<list name>.json.tmp` then renamed over the file (like the histories and the buffer); `name` is the name of the list (the API answers this name, not the name of the file);
- each entry: `id` (game identifier of the item, 8 lower-case hexadecimal digits; the key of the entry, unique in its list), then a snapshot of the item, in the item language of the moment it was taken: `name`, `baseName`, `quality` (key), `code` (base code), `category` (key), `graphic` (image variant, `null` without), `uniqueId`, `setItemId` (`null` without), `invWidth`, `invHeight`; then `lastSeen`, where the item was last found, `null` when unknown: `{"ownerType":"character"|"stash","ownerId":…,"ownerName":…,"folder":…,"archived":…,"location":…,"x":…,"y":…}` (the fields of `ItemRecord` of the same names, see [data-model.md](data-model.md); `location` is written as its key, `inventory`, `stash-tab-3`…, so renaming a key of `d2r_core::scan_labels::Location` leaves the old key in the files written before, until a scan finds the item again); entries in the order they were added;
- **refresh after each scan** (user decisions, 2026-12-17): taken when the item is added, the snapshot and `lastSeen` are taken again from the first copy of the item (in scan order) by each scan that finds it (`RG-FAV-01`), and a list is written again only when one of its entries changed (an entry not found is kept as it is). A list that cannot be written then is logged as a warning (`The favourite list <name> cannot be refreshed: …`), as are lists that cannot be listed (`The favourite lists cannot be refreshed: …`); the scan never fails for it. The changes of the lists (the routes and this refresh) are made one at a time;
- **version**: still `1` with `lastSeen` (added on 2026-12-17): the field is optional, a file written before it is read with `lastSeen` `null`, and an older version of the application ignores it (an unknown field is ignored), so no conversion is needed either way;
- the files of the folder are matched to the lists regardless of case (the `.json` extension too); a list written again keeps the file it already has, whatever its case;
- **rename**: the old file is first moved aside to `<old name>.json.renamed`, then the list is written under its new name, then the `.renamed` file is deleted; if the write fails, the `.renamed` file is moved back. Moving aside first is what makes a rename that changes the case only work on Windows, where the new file would otherwise overwrite the old one before it is deleted. The lists are always read under the lock of their changes (`FavouritesService::lists` included), because a read takes back a `.renamed` file left aside: without it, a read in the middle of a rename would restore the old list and make the rename fail;
- **interrupted rename**: at each read of the lists, a `<name>.json.renamed` file left by a rename that did not finish is taken back to `<name>.json` when no `.json` file stands for that list (regardless of case), and ignored otherwise (it is never deleted); either way a warning is logged;
- an **unreadable file** (not JSON, not an object, another version, a missing field or one of the wrong type; an unknown field is ignored, and a missing `graphic`, `uniqueId`, `setItemId` or `lastSeen` read as `null`) is logged as a warning (`The favourite list <file> cannot be read, it is skipped: …`) at each read and skipped: it is never deleted nor rewritten, and its name (the name of the file without `.json`) stays taken, so no list can be created or renamed over it; a missing folder means no list, without a warning; a folder that cannot be listed answers `IO_ERROR` (500);
- deleting a list deletes its file; the items stay in their saves.

## Logs

`logs/d2r-save-manager.log` (`d2r-infra` `rolling_file`, `d2r-server` `logging`): events from the INFO level, in local time, in English, also written to the console of `d2r-server.exe`. Beyond `d2r.log.max-size-mb` (10 MiB by default) the file becomes `d2r-save-manager.1.log`, the older ones shift up to `.5.log` and the oldest is lost. See [configuration.md](configuration.md).

## What is not stored

- **Parsed saves**: the cache of the parsed files stays in memory and is rebuilt at each start-up (about 40 ms for 91 files); only the saves whose date or size changed are re-read during a run (`EF-SCAN-06`).
- **Content of the scans** (characters, stashes, items): never stored; the API works on the in-memory snapshot.
