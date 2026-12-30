# Storage: data folder and history files

[← Index](../../llm.md)

The application has **no database**.

- **In memory.** The API serves an in-memory snapshot of the last scan, rebuilt from the saves.
- **No copy of the saves.** The content of the saves is never copied into the data folder, except the characters replaced by a restore (`set-aside/`). The collections replaced by a restore go there too. So do the dated collections deleted by the user, or replaced or ended by a restore or an import.
- **Kept between two launches**, in the **data folder**: the settings, the histories of the scans and of the backups, the logs and a few technical files.
- **Deleting.** Each of these files can be deleted with no risk to the saves. Deleting `set-aside/` loses the versions replaced by the restores (characters and collections). It also loses the dated collections set aside: deleted by the user, or replaced or ended by a restore or an import.

## Data folder

The data folder is the folder of `settings.json`:

- `%USERPROFILE%\.d2r-save-manager\` by default;
- or the folder of the file given by `d2r.settings-file` / `D2R_SETTINGS_FILE` (see [configuration.md](configuration.md));
- for an installed application, the folder chosen in the Windows setup (see [windows-installer.md](../installation/windows-installer.md#data-folder)).

The Windows setup sets the user variable `D2R_SETTINGS_FILE`. It can also move the data to another folder.

`d2r-infra` `JsonSettingsStore::data_dir` gives this folder.

```
<data folder>/
  settings.json              settings (one key per line, non-ASCII escaped; see configuration.md); the version number of the settings is kept in memory, never written here
  d2r-save-manager.lock      lock of the running instance (single instance; harmless when left on disk)
  d2r-overlay.lock           lock of the running overlay (harmless when left on disk)
  known_hosts                fingerprint of the git servers, only with an SSH key (backupGitSshKey)
  move-buffer-<mode>.json    buffer of the items to move of a game mode (item move, references only)
  collection/
    <mode>.json              the collection of a game mode: its start date, the entries of the catalogue found and the number of each rune of the last scan
    <mode>-dated.json        the dated collection in progress of a game mode: its start date, its snapshot, its finds, the number of each rune of the last scan and its pauses
    <mode>-trophies.json     the trophies of a game mode: the dated collections complete at 100 %
  favourites/
    <mode>/
      <list name>.json       one favourite list per file (game identifiers, a snapshot of each item, where it was last seen), in the folder of its game mode
  history/
    scans.json               history of the scans
    backups.json             history of the backups
  set-aside/
    YYYYMMDD/
      <Name>-HHMMSS/       files of a character replaced by a restore from a backup, at the date and time of the restore
      collection-<suffix>-HHMMSS.json   the collection of a game mode replaced by the restore of one of its backups (suffix of the dated folders: ROTW, ROTW-HC, EXPANSION, EXPANSION-HC), or -HHMMSS-2.json, -3… when the name is taken
      dated-collection-<suffix>-HHMMSS.json   the dated collection of a game mode deleted by the user, or replaced or ended by a restore or an import, or -HHMMSS-2.json, -3… when the name is taken
  logs/
    d2r-save-manager.log     log, rolled by size (d2r-save-manager.1.log … .5.log by default)
    d2r-overlay.log          log of the overlay, rolled the same way
  webview2/                  files of WebView2 for the overlay: its cache and the local storage of the pages
```

## History files

`d2r-infra` `JsonHistoryStore` writes the histories. It is the adapter of the port `HistoryStore<T>` of `d2r-app`, once for each history: the trait through which the use cases read and write a history.

**Format.**

- Each file is a JSON object whose first field is `"version": 1`, then the content in camelCase.
- Dates are in milliseconds since 1970, and durations (`durationMillis`) in milliseconds.
- A negative duration is read as 0, and written back as 0.

**Writes and failures.**

- Each write goes to a temporary file of the same folder, then the file is renamed. So a file is never left half-written.
- The two files are independent. An unreadable file (not JSON, another version, unknown field) is logged as a warning. Its history starts empty, and the other file is not touched.
- A missing file is an empty history, without a warning.
- A write that fails is logged, and the record stays in memory until the next write.

| File | Content | Retention |
|---|---|---|
| `history/scans.json` | `lastWritten`, `signatures`, `runs`: see below | the scans with changes are all kept; among those without changes, only those within the last 2,000 numbers ([`RG-BD-02`](../functional/functional-specification.md#rg-bd-02)) |
| `history/backups.json` | `runs`: one record per backup, from the oldest; see below | the last 500 |

The fields of `history/scans.json`:

| Field | Content |
|---|---|
| `lastWritten` | the folder, languages and build of the last scan that changed something |
| `signatures` | the signature of each save seen by the last scan, by owner: date and size of the save, and of the files of a character |
| `runs` | one record per scan, from the oldest |

A record of a scan holds:

- number, start, duration, trigger;
- folder, interface and item languages;
- build `1-<version>`, fingerprint, `changed`;
- saves written and removed, saves re-read and taken from the cache, `fullRewrite`;
- detail per save: `NEW`, `MODIFIED`, `REWRITTEN`, `REMOVED`, or `ERROR` with the typed error;
- counts of characters, stashes, items and errors.

A record of a backup holds its number and its run:

- start, duration;
- trigger: `STARTUP` / `GAME_START` / `GAME` / `GAME_STOP` / `DAILY` / `MANUAL`;
- source folder, dated folders filled (`targetDirs`, one per game mode), folder created;
  - a record written by an older version holds a single `targetDir`. It is read as a list of one folder. The next backup rewrites the file with `targetDirs`;
- files copied, up to date and failed, bytes copied;
- names copied: one per line, cut at 3,900 UTF-16 units with a final `…`;
- error: 1,000 characters at most;
- causes of the failure (`failures`): every cause as a text, the error first, each of 1,000 characters at most. The list holds 50 causes at most, then a last `…`;
  - a record written by an older version has no such list. It is read as an empty list. The API then serves its error alone (see [data-model.md](data-model.md));
- git result: status, short hash of the commit, message of 1,000 characters at most. Absent if the git option is off.

**Numbering.** Numbers start at 1 and follow the last one present in the file. After a purge or a deleted file, numbering restarts from the last number left.

**Detail of a scan.** It compares the scan with the `signatures` of the previous one. It details each save that is new, modified (another signature) or gone.

Every save counts as `REWRITTEN` (`fullRewrite`, [`RG-LANG-01`](../functional/functional-specification.md#rg-lang-01)) when:

- the saves folder, one of the two languages or the build differs from `lastWritten`. The build is `scan_history::BUILD`, `1-<version of the workspace>`;
- or `scans.json` is missing or unreadable.

The ERROR lines keep the typed error. Their text is written when the history is read, in the interface language of that moment.

**Served by the API.** The API serves these histories through `GET /api/scans` and `GET /api/backup/runs` (pages, newest first). It reads a page from the history in memory, never from the file. It also applies the filter of the unchanged scans in memory. The API serves the last backup in `GET /api/backup` (`lastRun`). It uses the flat shape described in [data-model.md](data-model.md): ISO dates, `details` as text cut at about 3,900 characters.

## Move buffer

A move buffer keeps the **references** of the items put aside to be moved, never their content. An item stays in its save until it is dropped (decisions in the Backlog task TASK-8).

**One file per game mode.** A game mode is a kind of game, played in softcore or in hardcore (see [business-rules.md](../functional/business-rules.md), "Game modes"). Each game mode has its own buffer, in its own file `move-buffer-<suffix>.json`:

| Game mode | Suffix |
|---|---|
| Reign of the Warlock, softcore | `rotw` |
| Reign of the Warlock, hardcore | `rotw-hardcore` |
| Expansion, softcore | `expansion` |
| Expansion, hardcore | `expansion-hardcore` |

- The suffix is the key of the kind of game (`GameKind::key` of `d2r-game-data`), followed by `-hardcore` for a hardcore mode.
- The application reads and writes the buffer of the mode shown. A write to one file never touches another. An unreadable file only empties the buffer of its mode.
- **The buffers of older versions.** The key of Reign of the Warlock was `warlock`. Before the modes, the buffer had no suffix. The application takes these files over:

  | Game mode | Files read, the first that exists |
  |---|---|
  | Reign of the Warlock, softcore | `move-buffer-rotw.json`, then `move-buffer-warlock.json`, then `move-buffer.json` |
  | Reign of the Warlock, hardcore | `move-buffer-rotw-hardcore.json`, then `move-buffer-warlock-hardcore.json` |

  - The first successful write of a mode creates its `rotw` file, then deletes its old files. The log records it. A failed write leaves the old files untouched.
  - An old file that cannot be deleted is logged. It is no longer read, since the `rotw` file exists.

- `d2r-infra` `JsonMoveBufferStore` writes the buffer. It is the adapter of the port `MoveBufferStore` of `d2r-app`: the trait through which the item move reads and writes the buffer.
- The buffer belongs to the item move. The server creates it in its data folder, and the `/api/buffer` routes serve it.

**Format.** A JSON object `{"version":1,"references":[…]}`. It is written compact to a temporary file, then renamed, like the histories. The data folder is created if missing.

Each reference:

| Field | Meaning |
|---|---|
| `folder` | `""` for the root |
| `file` | the save file |
| `list` | `character`, `mercenary`, or `stashTab` with `tab` |
| `start`, `end` | the byte range of the item in its file |
| `identifier` | the 32-bit identifier of the item; `null` without |
| `hash` | the FNV-1a fingerprint of the bytes of the item without its position, as 16 lower-case hexadecimal digits |
| `name` | the name of the item in the item language, for the messages |

**Reading.**

- A missing file is an empty buffer.
- An unreadable one (not JSON, another version, unknown list, bad hash) is logged as a warning, and the buffer starts empty.
- A duplicate in the file is ignored.

**Listing.** When the buffer is listed, each reference is looked for in its file, then in the file of the same name at the root and in the archive folders:

| Case | What happens |
|---|---|
| its item is nowhere, or was modified | the reference is removed, and the file rewritten |
| its file cannot be read | the reference is kept as unverified |

**Removing** a reference compares its file, list, range, identifier and hash, not the name of the item.

## Collections

The folder `collection/` holds the collection of each game mode, one file per mode (Backlog task TASK-25). The rules are in [business-rules.md](../functional/business-rules.md#collection).

**One file per game mode.** The name of the file is the suffix of the mode, as for the move buffer:

| Game mode | File |
|---|---|
| Reign of the Warlock, softcore | `collection/rotw.json` |
| Reign of the Warlock, hardcore | `collection/rotw-hardcore.json` |
| Expansion, softcore | `collection/expansion.json` |
| Expansion, hardcore | `collection/expansion-hardcore.json` |

- The suffix is the key of the kind of game (`GameKind::key` of `d2r-game-data`), followed by `-hardcore` for a hardcore mode.
- No file means that the collection of the mode is not started. No scan has found a save of the mode yet. The first scan that finds one writes the file.
- A write to one file never touches another.
- `d2r-infra` `JsonCollectionStore` writes the files. It is the adapter of the port `CollectionStore` of `d2r-app`: the trait through which the use cases read and write a collection.

**Format.** A JSON object. It is written compact to a temporary file of the folder, then renamed, like the histories. A failed write leaves the previous file whole. The first write creates the folder.

| Field | Meaning |
|---|---|
| `version` | the version of the format, `1` |
| `startedAt` | when the collection was started, in milliseconds since 1970 (UTC) |
| `finds` | the entries of the catalogue found, sorted by key, so that writing the same collection again gives the same file |
| `runeCounts` | the number of each rune the last recorded scan saw in the saves of the mode, by rune code; see below |

`runeCounts`:

- Its keys are the rune codes (`r01` El … `r33` Zod), sorted by code.
- A rune not held is not written.
- At the next scan, it tells a rune picked up from a rune made in the Horadric Cube (see [business-rules.md](../functional/business-rules.md#a-rune-made-in-the-horadric-cube-is-not-a-find)).
- It is absent until a scan that read every save is recorded.
- It is also absent in a file written by a version that did not keep it. Such a file is read as is. The next scan records every rune held and writes the numbers.

Each find:

| Field | Meaning |
|---|---|
| `key` | the key of the entry in the catalogue (`unique:<id>`, `set:<id>`, `rune:<code>`, `runeword:<name>`); see below the table |
| `foundAt` | the first time it was found, in milliseconds since 1970 (UTC): the date of the Chronicle, otherwise the scan that saw it |
| `origin` | `chronicle` (the Chronicle of the game), `scan` (a scan after the start) or `foundBefore` (the scan of the take-over: found at some time before) |
| `source` | for a `chronicle` find only, the identifier of the monster or chest that dropped the item, as the game writes it; absent when the Chronicle gives none |
| `novelty` | `true` while the user has not seen the find |

The catalogue of the mode may no longer hold a key. Examples: a unique on a quest item, now left out, or an original sunder charm in Reign of the Warlock. Such a key is read and written back as it is, but counted nowhere.

Example:

```json
{"version":1,"startedAt":1767225600000,"finds":[{"key":"rune:r01","foundAt":1767225600000,"origin":"foundBefore","novelty":false},{"key":"set:7","foundAt":1767225840000,"origin":"scan","novelty":true},{"key":"unique:122","foundAt":1767231000000,"origin":"chronicle","source":517,"novelty":true}],"runeCounts":{"r01":2,"r25":1}}
```

**Unreadable file.** A file that cannot be read makes the collection of its mode unreadable, with its reason:

| Case | Reason |
|---|---|
| not JSON, or not a JSON object | the error of the JSON reader |
| a `version` other than `1` | `unsupported version <version>` |
| an unknown `origin`, a `source` of `0`, a missing field, a number of runes that is not a whole number of 0 or more | the error of the JSON reader |
| a key written twice | `the find <key> is written twice` |
| a folder in place of the file | `not a file` |
| the file cannot be opened (held by another program, refused) | the error of the system |

- Each reason is preceded by the path of the file.
- The reading logs it as a warning. It never rewrites nor deletes the file, so the user can repair it by hand.

**When the files are read and written.** The application reads the file of a mode once, the first time it needs it, then keeps the collection in memory:

| Moment | File |
|---|---|
| the first need of a mode (the first scan, which records every mode, shown or not) | read |
| the start of the collection by the first scan that finds saves of the mode | written, with `runeCounts` when every save of the mode was read. A failed write is tried again at the next scan |
| a scan that records a new find in the collection of the mode, or a find that takes the date of the Chronicle | written; a failed write is tried again at the next scan |
| a scan that read every save and holds another number of some rune | written, with the new `runeCounts` |
| a scan that changes nothing (a scan that missed a save keeps the numbers as they are) | untouched |
| the novelties cleared once seen | written, only when there were some |
| the restore of a backup of the collection (below) | copied as it is to `set-aside/`, then replaced by the backup |
| a backup of the saves | read (the first time) and copied into the backup folder (below), never written |

- A file repaired by hand while the application runs is read at the next start of the application.

**Backups of the collections.** Each backup of the saves copies the collections of each mode into the backup folder, outside the data folder (rules: [business-rules.md](../functional/business-rules.md#backups-of-a-collection)):

```
<backup folder>/
  YYYYMMDD-<suffix of the mode>/
    collection.json            the collection of the mode, as the application held it at the last backup of the day
    collection-dated.json      the dated collection of the mode, when there is one
    collection-trophies.json   the trophies of the mode, when there is at least one
```

- Each file has the format of the file it copies: `collection/<mode>.json`, `collection/<mode>-dated.json` or `collection/<mode>-trophies.json` (see [Dated collections and trophies](#dated-collections-and-trophies)). So the same reader reads it back (`JsonCollectionStore`, port `CollectionCopyStore` of `d2r-app`).
- Each file is written through a temporary file of the dated folder (`.tmp`), then renamed.
- Each file is rewritten only when what it copies differs from it.
- What cannot be read never replaces its file in the backup. The backup of the day keeps it as it is.
- Each file counts as one file of the backup: copied, unchanged or failed. A file that fails makes the backup fail.
- A mode gets its dated folder even when one of these files is the only thing to copy.
- An empty collection, dated or not, is not copied when its mode has no character. A file already in the backup of the day stays.

**Restore of a backup.** The user can restore a backup of the collection of the mode shown ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11), rules: [business-rules.md](../functional/business-rules.md#backups-of-a-collection)):

1. A backup of the collection that cannot be read is never restored.
2. The current `collection/<mode>.json`, readable or not, is first copied byte for byte to `set-aside/YYYYMMDD/collection-<suffix>-HHMMSS.json` (below). When that copy fails, the file of the collection is left untouched.
3. The backup of the collection is then written as `collection/<mode>.json`, through its temporary file, and replaces the collection kept in memory.

The same restore brings back the dated collection and the trophies of the backup (rules: [business-rules.md](../functional/business-rules.md#dated-collection-and-trophies-of-a-backup)). Everything is decided before the first write. The writes then come in this order:

1. The global collection is set aside, as above.
2. The dated collection in progress is copied byte for byte to `set-aside/YYYYMMDD/dated-collection-<suffix>-HHMMSS.json`. This copy happens only when the dated collection of the backup replaces it, or when a trophy of the backup has its start date. When that copy fails, nothing else is written.
3. The trophies of the backup are added to `collection/<mode>-trophies.json`, only when at least one is new.
4. The dated collection of the backup is written as `collection/<mode>-dated.json`, only when it is put back. Otherwise, the dated collection in progress is deleted when a trophy of the backup already won it.
5. The backup of the collection is written as `collection/<mode>.json`.

- Each file goes through its temporary file.
- What the application holds in memory follows each write.
- A write that fails stops the restore. The files written before it stay written.

## Dated collections and trophies

Next to the global collection, the folder `collection/` holds two more files per game mode (Backlog task TASK-86):

| File | What it holds |
|---|---|
| `collection/<mode>-dated.json` | the dated collection of the mode: at most one |
| `collection/<mode>-trophies.json` | the trophies of the mode: the dated collections complete at 100 % |

- `<mode>` is the name of the file of the global collection: `rotw`, `rotw-hardcore`, `expansion`, `expansion-hardcore`.
- No file means no dated collection, or no trophy.
- A write to one file never touches another. The global collection keeps its file, unchanged.
- `d2r-infra` `JsonCollectionStore` writes these files too. It is the adapter of the port `DatedCollectionStore` of `d2r-app`.
- The files are written like the global collection: compact, through a temporary file, then renamed.

**Format of the dated collection.** A JSON object:

| Field | Meaning |
|---|---|
| `version` | the version of the format, `1` |
| `startedAt` | when the dated collection was started, in milliseconds since 1970 (UTC) |
| `endedAt` | when it was complete. Absent while it is in progress |
| `finds` | the entries of the catalogue found since the start, as in the global collection |
| `runeCounts` | the number of each rune the last recorded scan saw, as in the global collection |
| `snapshot` | what the saves of the mode held at the start (below) |
| `pauses` | the pauses of the dated collection, in order (below). Absent when it was never paused |

`snapshot`:

| Field | Meaning |
|---|---|
| `items` | the identity of every item of the mode at the start, sorted, each once |
| `runeCounts` | the number of each rune at the start, by rune code |

- An identity is `id:` and the 8 hexadecimal digits of the game identifier of the item.
- An item whose game identifier is 0 is `content:` and the 16 hexadecimal digits of the hash of its content.
- The digits are lower case. The `id:` identities come first, then the `content:` ones, each in increasing order.
- The snapshot can hold thousands of identities. Writing the same collection again gives the same file.
- A resume adds to `items` the identities the saves hold at that moment. It also replaces `runeCounts` of the collection (see [business-rules.md](../functional/business-rules.md#the-pause-of-a-dated-collection)).

Each pause of `pauses` ([`EF-COL-16`](../functional/functional-specification.md#ef-col-16)):

| Field | Meaning |
|---|---|
| `from` | the first scan made with the setting [`datedCollections`](configuration.md#datedcollections) off, in milliseconds since 1970 (UTC) |
| `to` | the scan that resumed the dated collection. Absent while the pause lasts |

- Only the last pause can be without `to`.
- The pauses stay in the file after the resume. So a find of the Chronicle dated in a pause never counts.
- The field came with the pause, before any release of the file. So the version stays `1`. A file without `pauses` reads as a dated collection never paused.

Example, paused from the minute 5 to the minute 6, then paused again from the minute 9:

```json
{"version":1,"startedAt":1767225600000,"finds":[{"key":"set:7","foundAt":1767225840000,"origin":"scan","novelty":true}],"runeCounts":{"r24":3},"snapshot":{"items":["id:00000012","id:0000cafe","content:00000000000000ab"],"runeCounts":{"r24":2}},"pauses":[{"from":1767225900000,"to":1767225960000},{"from":1767226140000}]}
```

**Format of the trophies.** A JSON object, `{"version":1,"trophies":[…]}`. The trophies are sorted by start date. Each trophy:

| Field | Meaning |
|---|---|
| `startedAt` | when its dated collection was started |
| `endedAt` | when it was complete |
| `finds` | its finds, as in the global collection |

- A trophy keeps neither the snapshot, nor the numbers of runes, nor the pauses.
- Two trophies never have the same start date.

Example:

```json
{"version":1,"trophies":[{"startedAt":1767225600000,"endedAt":1767226140000,"finds":[{"key":"set:7","foundAt":1767225840000,"origin":"scan","novelty":true}]}]}
```

**Unreadable file.** The cases of the global collection apply to both files. These cases come in addition:

| File | Case | Reason |
|---|---|---|
| dated collection | an item of the snapshot that is not an identity | `not an item identity: <text>` |
| trophies | two trophies of the same start date | `the trophy started at <milliseconds> is written twice` |

- Each reason is preceded by the path of the file.
- The reading logs it as a warning. It never rewrites the file.
- A trophy is never added to trophies that cannot be read.
- The user can delete the dated collection, readable or not ([`EF-COL-15`](../functional/functional-specification.md#ef-col-15)). Its file is first copied as it is to `set-aside/` (see [Versions set aside](#versions-set-aside-by-a-restore)), then deleted. A trophy is never deleted.
- While the setting [`datedCollections`](configuration.md#datedcollections) is `false`, the scans write only the start of a pause, once, into `<mode>-dated.json`. A restore of a backup of the collection and an import of the data still write these files. A dated collection that cannot be read can still be deleted.
- A complete dated collection waits while its trophies cannot be read. It is kept as it is. It becomes a trophy at the first scan after the file of the trophies can be read again.

**From a dated collection to a trophy.** A dated collection complete at 100 % becomes a trophy. The writes come in this order (`collection::dated_store::keep_as_trophy` of `d2r-app`):

1. The complete dated collection is written, with its `endedAt`.
2. The trophy is added to `<mode>-trophies.json`. A trophy of the same start date is replaced.
3. The file `<mode>-dated.json` is deleted.

```mermaid
flowchart TD
    Complete[1. complete dated collection written] --> Add{2. trophy added?}
    Add -- no --> KeptDated[dated collection kept as it is, ERROR logged]
    Add -- yes --> Delete{3. dated collection deleted?}
    Delete -- no --> Both[trophy and complete dated collection both kept, ERROR logged]
    Delete -- yes --> Done[trophy only]
    KeptDated -. done again later .-> Add
    Both -. done again later .-> Add
```

- A stop between two writes loses nothing: the complete dated collection is still on the disk.
- Doing it again adds no second trophy. The trophy of the same start date is replaced.

**Backups of the collections.** Each backup copies the dated collection and the trophies of each mode into its dated folder, next to the backup of the global collection: see "Backups of the collections" in [Collections](#collections) above.

**Restore of a backup.** A restore of a backup of the collection adds the trophies of the backup. It may also put back the dated collection of the backup. See "Restore of a backup" in [Collections](#collections) above. When a trophy of the backup has the start date of the dated collection in progress, `<mode>-dated.json` is set aside, then deleted or replaced.

**Import of a zip.** An import may put back the dated collection of a mode only when the zip holds one. It adds the trophies of the zip to those of the mode. Like a restore, it sets the dated collection in progress aside in two cases:

- the dated collection of the zip replaces it;
- a trophy of the zip already won it. The import then deletes it, unless the one of the zip takes its place.

See [Import of the data](#import-of-the-data).

## Versions set aside by a restore

`set-aside/YYYYMMDD/` holds two kinds of versions:

- what a restore or an import replaced, at the local date and time of the write;
- the dated collections deleted, at the local date and time of the deletion.

The entries:

| Entry | What it holds | Written by |
|---|---|---|
| `<Name>-HHMMSS/` ([`RG-RST-04`](../functional/functional-specification.md#rg-rst-04)) | the files of a character replaced by a restore from a backup, as they were in the saves: same names, dates and content | `d2r-app` `backup::restore` |
| `collection-<suffix>-HHMMSS.json` ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)) | the file of the collection of a game mode replaced by the restore of one of its backups, as it was, readable or not | `d2r-app` `collection::backup_copies`, through `JsonCollectionStore` of `d2r-infra` |
| `dated-collection-<suffix>-HHMMSS.json` ([`EF-COL-15`](../functional/functional-specification.md#ef-col-15)) | the file of the dated collection of a game mode deleted by the user, as it was, readable or not | `d2r-app` `collection::dated_service`, through `JsonCollectionStore` of `d2r-infra` |
| `dated-collection-<suffix>-HHMMSS.json` ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11), [`EF-DON-02`](../functional/functional-specification.md#ef-don-02)) | the file of the dated collection in progress of a game mode, as it was, readable or not. The dated collection of a backup or of a zip replaced it, or a trophy of the backup or of the zip with its start date ended it | `d2r-app` `collection::backup_copies` and `data::data_import`, through `JsonCollectionStore` of `d2r-infra` (`FsDataFolder` for an import) |

- `<suffix>` is the suffix of the dated folders of the mode: `ROTW`, `ROTW-HC`, `EXPANSION`, `EXPANSION-HC`.
- A mode without a collection file sets nothing aside.
- A file is never overwritten. When its name is already taken in that second, the file takes a number: `-HHMMSS-2.json`, then `-3`, and so on. The restore, the import or the deletion goes on. The answer and the log give the name really written.
- Each name is tried in turn, up to `-100`. Past it, the action is refused. A file is created only if it does not exist yet, so two writes never take the same name ([rules-implementation.md](rules-implementation.md#name-of-a-collection-set-aside)).
- A character folder `<Name>-HHMMSS/` takes no number. When it is already there, the restore of the character is refused ([`RG-RST-04`](../functional/functional-specification.md#rg-rst-04)).
- The folder is created at the first write of one of these files.
- The application never reads it back, shows it nor empties it: the user puts a version back, or deletes it, by hand.
- The uninstaller deletes it with the rest of the data folder only when the user accepts.

## Favourite lists

The folder `favourites/` holds one file per favourite list (Backlog task TASK-26).

**One folder per game mode.** The favourite lists are separate per game mode:

| Game mode | Folder of its lists |
|---|---|
| Reign of the Warlock, softcore | `favourites/rotw/` |
| Reign of the Warlock, hardcore | `favourites/rotw-hardcore/` |
| Expansion, softcore | `favourites/expansion/` |
| Expansion, hardcore | `favourites/expansion-hardcore/` |

- The lists that existed before the modes are those of Reign of the Warlock softcore. They were written at the root of `favourites/`, and are moved to `favourites/rotw/` (see [Lists found at the root](#lists-found-at-the-root)). Nothing is written at the root any more.
- **The folder of an older version.** The lists of Reign of the Warlock hardcore were in `favourites/warlock-hardcore/`:

  | Folders found at the first use of the mode | What happens |
  |---|---|
  | `warlock-hardcore/` only | it is renamed `rotw-hardcore/`, and the log says so |
  | `warlock-hardcore/` only, and the renaming fails | a warning is logged, and the old folder stays the folder of the mode, read and written |
  | both | only `rotw-hardcore/` is used; `warlock-hardcore/` is left untouched on the disk, and its lists are not shown |
- The folder of a mode is created at the first write to that mode.
- The same list name can exist in two modes.
- Everything below describes the folder of one mode.

- `d2r-infra` `JsonFavouritesStore` writes the folder. It is the adapter of the port `FavouritesStore` of `d2r-app`: the trait through which the favourite lists are read and written.
- The server creates the folder in its data folder at the first write. The `/api/favourites` routes serve it.
- Each file is named after the list: `<list name>.json`, the name as typed (trimmed).
- Like the buffer, a list never holds the content of an item, only what is needed to find it again and to show it when it is gone.

### Lists found at the root

The `.json` files found at the root of `favourites/` are lists of Reign of the Warlock softcore, written there by an older version. Each use of the lists of that mode first moves them to `favourites/rotw/`. A use is reading, creating, renaming, saving or deleting a list. The move is made under the lock of the changes of the lists, like every reading:

1. An interrupted rename can leave a file `<list name>.json.renamed` at the root. Such a file is first taken back at the root, as in the folder of a mode (see **Interrupted rename** in [Rename](#rename)).
2. Each `.json` file of the root is read, then handled according to the table below.
3. When at least one list was moved, the log gives their number.

| `.json` file of the root | What happens |
|---|---|
| a list whose name is free in `favourites/rotw/`, regardless of case | it is moved to `favourites/rotw/<list name>.json`: its content is unchanged, the file takes the name of the list |
| a list whose name is already taken by a file of `favourites/rotw/`, regardless of case, even a list that cannot be read | it is renamed: see below the table |
| a file that cannot be read, or is not a list | it stays at the root, untouched, and is not shown among the lists of the mode; a warning is logged |
| a list that cannot be moved (file locked, rights, folder `rotw/` that cannot be created) | it stays at the root, untouched; a warning is logged, and the other lists are moved |

A list whose name is taken is moved under a new name:

1. Its new name is the first free name among `<list name> (2)`, `(3)`, `(4)`…
2. It is written to `favourites/rotw/` under that name, with its entries in the same order.
3. Its file at the root is deleted.
4. The log names the old and the new name.

Both lists are shown.

- A file left at the root is tried again at each use, so a file repaired or unlocked by hand is moved at the next use.
- Its warning is logged once per file while the application runs, again after the next start.
- The subfolders of the other modes, and the `.json.tmp` files of an interrupted write, are never touched.
- The lists are shown sorted by name: no order is stored, so the moved lists keep their place.

### Format of a list

Each file is a JSON object `{"version":1,"name":…,"entries":[…]}`.

- It is written compact through a temporary file `<list name>.json.tmp`, then renamed over the file, like the histories and the buffer.
- `name` is the name of the list. The API answers this name, not the name of the file.
- The order of `entries` is the order of the list. An entry is added at the end, or at the position asked for. No position is written.

Each entry:

| Field | Meaning |
|---|---|
| `id` | the game identifier of the item, 8 lower-case hexadecimal digits: the key of the entry, unique in its list |
| `name`, `baseName` | a snapshot of the item, in the item language of the moment it was taken |
| `quality` | its key |
| `code` | the base code |
| `category` | its key |
| `graphic` | the image variant; `null` without |
| `uniqueId`, `setItemId` | `null` without |
| `invWidth`, `invHeight` | the inventory size |
| `lastSeen` | where the item was last found; `null` when unknown. See below |

`lastSeen` is `{"ownerType":"character"|"stash","ownerId":…,"ownerName":…,"folder":…,"archived":…,"location":…,"x":…,"y":…}`: the fields of `ItemRecord` of the same names (see [data-model.md](data-model.md)).

- `location` is written as its key: `inventory`, `stash-tab-3`…
- So renaming a key of `d2r_core::scan_labels::Location` (the enum of the places of an item) leaves the old key in the files written before, until a scan finds the item again.

### Refresh after each scan

([`RG-FAV-01`](../functional/functional-specification.md#rg-fav-01))

1. The snapshot and `lastSeen` are taken when the item is added.
2. Each scan that finds the item takes them again from the first copy of the item, in scan order.
3. A list is written again only when one of its entries changed. An entry not found is kept as it is.

Failures of this refresh are logged as warnings, and the scan never fails for them:

- a list that cannot be written: `The favourite list <name> cannot be refreshed: …`;
- lists that cannot be listed: `The favourite lists cannot be refreshed: …`.

The changes of the lists, by the routes and by this refresh, are made one at a time.

### Version

The version is `1`. No conversion is needed either way:

- `lastSeen` is optional: a file without it is read with `lastSeen` `null`;
- a version of the application that does not know `lastSeen` ignores it, since an unknown field is ignored.

### Names of the files

- The files of the folder are matched to the lists regardless of case, the `.json` extension too.
- A list written again keeps the file it already has, whatever its case.

### Rename

1. The old file is first moved aside to `<old name>.json.renamed`.
2. The list is written under its new name.
3. The `.renamed` file is deleted.
4. If the write fails, the `.renamed` file is moved back.

Moving aside first makes a rename that changes only the case work on Windows. Without it, the new file would overwrite the old one before the old one is deleted.

The lists are always read under the lock of their changes. This includes `FavouritesService::lists`, the use case that reads every list. A read takes back a `.renamed` file left aside. Without the lock, a read in the middle of a rename would restore the old list and make the rename fail.

**Interrupted rename.** A rename that did not finish can leave a `<name>.json.renamed` file. Each read of the lists handles it as below. Either way a warning is logged.

| Case | What happens |
|---|---|
| no `.json` file stands for that list (regardless of case) | it is taken back to `<name>.json` |
| a `.json` file stands for that list | it is ignored, never deleted |

### Unreadable file and missing folder

An **unreadable file** is one that is not JSON, not an object, of another version, or with a missing field or one of the wrong type.

- An unknown field is ignored.
- A missing `graphic`, `uniqueId`, `setItemId` or `lastSeen` is read as `null`.

Such a file is logged as a warning (`The favourite list <file> cannot be read, it is skipped: …`) at each read, and skipped:

- it is never deleted nor rewritten;
- its name (the name of the file without `.json`) stays taken, so no list can be created or renamed over it.

| Case | What happens |
|---|---|
| a missing folder | no list, without a warning |
| a folder that cannot be listed | [`IO_ERROR`](api.md#io-error) (500) |

### Deleting a list

Deleting a list deletes its file. The items stay in their saves.

## Logs

`logs/d2r-save-manager.log`, a single file for the whole application:

- text lines: date and time, level, category, message (format, categories and levels in [configuration.md](configuration.md#logs));
- events from the level of the setting [`logLevel`](configuration.md#loglevel) (`info` by default), in local time, in English;
- also written to the console of `d2r-server.exe`;
- the folder of the Windows user written `%USERPROFILE%`;
- beyond `d2r.log.max-size-mb` (10 MiB by default), the file becomes `d2r-save-manager.1.log`, and the older ones shift up;
- `d2r.log.max-files` rolled files are kept (`.1.log` to `.5.log` by default).

The overlay is another process. It writes `logs/d2r-overlay.log` with the same rules, except for the level. It always writes from the level `info`. Each process renames its file when it is full. So two processes never write in the same file.

The application also reads the files of the overlay, without a lock. The overlay can write or rename them during the read. The current file is missing for an instant while its process renames it. The read then goes on with the rolled files, from `.1.log` up to the first missing number. The same rule applies to the files of the application.

| Crate | Module | What it does |
|---|---|---|
| `d2r-app` | `logs::log_line` | the format of a line, written and read back by the same module, and the table of the categories |
| `d2r-app` | `logs` | the folder of the logs, the name of the files of the overlay (`OVERLAY_LOG`), the name of a rolled file (`log_file_name`) |
| `d2r-app` | `logs::recent_logs` | the last events of the logs of the application or of the overlay, filtered by level and category |
| `d2r-infra` | `rolling_file` | the log file rolled by size |
| `d2r-infra` | `log_folder` | reads the lines of the current file, then of the rolled ones |
| `d2r-server` | `logging` | sets up the logs: console and file, level, masking of the folder of the user |

## Files of WebView2

WebView2 is the engine that shows the pages of the overlay. It keeps its cache and the local storage of the pages in the folder `webview2` of the data folder.

- The overlay gives this folder to WebView2. By default, WebView2 would write beside the executable.
- WebView2 creates the folder and manages its content. The application never reads it.
- The page of the overlay keeps two values in the local storage:

  | Key | Value |
  |---|---|
  | `d2r.overlay.recentSearches` | the last 8 searches (see [frontend.md](frontend.md#recent-searches-of-the-overlay)) |
  | `lang` | the last interface language read. The page uses it until the backend answers |

- The folder can be deleted while the overlay is stopped. WebView2 creates it again. The recent searches are then lost.
- The installer does not copy this folder when it moves the data (see [Data move](../installation/windows-installer.md#data-move)). The recent searches are then lost too.

## Export of the data

The data of the data folder can be exported as a zip ([`EF-DON-01`](../functional/functional-specification.md#ef-don-01), route `GET /api/data/export`, see [api.md](api.md#export-of-the-data)). `d2r-infra` `FsDataFolder` reads the files and writes the zip. It is the adapter of the port `DataFolder` of `d2r-app`: the trait through which the export reads the data folder as a whole.

**What the zip holds**, at the root of the zip:

| Entry | Content |
|---|---|
| `manifest.json` | the manifest of the export, below |
| `settings.json` | the settings |
| `collection/<mode>.json` | the collection of each game mode, `<mode>` its suffix (`rotw`, `expansion-hardcore`…) |
| `collection/<mode>-dated.json` | the dated collection of each game mode |
| `collection/<mode>-trophies.json` | the trophies of each game mode |
| `favourites/<mode>/<list name>.json` | each favourite list of each game mode: the `.json` files of the folder of the mode, extension regardless of case |
| `history/scans.json` | the history of the scans |
| `history/backups.json` | the history of the backups |
| `logs/d2r-overlay.log` | the current log of the overlay |
| `logs/d2r-overlay.<number>.log` | each rolled file of that log, from `.1.log` up to the first missing number |

- Each file is in the zip at its path of the data folder, with its bytes as they are on the disk, and only when it exists.
- The entries are deflated.
- The stores write each of their files to a temporary file, then rename it. So the export always reads a whole file of a store.
- The logs of the overlay are not written that way. The overlay can write its log during the export. The zip then holds what the log held when the export read it.
- The overlay can also rename its logs during the export. The section [Export while the overlay renames its logs](#export-while-the-overlay-renames-its-logs) gives the effect on the zip.

**What is left out:**

- the move buffers (`move-buffer-<mode>.json`);
- the versions set aside by a restore (`set-aside/`);
- the logs of the application (`logs/d2r-save-manager.log` and its rolled files), the files of WebView2 (`webview2/`), the two locks (`d2r-save-manager.lock` and `d2r-overlay.lock`) and `known_hosts`;
- the temporary files of the writes (`.tmp`, `.renamed`), the lists of an older version left at the root of `favourites/` or in `favourites/warlock-hardcore/`, and any other file.

**The manifest**, `manifest.json`, a compact JSON object:

| Field | Meaning |
|---|---|
| `format` | `d2r-save-manager-data`: the zip is an export of the data of the application |
| `version` | the version of the format of the export, `1` |
| `applicationVersion` | the version of the application that wrote it (`1.7.0`) |
| `exportedAt` | when it was written, in milliseconds since 1970 (UTC) |

Example: `{"format":"d2r-save-manager-data","version":1,"applicationVersion":"1.7.0","exportedAt":1797757507000}`.

**A file that cannot be read:**

| File | The export | Line in the log of the application |
|---|---|---|
| a log of the overlay, the current one or a rolled one | succeeds without this file | a warning |
| any other file, or the folder of the favourite lists of a mode | fails as a whole, nothing is sent | an error |

- The line gives the path and the reason.
- When a log of the overlay is left out, the other logs of the overlay are in the zip.
- Exception: a folder has the name of a rolled log. The export logs the warning, then stops reading the rolled logs there. The logs after that number are not in the zip.

### Export while the overlay renames its logs

When its log is full, the overlay renames its files one after the other. It starts with the oldest one. The full log becomes `.1.log`. The overlay then creates a new log. The export takes no lock, so it can read the files in the middle of these steps.

| What the export finds | What the zip holds |
|---|---|
| the current log is missing, because the overlay has just renamed it | the rolled files, from `.1.log` |
| a rolled file is missing, because the overlay has just renamed it | the current log and the files before the missing number. The older files are not in this zip |
| the overlay renames its files between two reads | the same events twice. The export reads a file, then reads it again under its next number |

- The export reads the files from the most recent to the oldest. So a file renamed between two reads is read twice. It is not left out.
- These cases are rare and last an instant. A new export holds every file, unless the overlay renames its files again at that moment.
- The import accepts such a zip. It leaves out the logs of the overlay.

## Import of the data

The zip of an export can be imported into the data folder ([`EF-DON-02`](../functional/functional-specification.md#ef-don-02), routes `POST /api/data/import/inspect` and `POST /api/data/import`, see [api.md](api.md#import-of-the-data)). `d2r-infra` `FsDataFolder` reads the zip, its manifest and each file, and writes the files.

**What is checked first**, the whole zip, before anything is written:

- its size: 10,000 entries at most, and 256 MiB at most once inflated;
- its manifest: the `format` and the `version` 1 of the table above;
- the path of each entry: one of the entries of the table above, nothing else;
- each file, by the parser of its store: the one the application reads that file with.

The inflated size is counted twice. It is first counted from the sizes the entries declare. It is counted again while each entry is read, through a reader bounded by what is left: a declared size may lie or be missing.

The import leaves out the logs of the overlay. Their size still counts in the inflated size. By default, they take 60 MiB at most: six files of 10 MiB. With a larger [`d2r.log.max-size-mb` or `d2r.log.max-files`](configuration.md#rolling), an export can exceed 256 MiB. The import then refuses it.

The parsers check each file as follows:

- the settings are read as `settings.json` is read;
- the collections, the dated collections, the trophies, the favourite lists and the histories are read with their `version` 1 and their fields;
- a newer version is refused.

No parser reads the logs of the overlay. The import does not check their content. It still checks their path. It also refuses an entry present twice. These two checks are the same for every file.

**What the import writes:**

| The zip holds | The data folder |
|---|---|
| a file | the file at the same path is replaced by the bytes of the zip, as they are |
| the trophies of a mode | the trophies of the zip are added to those of the mode (below) |
| the dated collection of a mode | written as it is, only when it is put back (below) |
| a log of the overlay | nothing is written: the log of this computer is kept |
| no file at a path | the file at that path, if any, is kept |

- A zip without a dated collection keeps the dated collection of the mode, unless a trophy of the zip has its start date.
- A dated collection of the zip follows the rules of a restore: put back, kept or replaced (see [business-rules.md](../functional/business-rules.md#dated-collection-and-trophies-of-a-backup)). The current one is read from `<mode>-dated.json`.
- When the zip replaces the dated collection in progress, or a trophy of the zip ends it, the import first copies it to `set-aside/YYYYMMDD/dated-collection-<suffix>-HHMMSS.json` (numbered when the name is taken, [below](#versions-set-aside-by-a-restore)). All these copies are made before the first write. When one fails, nothing is written.
- When a trophy of the zip ends the dated collection in progress, the import deletes it after it writes every file of the zip. It does not delete it when the dated collection of the zip is written in its place.
- A trophy of the zip is added only when the mode has no trophy of the same start date. So no trophy is doubled, and no trophy of the mode is lost.
- The trophies of the mode are read before anything is written. When they cannot be read, the import stops before its first write.

- Each file is written to a temporary file of its folder (`.tmp`), then renamed over it. Its folders are created. A failed rename removes the temporary file.
- The files replaced are not copied first. Nothing else is deleted.
- The files are written in the order of the zip. The first file that cannot be written stops the import. The files written before it stay written.
- `settings.json` is written as it is in the zip: its format (`JsonSettingsStore`, one key per line, `\r\n`) is the one of the exporting application.

**What the application reads again**, at once, even after a failed write (see [configuration.md](configuration.md#settings-of-an-import)):

- the settings;
- the history of the scans;
- the history of the backups;
- the collections of the modes of the zip;
- the dated collections the import wrote.

The favourite lists are read from their files at each use. The saves are then scanned, even after a failed write. So the collections imported take at once what the saves hold.

## What is not stored

- **Parsed saves**: the cache of the parsed files stays in memory. It is rebuilt at each start-up (about 40 ms for 91 files). Only the saves whose date or size changed are re-read during a run ([`EF-SCAN-06`](../functional/functional-specification.md#ef-scan-06)).
- **Content of the scans** (characters, stashes, items): never stored; the API works on the in-memory snapshot.
