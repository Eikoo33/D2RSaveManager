# REST API

[← Index](../../llm.md)

The routes are served under `/api`, on `127.0.0.1:8080` by default. Every error of the API has a single format, described below. Response types: see [data-model.md](data-model.md).

What each route does for the user: [Routes by function of the interface](#routes-by-function-of-the-interface), with the requirements of the [functional specification](../functional/functional-specification.md) each one serves.

## Where the code and the contract are

| Crate | File or module | What it does |
|---|---|---|
| `d2r-http` | `router.rs` and `router/` | the axum router: one module per group of routes |
| `d2r-http` | `api_error` | fixes the HTTP status of each error code |
| `d2r-http` | `HttpErrorCode` (in `api_error`) | the codes of the HTTP layer |
| `d2r-http` | `json_time::rfc3339_millis` | writes a date as text (see [Dates](#dates)) |
| `d2r-http` | `tests/contract_golden.rs` | checks the contract against the golden files, on its copy `backend/testdata/openapi.yaml` |
| `d2r-http` | tests of `api_error` | check that the backend answers exactly the error codes of the contract |
| `d2r-server` | `tests/golden_replay.rs` | replays the golden files against the assembled application |

- **Golden files.** All the responses of this page are recorded in [`backend/testdata/golden/api/`](../../backend/testdata/golden/README.md).
- **Contract.** The full contract (routes, parameters, schemas, HTTP codes) is [openapi.yaml](openapi.yaml). A test of the router checks that its routes are exactly the operations of the contract.
- **Error codes.** The contract is the reference of the error codes. Its list is the `enum` of the `ErrorCode` schema. Two tests check that the backend and the front end hold exactly these codes (see [testing.md](../development/testing.md#error-codes-of-the-contract)).
- **Anchors of the codes.** Each error code has one anchor in this document, in the row that defines it. Every other mention of the code links to it, here and in the other documents (see [documentation.md](../development/documentation.md#a-new-error-code)).

## Error format

An error is returned as `{ code, message, timestamp }`, always in this order:

| Field | Meaning |
|---|---|
| `code` | the error code (tables below) |
| `message` | the text of the error, in the interface language |
| `timestamp` | when the error was answered, in the date format of [Dates](#dates) |

### Codes of the application

| Code | Status | When | Requirements |
|---|---|---|---|
| <a id="bad-request"></a>`BAD_REQUEST` | 400 | a refused value: a parameter of the wrong type, an invalid name, a missing setting | [`EF-ARC-01`](../functional/functional-specification.md#ef-arc-01), [`RG-ARC-05`](../functional/functional-specification.md#rg-arc-05), [`RG-FAV-04`](../functional/functional-specification.md#rg-fav-04), [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07) |
| <a id="not-found"></a>`NOT_FOUND` | 404 | an unknown character, stash, item, folder, list or backup | [`RG-DEP-16`](../functional/functional-specification.md#rg-dep-16), [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07) |
| <a id="game-running"></a>`GAME_RUNNING` | 409 | D2R.exe is running | [`RG-ARC-04`](../functional/functional-specification.md#rg-arc-04), [`RG-DEP-10`](../functional/functional-specification.md#rg-dep-10), [`RG-RST-01`](../functional/functional-specification.md#rg-rst-01) |
| <a id="same-folder"></a>`SAME_FOLDER` | 409 | a character moved to the folder it is already in | [`EF-ARC-02`](../functional/functional-specification.md#ef-arc-02) |
| <a id="file-exists"></a>`FILE_EXISTS` | 409 | the target already holds a file of the character | [`RG-ARC-02`](../functional/functional-specification.md#rg-arc-02), [`RG-RST-03`](../functional/functional-specification.md#rg-rst-03), [`RG-RST-04`](../functional/functional-specification.md#rg-rst-04), [`RG-RST-06`](../functional/functional-specification.md#rg-rst-06) |
| <a id="folder-exists"></a>`FOLDER_EXISTS` | 409 | an archive folder of that name already exists | [`EF-ARC-01`](../functional/functional-specification.md#ef-arc-01) |
| <a id="folder-not-empty"></a>`FOLDER_NOT_EMPTY` | 409 | an archive folder to delete is not empty | [`EF-ARC-01`](../functional/functional-specification.md#ef-arc-01) |
| <a id="backup-running"></a>`BACKUP_RUNNING` | 409 | a backup to delete, a collection to restore, or the data to import, while a backup runs | [`RG-RST-08`](../functional/functional-specification.md#rg-rst-08), [`EF-COL-11`](../functional/functional-specification.md#ef-col-11), [`EF-DON-02`](../functional/functional-specification.md#ef-don-02) |
| <a id="backup-deletion-running"></a>`BACKUP_DELETION_RUNNING` | 409 | another backup to delete, a collection to restore, or the data to import, while a backup is deleted | [`RG-RST-08`](../functional/functional-specification.md#rg-rst-08), [`EF-COL-11`](../functional/functional-specification.md#ef-col-11), [`EF-DON-02`](../functional/functional-specification.md#ef-don-02) |
| <a id="collection-restore-running"></a>`COLLECTION_RESTORE_RUNNING` | 409 | a backup to delete, another collection to restore, or the data to import, while a collection is restored | [`RG-RST-08`](../functional/functional-specification.md#rg-rst-08), [`EF-COL-11`](../functional/functional-specification.md#ef-col-11), [`EF-DON-02`](../functional/functional-specification.md#ef-don-02) |
| <a id="folder-holds-other-modes"></a>`FOLDER_HOLDS_OTHER_MODES` | 409 | an archive folder to delete shows no character in the game mode shown, but holds saves of other game modes | [`RG-MOD-06`](../functional/functional-specification.md#rg-mod-06) |
| <a id="io-error"></a>`IO_ERROR` | 500 | the disk refused a read or a write | [`RG-DEP-13`](../functional/functional-specification.md#rg-dep-13), [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07) |
| codes of the item move | 409 | see [Item move](#item-move) | [`RG-DEP-01`](../functional/functional-specification.md#rg-dep-01) to [`RG-DEP-19`](../functional/functional-specification.md#rg-dep-19) |
| <a id="move-failed"></a>`MOVE_FAILED` | 500 | a write of the item move failed, the files left as they were | [`RG-DEP-13`](../functional/functional-specification.md#rg-dep-13) |
| codes of the move buffer | 409 | [`ALREADY_IN_BUFFER`](#already-in-buffer), [`COMPACT_ITEM_NOT_BUFFERABLE`](#compact-item-not-bufferable), [`HIDDEN_ITEM_NOT_BUFFERABLE`](#hidden-item-not-bufferable): see the [move buffer](#move-buffer) | [`RG-DEP-15`](../functional/functional-specification.md#rg-dep-15), [`RG-DEP-18`](../functional/functional-specification.md#rg-dep-18), [`RG-DEP-19`](../functional/functional-specification.md#rg-dep-19) |
| codes of the favourite lists | 409 | [`FAVOURITE_LIST_EXISTS`](#favourite-list-exists), [`COMPACT_ITEM_NOT_FAVOURITE`](#compact-item-not-favourite), [`HIDDEN_ITEM_NOT_FAVOURITE`](#hidden-item-not-favourite): see [Favourite lists](#favourite-lists) | [`RG-FAV-02`](../functional/functional-specification.md#rg-fav-02), [`RG-FAV-04`](../functional/functional-specification.md#rg-fav-04) |
| <a id="collection-copy-not-found"></a>`COLLECTION_COPY_NOT_FOUND` | 404 | the backup named does not hold the collection of the game mode shown: see [Collection](#collection) | [`EF-COL-11`](../functional/functional-specification.md#ef-col-11) |
| <a id="collection-copy-unreadable"></a>`COLLECTION_COPY_UNREADABLE` | 409 | the collection kept in the backup named cannot be read: see [Collection](#collection) | [`EF-COL-11`](../functional/functional-specification.md#ef-col-11) |
| <a id="dated-collection-choice-required"></a>`DATED_COLLECTION_CHOICE_REQUIRED` | 409 | the backup to restore, or the zip to import, holds another dated collection than the one in progress, and no choice was sent: see [Collection](#collection) and [Import of the data](#import-of-the-data) | [`EF-COL-11`](../functional/functional-specification.md#ef-col-11), [`EF-DON-02`](../functional/functional-specification.md#ef-don-02) |
| codes of the dated collections | 404, 409 | [`DATED_COLLECTIONS_TURNED_OFF`](#dated-collections-turned-off), [`DATED_COLLECTION_IN_PROGRESS`](#dated-collection-in-progress), [`DATED_COLLECTION_NOT_TROPHY_YET`](#dated-collection-not-trophy-yet), [`DATED_COLLECTION_UNREADABLE_SAVE`](#dated-collection-unreadable-save), [`DATED_COLLECTION_NO_SAVES`](#dated-collection-no-saves), [`DATED_COLLECTION_NOT_FOUND`](#dated-collection-not-found), [`TROPHY_NOT_FOUND`](#trophy-not-found), [`TROPHIES_UNREADABLE`](#trophies-unreadable): see [Collection](#collection) | [`EF-COL-12`](../functional/functional-specification.md#ef-col-12) to [`EF-COL-16`](../functional/functional-specification.md#ef-col-16) |
| <a id="data-export-failed"></a>`DATA_EXPORT_FAILED` | 500 | a file of the data folder could not be read, a log of the overlay excepted. The data are not exported: see [Export of the data](#export-of-the-data) | [`EF-DON-01`](../functional/functional-specification.md#ef-don-01) |
| <a id="data-import-not-an-export"></a>`DATA_IMPORT_NOT_AN_EXPORT` | 400 | the file to import is not an export of the data: see [Import of the data](#import-of-the-data) | [`EF-DON-02`](../functional/functional-specification.md#ef-don-02) |
| <a id="data-import-unreadable-file"></a>`DATA_IMPORT_UNREADABLE_FILE` | 400 | a file of the export to import is refused by the reader of its kind | [`EF-DON-02`](../functional/functional-specification.md#ef-don-02) |
| <a id="data-import-running"></a>`DATA_IMPORT_RUNNING` | 409 | a backup to delete, a collection to restore, or another import, while an import of the data writes | [`RG-RST-08`](../functional/functional-specification.md#rg-rst-08), [`EF-COL-11`](../functional/functional-specification.md#ef-col-11), [`EF-DON-02`](../functional/functional-specification.md#ef-don-02) |
| <a id="data-import-write-failed"></a>`DATA_IMPORT_WRITE_FAILED` | 500 | a file of the import could not be written, the import stops there | [`EF-DON-02`](../functional/functional-specification.md#ef-don-02) |

The item move also answers [`DIFFERENT_GAME_MODE`](#different-game-mode) and [`DEAD_HARDCORE_CHARACTER`](#dead-hardcore-character) (409, [`RG-MOD-04`](../functional/functional-specification.md#rg-mod-04), [`RG-MOD-05`](../functional/functional-specification.md#rg-mod-05), see [Game modes](#game-modes)). The addition to the move buffer answers [`DEAD_HARDCORE_CHARACTER`](#dead-hardcore-character) too.

The codes of the item move are [`SAVE_UNREADABLE`](#save-unreadable), [`SOURCE_NOT_ALLOWED`](#source-not-allowed), [`VERSION_MISMATCH`](#version-mismatch), [`CUBE_LEAVES_CHARACTER`](#cube-leaves-character), [`CUBE_INTO_ITSELF`](#cube-into-itself), [`COMPACT_ITEM_STAYS_IN_FILE`](#compact-item-stays-in-file), [`HIDDEN_ITEM_TO_SHARED_STASH`](#hidden-item-to-shared-stash), [`UNKNOWN_SIZE`](#unknown-size), [`NO_CUBE`](#no-cube), [`UNIQUE_CHARM_ALREADY_IN_INVENTORY`](#unique-charm-already-in-inventory), [`NO_ROOM`](#no-room), [`CELL_REFUSED`](#cell-refused), [`EQUIP_REFUSED`](#equip-refused) and [`ITEM_CHANGED`](#item-changed).

### Errors of the HTTP layer

The HTTP layer answers in the same format. The message names the method and the path, without the query.

| Case | Status | Code | Message (en / fr) | Header |
|---|---|---|---|---|
| a path no route serves | 404 | <a id="route-not-found"></a>`ROUTE_NOT_FOUND` | `Unknown route: GET /api/nope` / `Route inconnue : GET /api/nope` | |
| a method the route of the path does not serve | 405 | <a id="method-not-allowed"></a>`METHOD_NOT_ALLOWED` | `Method DELETE not allowed on /api/characters` / `Méthode DELETE non autorisée sur /api/characters` | `Allow`: the methods of the route |
| a body absent or empty | 400 | <a id="malformed-body"></a>`MALFORMED_BODY` | `Missing JSON body` / `Corps JSON absent` | |
| a body malformed or of the wrong type | 400 | [`MALFORMED_BODY`](#malformed-body) | `Invalid JSON body: {detail}` / `Corps JSON invalide : {detail}` | |
| a body that cannot be read (connection cut while it is sent) | 400 | [`MALFORMED_BODY`](#malformed-body) | `Invalid JSON body: Failed to buffer the request body: …` | |
| a body sent without Content-Type, or with a type other than JSON | 415 | <a id="unsupported-media-type"></a>`UNSUPPORTED_MEDIA_TYPE` | `Unsupported content type: the body must be JSON (application/json)` / `Type de contenu non pris en charge : le corps doit être en JSON (application/json)` | `Accept: application/json, application/*+json` |
| a body larger than 2 MB | 413 | <a id="payload-too-large"></a>`PAYLOAD_TOO_LARGE` | `Request body too large (limit: 2 MB)` / `Corps de requête trop volumineux (limite : 2 Mo)` | |
| a required query parameter absent, or a required number empty (`/api/unique?id=`) | 400 | <a id="missing-parameter"></a>`MISSING_PARAMETER` | `Missing parameter: id` / `Paramètre manquant : id` | |

Details of these cases:

- **Required query parameter present but empty.** The answer depends on the parameter:

  | Parameter | Answer to an empty value |
  |---|---|
  | a number: `id` of `/unique`, `started` of `/collection?which=trophy` | 400 [`MISSING_PARAMETER`](#missing-parameter) |
  | `name` of `/character` and of `/backup/copies/{day}/character`, `name` or `category` of `/runeword`, `key` of `/set` and of `/reference` | 404 [`NOT_FOUND`](#not-found): nothing has an empty name or key |
  | `id` of `/stash` | 200, empty lists, as for an unknown stash |
  | `q` of `/catalogue` | 200, `[]` |
  | `format` of `/items/export` | 400 [`BAD_REQUEST`](#bad-request): not a known format |

- **`Allow` header.** It is `GET,HEAD` for a reading route, and `PATCH,DELETE` for `/folders/{name}`.
- **Detail of a malformed body.** `{detail}` is the English text of serde_json, in both languages: `Invalid JSON body: EOF while parsing an object at line 1 column 1`, `Corps JSON invalide : invalid type: string "15", expected i32 at line 1 column 27`.
- **Detail of a body that cannot be read.** It is the English text of axum.
- **Empty body without Content-Type.** It is an absent body (400), not a 415.
- **Size limit.** 2 MB is 2,097,152 bytes, the default limit of axum. Such a body is refused before being read as JSON, whatever its Content-Type.
- **The zip of an import.** The two routes of the import take a zip instead of JSON, with texts of their own: see [Import of the data](#import-of-the-data).

## Reading the requests

**Request bodies** are read strictly:

- unknown fields are ignored;
- a leading BOM is accepted;
- a value of the wrong type (`"30"` for a number, `"true"` or `1` for a boolean) gives a [`MALFORMED_BODY`](#malformed-body);
- a duplicate key gives a [`MALFORMED_BODY`](#malformed-body).

**Query parameters:**

| Type | Accepted | Refused |
|---|---|---|
| number | a decimal integer; surrounding whitespace is ignored | hexadecimal, inner spaces, decimals, values outside 32 bits |
| boolean | exactly `true` or `false` | anything else |

A wrongly typed query parameter (`unique=abc`, `ethereal=maybe`) gives `{ code: "BAD_REQUEST", message }`. The message, in the interface language, names the parameter and the value received: `Invalid value of minSockets: 'abc' (integer expected)`, `Valeur invalide pour ethereal : « maybe » (true ou false attendu)`.

#### Page and size out of range

The `page` and `size` of the paginated routes (`GET /items`, `GET /scans`, `GET /backup/runs`) are never bounded silently. A value outside its range is refused with 400 [`BAD_REQUEST`](#bad-request). The message names the parameter, the number received and the range expected:

| Request | Message (en) | Message (fr) |
|---|---|---|
| `page=-1` | `Invalid value of page: '-1' (integer from 0 expected)` | `Valeur invalide pour page : « -1 » (nombre entier à partir de 0 attendu)` |
| `size=0` on a history | `Invalid value of size: '0' (integer from 1 to 100 expected)` | `Valeur invalide pour size : « 0 » (nombre entier de 1 à 100 attendu)` |
| `size=1001` on the item search | `Invalid value of size: '1001' (integer from 1 to 1000 expected)` | `Valeur invalide pour size : « 1001 » (nombre entier de 1 à 1000 attendu)` |

- The page is checked before the size: `page=-1&size=0` names the page.
- The message quotes the number read, not the text sent: `size=0500` is quoted `500`.
- A page above 2,147,483,647 is refused as a wrongly typed parameter (`integer expected`).
- The front end only sends values inside these ranges.

## Dates

| Dates | Format | Example |
|---|---|---|
| written as text: `timestamp` of the errors, `startedAt` of the scan and backup histories | RFC 3339 in UTC, exactly three fraction digits | `2026-01-01T10:15:30.120Z`, `2026-01-01T00:00:00.000Z` |
| the others: `scannedAt`, `nextScanAt`, `nextDailyAt`, `nextGameAt`, `lastModified`, `startedAt`, `foundAt` of the collection, `startedAt`, `endedAt` of the dated collections and of the trophies, and the parameter `started` of `GET /collection` | a number of milliseconds since 1970 | |

## Routes

| Method | Route | Role |
|---|---|---|
| GET | `/status` | `Status`, including `version`, the version of the application (`1.2.0`, the version of the Cargo workspace), and `collectionNovelties`, the novelties of the collection of the mode shown, or of its dated collection (see [Collection](#collection)) |
| GET / PUT | `/settings` | the settings, see [Settings](#settings) |
| POST | `/rescan` | manual scan |
| GET | `/scans?page=&size=&hideUnchanged=` | page of the scan history, most recent first: `RunPage<ScanRun>`, see [Histories](#histories) |
| GET | `/backup` | `BackupOverview`, see [Backup](#backup) |
| GET | `/backup/runs?page=&size=` | page of the backup history: `RunPage<BackupRun>`, see [Histories](#histories) |
| PUT | `/backup` | changes the backup settings, see [Backup](#backup) |
| POST | `/backup/run` | immediate backup, see [Backup](#backup) |
| POST | `/backup/open-folder` | opens the backup folder in the Explorer, response **204** without a body, see [Opening a backup folder](#opening-a-backup-folder) |
| GET | `/backup/copies` | `BackupCopy[]`: the dated backups of the backup folder, newest first (see [Restore from a backup](#restore-from-a-backup)) |
| GET | `/backup/copies/{day}/characters` | `CharacterInfo[]`: the characters of the backup `day`. `folder` and `archived` give their place in it |
| GET | `/backup/copies/{day}/character?folder=&name=&auras=&leftSkill1=&rightSkill1=&leftSkill2=&rightSkill2=&mercenarySkill=&timedSkills=&mercenaryTimedSkills=&exchangedHands1=&exchangedHands2=` | `CharacterDetail` of a character of the backup `day`, as `/character` gives a character of the saves. `name` is required. An empty or absent `folder` is the top of the backup. `auras` [chooses the auras that count](#auras-that-count). `mercenarySkill` [chooses the skill of the mercenary](#skill-of-the-mercenary). `timedSkills` [chooses the active skills with a duration](#active-skills-with-a-duration). `exchangedHands1` and `exchangedHands2` [exchange the two weapons in hand](#exchange-of-the-two-weapons). The others [choose the skills of the buttons](#skills-of-the-buttons) |
| POST | `/backup/copies/{day}/restore` | `{ folder?, name }` → `RestoreResult`: restores a character of the backup `day` in its place (see below) |
| DELETE | `/backup/copies/{day}` | sends the backup `day` to the Windows Recycle Bin, response **204** without a body (see [Restore from a backup](#restore-from-a-backup)) |
| POST | `/backup/copies/{day}/open-folder` | opens the folder of the backup `day` in the Explorer, response **204** without a body, see [Opening a backup folder](#opening-a-backup-folder) |
| GET / POST | `/folders` | list / creation of the archive folders. POST takes `{ name }` and answers **201**. See [Folder names](#folder-names) |
| PATCH / DELETE | `/folders/{name}` | rename / delete (empty folder only) |
| GET | `/characters` | `CharacterInfo[]`. `homonymFolders` names the other folders holding a character of the same name ([`RG-ARC-06`](../functional/functional-specification.md#rg-arc-06)) |
| GET | `/character?folder=&name=&auras=&leftSkill1=&rightSkill1=&leftSkill2=&rightSkill2=&mercenarySkill=&timedSkills=&mercenaryTimedSkills=&exchangedHands1=&exchangedHands2=` | `CharacterDetail`, see [Character detail](#character-detail) |
| POST | `/characters/move` | moves characters between folders, see [Move of characters](#move-of-characters) |
| GET | `/stashes`, `/stash?id=` | `StashInfo[]`, `StashDetail`, see [Shared stashes](#shared-stashes) |
| GET | `/set?key=` | `SetInfo` |
| GET | `/unique?id=` | `UniqueInfo` |
| GET | `/runeword?name=&category=` | `RunewordInfo`: the copies of a runeword made in a base of one category, see [Copies of a runeword](#copies-of-a-runeword) |
| GET | `/spare` | `SpareItems`: the copies that you do not need, and the stored copies better than a worn one, see [Spare copies](#spare-copies) |
| GET | `/items?…` | `ItemPage`: the item search, see [Item search](#item-search) |
| GET | `/items/ids?q=` | `string[]`: the identifiers of the items that a text finds, see [Identifiers found by a text](#identifiers-found-by-a-text) |
| POST | `/items/move/preview` | `{ itemId, destination }` → `MovePreview`: checks a move of one item without writing anything (see below) |
| POST | `/items/move/preview-series` | `{ destination, items: [{ itemId, cell?, slot? }] }` → `{ items: [{ itemId, preview, error }] }`: previews a series of moves to one place, each item after the previous ones, without writing anything (see below) |
| POST | `/items/move` | `{ itemId, contentHash, destination }` → `MovePreview`: moves one item, then the next scan sees it at its new place (see below) |
| GET / DELETE | `/buffer` | the move buffer: `BufferView`. DELETE empties it. See below |
| POST | `/buffer` | `{ itemId }` → **201** + `BufferView`: puts an item aside |
| POST | `/buffer/remove` | `{ reference }` → `BufferView`: removes one reference |
| GET / POST | `/favourites` | the favourite lists: `FavouritesView`. POST `{ name }` → **201** + `FavouritesView`: creates an empty list. See [Favourite lists](#favourite-lists) |
| PATCH / DELETE | `/favourites/{name}` | `{ newName }` → `FavouritesView`: renames the list `name`, found regardless of case. DELETE deletes it → `FavouritesView` |
| POST | `/favourites/{name}/items` | `{ itemId, position? }` → `FavouritesView`: adds an item of the last scan to the list, at the end or at `position` |
| DELETE | `/favourites/{name}/items/{id}` | → `FavouritesView`: removes the entry of game identifier `id` |
| POST | `/favourites/{name}/buffer` | `{ entryIds }` → `FavouritesBufferResult`: puts the chosen entries of the list in the move buffer |
| GET | `/collection?which=&started=` | `CollectionView`: the collection of the game mode shown, its dated collection or one of its trophies (see [Collection](#collection)) |
| GET / POST / DELETE | `/collection/dated` | `DatedCollections`: the dated collection of the mode shown and its trophies. POST starts the dated collection → **201** + `DatedCollectionStarted`. DELETE deletes it → `DatedCollectionDeleted` |
| POST | `/collection/seen` | → `{ seen }`: clears the novelties of the collection of the mode shown and of its dated collection |
| GET | `/collection/copies` | `CollectionBackup[]`: the backups of the collection of the mode shown, newest first |
| POST | `/collection/restore` | `{ day, dated? }` → `CollectionRestored`: replaces the collection of the mode shown by the one kept in a dated backup, and brings back its dated collection and its trophies |
| GET | `/catalogue?q=` | `CatalogueMatch[]`: the entries of the catalogue whose name matches `q`, owned or not (see [Search of the catalogue](#search-of-the-catalogue)) |
| GET | `/reference?key=` | `ReferenceItem`: a unique or set item described from the game tables, owned or not (see [Item described from the tables](#item-described-from-the-tables)) |
| GET | `/data/export` | the zip of the data of the data folder, as a file to download, see [Export of the data](#export-of-the-data) |
| POST | `/data/import/inspect` | the zip of an export (`application/zip`) → `DataImportInspection`: what it holds, compared with the data folder; nothing is written, see [Import of the data](#import-of-the-data) |
| POST | `/data/import?dated=` | the zip of an export (`application/zip`) → `DataImportResult`: its files written over those of the data folder, then read again. The logs of the overlay are not written. `dated` (`keep` or `replace`) chooses between two dated collections |
| GET | `/logs?lines=&level=&category=&source=` | `RecentLogs`: the last events of the logs of the application or of the overlay, see [Logs](#logs) |
| POST | `/logs/open-folder` | opens the logs folder in the Explorer, response **204** without a body, see [Logs](#logs) |
| GET | `/items/export?format=` | export of the whole inventory as a file to download, see below. `format` is required: `csv`, `json` or `xlsx` |

In the backup routes, `{day}` is the name of the dated folder of a backup, `YYYYMMDD-<mode>`.

### Routes by function of the interface

Each function of the interface goes through these routes (types: [data-model.md](data-model.md)):

| Function | Routes | Requirements |
|---|---|---|
| Status, settings, scan | `GET /api/status`, `GET/PUT /api/settings`, `POST /api/rescan`, `GET /api/scans` | [`EF-SCAN-04`](../functional/functional-specification.md#ef-scan-04) to [`EF-SCAN-08`](../functional/functional-specification.md#ef-scan-08), [`EF-REG-01`](../functional/functional-specification.md#ef-reg-01), [`EF-REG-02`](../functional/functional-specification.md#ef-reg-02), [`EF-ETAT-01`](../functional/functional-specification.md#ef-etat-01), [`EF-ETAT-03`](../functional/functional-specification.md#ef-etat-03) |
| Characters, archiving | `GET /api/characters`, `GET /api/character`, `POST /api/characters/move`, `GET/POST /api/folders`, `PATCH/DELETE /api/folders/{name}` | [`EF-PERS-01`](../functional/functional-specification.md#ef-pers-01) to [`EF-PERS-11`](../functional/functional-specification.md#ef-pers-11), [`EF-MULE-01`](../functional/functional-specification.md#ef-mule-01) to [`EF-MULE-04`](../functional/functional-specification.md#ef-mule-04), [`EF-OVL-10`](../functional/functional-specification.md#ef-ovl-10), [`EF-ARC-01`](../functional/functional-specification.md#ef-arc-01), [`EF-ARC-02`](../functional/functional-specification.md#ef-arc-02) |
| Stashes | `GET /api/stashes`, `GET /api/stash` | [`EF-COF-01`](../functional/functional-specification.md#ef-cof-01) to [`EF-COF-03`](../functional/functional-specification.md#ef-cof-03) |
| Game modes | `GET /api/status`, `GET/PUT /api/settings`; no route of their own | [`EF-MOD-01`](../functional/functional-specification.md#ef-mod-01) to [`EF-MOD-04`](../functional/functional-specification.md#ef-mod-04), [`RG-MOD-01`](../functional/functional-specification.md#rg-mod-01) to [`RG-MOD-10`](../functional/functional-specification.md#rg-mod-10) |
| Items | `GET /api/items`, `GET /api/items/ids`, `GET /api/set`, `GET /api/unique`, `GET /api/runeword`, `GET /api/spare`, `GET /api/items/export` | [`EF-RECH-01`](../functional/functional-specification.md#ef-rech-01) to [`EF-RECH-05`](../functional/functional-specification.md#ef-rech-05), [`EF-OBJ-02`](../functional/functional-specification.md#ef-obj-02), [`EF-OBJ-06`](../functional/functional-specification.md#ef-obj-06), [`RG-OBJ-06`](../functional/functional-specification.md#rg-obj-06), [`RG-OBJ-08`](../functional/functional-specification.md#rg-obj-08), [`EF-DEP-08`](../functional/functional-specification.md#ef-dep-08), [`EF-OVL-11`](../functional/functional-specification.md#ef-ovl-11), [`EF-EXP-01`](../functional/functional-specification.md#ef-exp-01) to [`EF-EXP-03`](../functional/functional-specification.md#ef-exp-03) |
| Item move | `POST /api/items/move/preview`, `POST /api/items/move/preview-series`, `POST /api/items/move`, `GET/POST/DELETE /api/buffer`, `POST /api/buffer/remove`; `GET /api/items?buffered=true` (search of the buffer) | [`EF-DEP-01`](../functional/functional-specification.md#ef-dep-01) to [`EF-DEP-07`](../functional/functional-specification.md#ef-dep-07) |
| Favourite lists | `GET/POST /api/favourites`, `PATCH/DELETE /api/favourites/{name}`, `POST /api/favourites/{name}/items`, `DELETE /api/favourites/{name}/items/{id}`, `POST /api/favourites/{name}/buffer` | [`EF-FAV-01`](../functional/functional-specification.md#ef-fav-01) to [`EF-FAV-09`](../functional/functional-specification.md#ef-fav-09) |
| Collection | `GET /api/collection`, `POST /api/collection/seen`, `GET /api/collection/copies`, `POST /api/collection/restore`, `GET/POST/DELETE /api/collection/dated`, `GET /api/catalogue`, `GET /api/reference`; the number of novelties through `GET /api/status` | [`EF-COL-01`](../functional/functional-specification.md#ef-col-01) to [`EF-COL-08`](../functional/functional-specification.md#ef-col-08), [`EF-COL-11`](../functional/functional-specification.md#ef-col-11) to [`EF-COL-16`](../functional/functional-specification.md#ef-col-16) |
| Backups | `GET/PUT /api/backup`, `POST /api/backup/run`, `GET /api/backup/runs` | [`EF-COP-01`](../functional/functional-specification.md#ef-cop-01) to [`EF-COP-04`](../functional/functional-specification.md#ef-cop-04), [`RG-COP-08`](../functional/functional-specification.md#rg-cop-08), [`EF-GIT-01`](../functional/functional-specification.md#ef-git-01) to [`EF-GIT-03`](../functional/functional-specification.md#ef-git-03) |
| Restore from a backup | `GET /api/backup/copies`, `GET /api/backup/copies/{day}/characters`, `GET /api/backup/copies/{day}/character`, `POST /api/backup/copies/{day}/restore`, `DELETE /api/backup/copies/{day}`, `POST /api/backup/open-folder`, `POST /api/backup/copies/{day}/open-folder` | [`EF-RST-01`](../functional/functional-specification.md#ef-rst-01) to [`EF-RST-04`](../functional/functional-specification.md#ef-rst-04), [`RG-RST-08`](../functional/functional-specification.md#rg-rst-08) |
| Logs | `GET /api/logs`, `POST /api/logs/open-folder`; the level through `GET/PUT /api/settings` | [`EF-JRN-02`](../functional/functional-specification.md#ef-jrn-02) to [`EF-JRN-04`](../functional/functional-specification.md#ef-jrn-04) |
| Data of the data folder | `GET /api/data/export`, `POST /api/data/import/inspect`, `POST /api/data/import` | [`EF-DON-01`](../functional/functional-specification.md#ef-don-01), [`EF-DON-02`](../functional/functional-specification.md#ef-don-02) |

### Settings

`GET /settings` and `PUT /settings` read and change these fields:

| Field | Values | Meaning |
|---|---|---|
| [`savesDir`](configuration.md#savesdir) | a path | the saves folder in use |
| `savesDirImposed` | boolean | whether the saves folder was [given at the start](configuration.md#priority) of the application. Served only: a change request ignores it |
| [`language`](configuration.md#language) | `en` / `fr` | the interface language |
| [`itemLanguage`](configuration.md#itemlanguage) | `en` / `fr` | the language of the items |
| [`scanIntervalMinutes`](configuration.md#scanintervalminutes) | 0–1440 | the interval of the scheduled scan |
| [`liveScanSeconds`](configuration.md#livescanseconds) | 0–3600 | the interval of the live scan, rescheduled live |
| [`muleRegex`](configuration.md#muleregex) | a pattern | the names of the mules |
| [`showMiscItems`](configuration.md#showmiscitems) | boolean, `false` by default | whether the miscellaneous items are listed |
| [`datedCollections`](configuration.md#datedcollections) | boolean, `true` by default | whether the dated collections are used, see below the table |
| [`logLevel`](configuration.md#loglevel) | `error` / `warn` / `info` / `debug`, `info` by default | the lowest level written to the logs, applied at once ([`EF-JRN-02`](../functional/functional-specification.md#ef-jrn-02)) |
| [`gameKind`](configuration.md#gamekind) | `expansion` / `rotw`, `rotw` by default | the kind of game of the game mode chosen ([`EF-MOD-01`](../functional/functional-specification.md#ef-mod-01)) |
| [`hardcore`](configuration.md#hardcore) | boolean, `false` by default | whether the game mode chosen is hardcore |
| [`gameModeLocked`](configuration.md#gamemodelocked) | boolean, `false` by default | whether the game mode is locked ([`EF-MOD-03`](../functional/functional-specification.md#ef-mod-03)) |
| [`maxFloatingCards`](configuration.md#maxfloatingcards) | integer from 1, `10` by default | the highest number of floating cards open at the same time on one screen ([`EF-PERS-12`](../functional/functional-specification.md#ef-pers-12)). Served only: a change request ignores it |
| [`overlayOpacity`](configuration.md#overlayopacity) | 10–100, `50` by default | the opacity of the surfaces of the overlay, in percent |
| [`overlayStartWithGame`](configuration.md#overlaystartwithgame) | boolean, `true` by default | whether the overlay starts with the game. At the end of the game, the application asks the overlay to stop, whatever the value |
| [`overlayPlace`](configuration.md#overlayplace) | `left` / `centre` / `right`, `centre` by default | where the overlay sits at the top of the screen |
| [`overlayShortcut`](configuration.md#overlayshortcut) | a shortcut, `Ctrl+Space` by default | the shortcut that opens and folds the overlay. Its text follows a [fixed form](configuration.md#shortcut-of-the-overlay) |
| `settingsVersion` | integer from 1 | the version number of the settings answered, see [Version of the settings](#version-of-the-settings) |

The setting [`datedCollections`](configuration.md#datedcollections):

- When false, the dated collection in progress is paused and the trophies are kept as they are.
- When false, the scans record nothing in them, and what is found meanwhile never counts.
- A change of the value scans the saves at once (trigger `CHANGE`), before the answer.

Rules of `PUT /settings`:

- `settingsVersion` is checked first, see [Version of the settings](#version-of-the-settings);
- an absent or `null` field is unchanged;
- [`maxFloatingCards`](configuration.md#maxfloatingcards) is accepted and ignored, whatever its value. So a client can send back whole the settings it read. The value is set [in the file only](configuration.md#number-of-floating-cards);
- `savesDirImposed` is accepted and ignored, whatever its value. The application sets it at its start;
- a blank [`savesDir`](configuration.md#savesdir) is unchanged;
- while `savesDirImposed` is true, any [`savesDir`](configuration.md#savesdir) is accepted and ignored:
  - the answer gives the folder in use;
  - the other fields are saved;
  - a folder that `settings.json` holds [does not change](configuration.md#priority). When the file holds no folder or cannot be read, the save writes the folder given at the start;
- [`language`](configuration.md#language) and [`itemLanguage`](configuration.md#itemlanguage) accept exactly a code, and a blank value is unchanged;
- any other language is refused before any change: 400 [`BAD_REQUEST`](#bad-request), `Unknown language: de (accepted codes: en, fr)`. The check is `d2r-app` `settings::language_update`, which reads the language sent;
- [`gameKind`](configuration.md#gamekind) accepts exactly one of its two values, and a blank value is unchanged. Any other value is refused before any change: 400 [`BAD_REQUEST`](#bad-request), `Unknown game kind: lod (accepted values: expansion, rotw)`. The check is `d2r-app` `settings::game_kind_update`;
- while the game mode is locked, a request that would change [`gameKind`](configuration.md#gamekind) or [`hardcore`](configuration.md#hardcore) is refused before any change: 400 [`BAD_REQUEST`](#bad-request), `The game mode is locked: unlock it in the settings before changing it`. The [`gameModeLocked`](configuration.md#gamemodelocked) of the request applies first:
  - unlocking and changing the mode in one request is accepted;
  - locking and changing it in one request is refused;
  - sending the values already set is accepted;
- an [`overlayOpacity`](configuration.md#overlayopacity) outside its range is refused before any change: 400 [`BAD_REQUEST`](#bad-request), `Overlay opacity must be between 10 and 100%`;
- [`overlayPlace`](configuration.md#overlayplace):
  - it accepts exactly one of its three values;
  - a blank value is unchanged;
  - any other value is refused before any change: 400 [`BAD_REQUEST`](#bad-request), `Unknown overlay place: top (accepted values: left, centre, right)`;
  - the check is `d2r-app` `settings::overlay_place_update`;
- [`overlayShortcut`](configuration.md#overlayshortcut):
  - it accepts only a text in the [fixed form](configuration.md#shortcut-of-the-overlay);
  - a blank value is unchanged;
  - any other text is refused before any change: 400 [`BAD_REQUEST`](#bad-request), `Invalid overlay shortcut: Space. Write Ctrl, Alt or both, then Shift if needed, in this order, then one key: a letter, a digit, F1 to F12, Space or Tab. Windows keeps Alt+Tab and Alt+F4. Examples: Ctrl+Space, Ctrl+Alt+F5`;
  - a shortcut that another program already uses is accepted. The overlay then keeps [its former shortcut](configuration.md#shortcut-of-the-overlay), if it has one;
  - the check is `d2r-app` `settings::overlay_shortcut_update`;
- a change of [`overlayOpacity`](configuration.md#overlayopacity), [`overlayStartWithGame`](configuration.md#overlaystartwithgame), [`overlayPlace`](configuration.md#overlayplace) or [`overlayShortcut`](configuration.md#overlayshortcut) does not scan the saves;
- a change of [`gameKind`](configuration.md#gamekind) or [`hardcore`](configuration.md#hardcore) scans the saves again before the answer;
- [`logLevel`](configuration.md#loglevel) accepts exactly one of its four values, in lower case, and a blank value is unchanged. Any other value is refused before any change: 400 [`BAD_REQUEST`](#bad-request), `Unknown log level: verbose (accepted values: error, warn, info, debug)`. The check is `d2r-app` `settings::log_level_update`.

#### Version of the settings

The application numbers its settings, so that a client that keeps them knows when they changed elsewhere ([`EF-REG-03`](../functional/functional-specification.md#ef-reg-03)).

- **The number.** It is 1 when the application starts. It grows by 1 at each change of the settings or of the backup settings that changes at least one value. A request that is refused, or that sends the values already set, leaves it as it is. It is kept in memory only, so it starts again at 1 with the application. A client therefore compares it for equality, never for order.
- **Where it is answered.** `settingsVersion` of `GET /status`, and of the answers of `GET /settings`, `PUT /settings`, `GET /backup` and `PUT /backup`: the number of the settings answered.
- **Where it is sent.** `PUT /settings` and `PUT /backup` take an optional `settingsVersion`: the number the client read its settings at.

| `settingsVersion` sent | Result |
|---|---|
| absent or `null` | no check: the change applies |
| the current number | the change applies |
| any other number | 409 <a id="settings-changed"></a>`SETTINGS_CHANGED`, nothing is changed |

- The check comes before every other refusal of the request.
- The check and the change are made under one lock: two changes sent on the same number cannot both apply.
- Message: `The settings were changed elsewhere since this page read them: they have been read again, check them and save again.` / `Les réglages ont été modifiés ailleurs depuis leur lecture par cette page : ils ont été relus, vérifiez-les puis enregistrez de nouveau.`
- The refusal is logged, see [configuration.md](configuration.md#what-the-logs-record).

The code: `d2r-app` `settings::check_version`, which compares the number sent with the current one, and `settings::VersionedSettings`, the settings with their number, read by `AppSettings::versioned`.

**Golden files.** `error-settings-changed` (`PUT /settings`) and `error-backup-settings-changed` (`PUT /backup`), both sent with the number 0, which is never current.

### Logs

`GET /logs` answers the last events of the logs, `RecentLogs { entries, categories }` ([`EF-JRN-03`](../functional/functional-specification.md#ef-jrn-03)):

| Parameter | Values | Default |
|---|---|---|
| `lines` | integer from 1 to 1000: the number of events answered | 200 |
| `level` | `error`, `warn`, `info` or `debug`, in lower case: the lowest level answered | every level |
| `category` | a category of the logs (`scan`, `git`…), compared exactly | every category |
| `source` | `application` or `overlay`, in lower case: whose logs are read | `application` |

- **Events.** An event is a dated line of the log and its continuation lines (`details`, without their indentation). The events that pass the filters are answered from the oldest to the newest.
- **Source.** The overlay is another process. It writes its own files, in the same format.

  | `source` | Files read |
  |---|---|
  | `application` | `d2r-save-manager.log`, then its rolled files |
  | `overlay` | `d2r-overlay.log`, then its rolled files |

  The other parameters apply to both sources in the same way.
- **Files read.** The API reads the current file first. While events are missing, it reads the rolled files, from the newest. The current file can be missing. The rolled files start at `.1.log`. The reading stops at the first missing number. A file that cannot be read gives no line.
- **Line out of format.** A line that is neither dated nor indented (a file of an earlier version, a cut line) is kept whole as a continuation line of the event before it. Before the first event of a file, it is ignored.
- **Categories.** `categories` is the sorted list of every category of the logs, `app` included. It is the same whatever the source and the events answered. An unknown `category` answers no event.
- **No log file.** The answer has no event. It is not an error. The source `overlay` has no log file when the overlay never ran.
- **File in use.** The application or the overlay may write or rename its files during the read. The read takes no lock. So neither of them waits. While the current file is renamed, the answer holds the events of the rolled files.
- **Refusals**, 400 [`BAD_REQUEST`](#bad-request). The parameters are checked in this order: `lines`, `level`, `source`.

  | Request | Message (en) |
  |---|---|
  | `lines=0`, `lines=1001` | `Invalid value of lines: '0' (integer from 1 to 1000 expected)` |
  | `lines=ten` | `Invalid value of lines: 'ten' (integer expected)` |
  | `level=verbose`, `level=WARN` | `Invalid value of level: 'verbose' (error, warn, info or debug expected)` |
  | `source=game`, `source=Overlay` | `Invalid value of source: 'game' (application or overlay expected)` |

- An empty parameter (`level=`) counts as absent.

`POST /logs/open-folder` ([`EF-JRN-04`](../functional/functional-specification.md#ef-jrn-04)) opens the folder `logs` of the data folder in the Explorer of Windows and answers **204** without a body. The folder is created first when it does not exist. When it cannot be created, a warning is logged, nothing opens and the answer is still 204.

The code: `d2r-http` `router/logs.rs`, `d2r-app` `logs::recent_logs` (the reading and the filters), its type `LogSource` (the source asked for) and `logs::log_line` (a line read back), ports `LogFiles` and `FolderOpener`.

### Histories

`GET /scans` and `GET /backup/runs` answer a page of a history, `RunPage<T>`:

| Parameter | Values | Default |
|---|---|---|
| `page` | integer from 0 | 0 |
| `size` | integer from 1 to 100 | 20 |

A value outside these ranges is refused, see [Page and size out of range](#page-and-size-out-of-range). A page beyond the last one is answered empty. It is not an error.

`GET /scans` takes one more parameter, `hideUnchanged`. It is a boolean, `false` by default:

| `hideUnchanged` | Scans answered |
|---|---|
| absent, empty or `false` | every scan |
| `true` | the scans that changed something (`changed`), and the scans with unreadable files (`errorCount` above 0) |

- The filter applies before the paging. The pages hold only the scans left by the filter. `total` counts only these scans.
- The answer does not say how many scans are hidden.
- An invalid value (`hideUnchanged=maybe`) is refused with 400 [`BAD_REQUEST`](#bad-request): `Invalid value of hideUnchanged: 'maybe' (true or false expected)`.
- The message names one wrong parameter only, the first in this order:
  1. a wrongly typed `page` or `size`;
  2. an invalid `hideUnchanged`;
  3. a `page` or a `size` out of its range.
- The rule is `ScanFilter::shows` (`d2r-app`, `scan::scan_history`).

`ScanRun` holds, among others, `changed`, `writtenFiles`, `removedFiles`, `reparsedFiles`, `cachedFiles`, `fullRewrite`, `details`, `itemLanguage` and `build`. See [storage.md](storage.md) for their meaning.

`BackupRun` holds, among others, `error` and `failures`. `error` is the first cause of a failed backup. `failures` lists every cause, 50 at most. See [data-model.md](data-model.md) for their meaning.

### Backup

**`GET /backup`** answers `BackupOverview`:

- the backup settings;
- the state;
- the last backup (`lastRun`);
- `defaultGitMessage`, the default commit message of the interface language: the one used when `gitMessage` is sent empty;
- `dirExists`, true when the backup folder is set and exists on the disk. Otherwise, the interface disables its button that opens the folder;
- `settingsVersion`, the version number of the settings answered (see [Version of the settings](#version-of-the-settings)).

**`PUT /backup`** takes these fields. An absent field is unchanged.

| Field | Values | Meaning |
|---|---|---|
| `enabled` | boolean | automatic backup |
| `dir` | an absolute path | the backup folder |
| `onStartup` | boolean | a backup at start-up |
| `gameIntervalMinutes` | 0–1440 | the interval of the backups during the game |
| `dailyTime` | `"HH:mm"`, or `"H:mm"` served back as `"HH:mm"`; `""` = none | the time of the daily backup |
| `git` | boolean | commit and push after each backup |
| `gitMessage` | one line, 200 characters at most; `""` = the default message of the interface language | the commit message |
| `gitSshKey` | the path of an SSH private key for the push; `""` = the machine's ssh | the key of the push |
| `keptCopies` | integer, 0 or more; `0` = keep every backup | the number of dated backups kept for each game mode after a backup (see [Backups kept](#backups-kept)) |
| `settingsVersion` | integer, optional | the version number the client read the settings at, see [Version of the settings](#version-of-the-settings) |

A `settingsVersion` other than the current one is refused 409 [`SETTINGS_CHANGED`](#settings-changed), before any other check.

It is refused (400) in these cases:

- `enabled` without a folder;
- a relative folder, or one inside the saves folder;
- an invalid time;
- a negative `keptCopies`;
- a commit message on several lines, or too long.

A `keptCopies` that is not an integer is refused 400 [`MALFORMED_BODY`](#malformed-body), like any refused body.

It reschedules the daily backup and answers `BackupOverview`.

**`POST /backup/run`** makes an immediate backup (trigger `MANUAL`), even if automatic backup is disabled. It answers `BackupOverview`, or 400 without a folder.

#### Backups kept

After each backup that ends without error, the oldest dated folders of the backup folder are deleted for good, without the Recycle Bin. The rule also applies when the only failures of the backup are saves whose content cannot be read. `keptCopies` folders remain in each group ([`EF-COP-04`](../functional/functional-specification.md#ef-cop-04), [`RG-COP-08`](../functional/functional-specification.md#rg-cop-08)):

| Group | Folders |
|---|---|
| one per game mode | `YYYYMMDD-<mode>`, `<mode>` being `ROTW`, `ROTW-HC`, `EXPANSION` or `EXPANSION-HC` |
| the folders without a mode | `YYYYMMDD`, written before the backups by mode |

- Only a folder whose name is a valid date, with or without a known mode suffix, is counted and deleted. Any other folder or file is left alone.
- The newest are kept, by the date of their name. A folder written by the backup that just ran is never deleted.
- `keptCopies` at `0` keeps everything. A backup with any other failure deletes nothing.
- A folder that cannot be deleted is logged (`WARN`) and does not make the backup fail.

### Folder names

A folder name is the name of a creation, the new name of a rename, or the target of `/characters/move`. Its Unicode whitespace is trimmed first. The name is then refused with 400 [`BAD_REQUEST`](#bad-request) in these cases. The message quotes the name as it was sent.

| Case | Message |
|---|---|
| missing | `Missing folder name` / `Nom de dossier manquant` |
| empty | |
| invalid: more than 80 UTF-16 units, a character Windows forbids, a leading or trailing dot | `Invalid folder name: “a/b”` |
| reserved by Windows: `CON`, `PRN`, `AUX`, `NUL`, `COM0`–`COM9`, `LPT0`–`LPT9`, any case | `Name reserved by Windows: “CON”` |

The check is `d2r-core` `save_files::validate_folder_name`, which applies these rules to a folder name.

### Character detail

`GET /character?folder=&name=` answers `CharacterDetail`. The other parameters are optional. They carry the choices of the user on the sheet:

| Parameter | What it chooses |
|---|---|
| `auras` | [the auras that count](#auras-that-count) |
| `leftSkill1`, `rightSkill1`, `leftSkill2`, `rightSkill2` | [the skill of each button](#skills-of-the-buttons), with the weapon set I, then II |
| `mercenarySkill` | [the attack skill of the mercenary](#skill-of-the-mercenary) |
| `timedSkills` | [the active skills with a duration](#active-skills-with-a-duration) |
| `mercenaryTimedSkills` | [the active skills that the items of the mercenary cast](#active-skills-of-the-items-of-the-mercenary) |
| `exchangedHands1`, `exchangedHands2` | [the simulated exchange of the two weapons in hand](#exchange-of-the-two-weapons), with the weapon set I, then II |

The fields are detailed in [data-model.md](data-model.md). What each one gives:

| Field | What it gives | Requirement |
|---|---|---|
| `mercenary` | the identity of its mercenary, see below | [`EF-PERS-10`](../functional/functional-specification.md#ef-pers-10) |
| `hiddenItems` | its hidden items, for the layouts only, see below | |
| `hiddenCells` | the cells of the hidden items of its grids | |
| `inventoryCarryConflicts` | the limited uniques its inventory holds more than once, see below | [`RG-DEP-02`](../functional/functional-specification.md#rg-dep-02) |
| `experience` | its experience, see below | |
| `weaponSetInHand` | 1 or 2: the weapon set in hand at the last save, [the tab I or II of the game](../functional/calculation-engine.md#the-two-tabs-of-weapons). 1 when its save could not be read. No parameter changes it | [`RG-PERS-01`](../functional/functional-specification.md#rg-pers-01) |
| `stats` | its statistics, base and with its items for each weapon set | [`EF-PERS-08`](../functional/functional-specification.md#ef-pers-08) |
| `mercenaryStats` | the statistics of its mercenary, see below | [`EF-PERS-09`](../functional/functional-specification.md#ef-pers-09) |
| `quests` | its quests and waypoints by act, see below | [`RG-QUE-01`](../functional/functional-specification.md#rg-que-01) |
| `skills` | its skill trees, see below | |
| `auras` | the auras that act on it or on its mercenary, see below | [`RG-PERS-03`](../functional/functional-specification.md#rg-pers-03) |

#### `mercenary`

`MercenaryInfo` (mercenary information). It is `null` without a mercenary.

| Field | What it gives |
|---|---|
| name, kind, variant | in the interface language |
| `variantSkill` | the language-independent identifier of the variant skill: its column `skill` of `skills.txt` (the name of the skill in the game table). Empty without one |
| `variantSkillLevel` | the base level of the variant skill |
| `variantSkillLevelWithItems` | its level with the +all skills and +that skill of the items it wears, set bonuses included |
| `variantSkillLevelSources` | the detail by source of the latter: `SourceLine`s adding up to it, base, then items and set bonuses |
| `auras` | the auras the items it wears give when equipped, see below |
| act, hire difficulty, dead, level, experience bounds | |

Without a variant skill, `variantSkillLevel`, `variantSkillLevelWithItems` and `variantSkillLevelSources` are 0, 0 and `[]`.

`auras` gives the auras of the mercenary's items ([`EF-PERS-11`](../functional/functional-specification.md#ef-pers-11)). It is a list of `MercenaryAura { skill, name, element, level, sources }`:

| Field | What it gives |
|---|---|
| `skill` | the language-independent identifier, column `skill` of `skills.txt`, for the icon |
| `name` | in the item language |
| `element` | its damage element: `fire`, `cold`, `lightning`, `poison`, `magic` or null |
| `level` | the levels of its items, added up |
| `sources` | one `item` `SourceLine` per item that gives it |

- `element` comes from the column `EType` of `skills.txt`, the element of the damage of the skill. It is null without one or for an unknown skill. Holy Freeze is `cold`, Concentration null.
- The items whose requirements it does not meet are left out.
- The list is sorted by skill id, and `[]` without any aura.
- Its own aura is not one of them.

#### `hiddenItems`

The hidden items are the miscellaneous items while the setting [`showMiscItems`](configuration.md#showmiscitems) is false (which items: [Which items are miscellaneous](../functional/business-rules.md#which-items-are-miscellaneous)).

- **Which ones.** Those of its inventory, personal stash, cube and equipment (a quiver in a hand).
- **Form.** `ItemRecord`s: identifier, content hash, place, described item in the item language.
- **For the layouts only.** They are never in `items`, never searched, never counted (`itemCount`, status, facets).
- **Cells.** The cells of those of the grids are in `hiddenCells`.
- **Not served.** The hidden items of the belt, of the cursor and stored elsewhere.
- **With [`showMiscItems`](configuration.md#showmiscitems) true**, nothing is hidden and both lists are empty.

#### `inventoryCarryConflicts`

The limited uniques its inventory holds more than once. The game does not produce this state: it is left by an older tool. The list is there to warn of them ([`RG-DEP-02`](../functional/functional-specification.md#rg-dep-02)). It is empty if there is none.

#### `experience`

`CharacterExperience { experience, levelExperience, nextLevelExperience }`, from `experience.txt`:

- the experience of the character;
- the experience that reaches its level;
- the experience that reaches its next level, null at level 99.

It is null when its save could not be read.

#### `mercenaryStats`

The statistics of its mercenary and its level. It is `null` without a mercenary of known type and experience ([`EF-PERS-09`](../functional/functional-specification.md#ef-pers-09)). It also holds the fields below. For a mercenary, three things count in `withSkills`: the auras, its passive skill and the active skills with a duration of the character that [reach the mercenary](#active-skills-with-a-duration), such as Battle Orders. The auras and these active skills also count in the `withSkills` of each weapon of `twoWeapons`.

- **`defense`**: a `DetailedValue { base, withItems, sources }`. `withItems` is the defense that the mercenary panel of the game shows. The `SourceLine`s of `sources` add up to it. They come in this order: base, items and set bonuses, then the dexterity of the items.
- **`attackRating`**: a `DetailedValue` too. Its `sources` can end with a percent line. The bonuses against demons and undead do not count.
- **`damage`**: one `DamageLine { kind, min, max, seconds, sources }` per kind that is not 0, in the order physical, fire, cold, lightning, poison. The magic damage of the items is not served. It is null with a usable weapon in each hand.
  - `seconds` is the length of the poison, in seconds. It is the average of the lengths of the sources that have one. It is null for the other kinds. A poison of less than a second also has `tenths`, its length in tenths of a second. The field is absent otherwise.
  - `sources` are the `DamageSourceLine { kind, name, itemId, pieces, min, max }` adding up to `min` and `max`: base, items and set bonuses, then strength, dexterity and percent for the physical damage. The lines are whole numbers ([rule](../functional/calculation-engine.md#whole-points-of-the-parts)). See [data-model.md](data-model.md).
- **`twoWeapons`**: the attack rating and the damages of each weapon of a mercenary who holds two usable weapons. The field is absent in the other cases.
- **`withSkills`**: the values that the auras, the passive skill of the mercenary and the active skills of the character change. It is an array of two elements, one per weapon set of the character. The auras of the character depend on its weapon set. Each element is a `StatsWithSkills`, as in [`withSkills` of `stats`](#withskills-of-stats), or null when no value changes. `mana` and `stamina` are always null, and `advanced` has no line of mana nor of stamina. The only passive skill of a mercenary is Iron Skin. It changes `defense`, whatever the auras. Its line has no `origin`.

`twoWeapons` is an array of two `MercenaryWeaponStats`: the weapon of the right hand, then the one of the left hand. The mercenary has one weapon set. So the array is not split by weapon set. Its elements have the fields of those of [`twoWeapons` of `stats`](#twoweapons-of-stats), except `withSkills`. Here `withSkills` is an array of two elements, one per weapon set of the character. Each one is a `WeaponStatsWithSkills`, or null.

| The mercenary holds | `attackRating` | `damage` | `twoWeapons` |
|---|---|---|---|
| no usable weapon, or one | the usual value | the damages | absent |
| a usable weapon in each hand | it counts all the items, both weapons included | null | the values of each weapon |

With two weapons, the interface shows the values of `twoWeapons` instead of `attackRating` and `damage`.

**`skills`** gives the skills of the mercenary and their values ([`RG-PERS-09`](../functional/functional-specification.md#rg-pers-09)). It is a `MercenarySkills { usable, attack, aura }`:

- `usable` is the list of its skills, in the order of `hireling.txt`. Each one has its name, its icon and its levels. `aura` tells which one is its aura.
- `attack` is a `MercenaryAttack { skillId, defaultSkillId, level, values }`. `level` is the level of the skill in its values. An active Battle Command of the character raises it, unlike the level of `usable`. `values` is an array of two [`SkillValues`](#skillbuttons-of-stats), one per weapon set of the character. The parameter `mercenarySkill` [chooses the skill](#skill-of-the-mercenary).
- `aura` is a `MercenaryAuraSkill { skillId, level, values }`. Its `level` has the same meaning as the one of `attack`. It is null for a mercenary without an aura. The `kind` of its `values` is `spell` for Holy Freeze and `none` for the other auras.

Example: the mercenary of the reference character Eikar. The values come from the golden file `character-Eikar`. This mercenary has bare hands. Its skills are Jab and Holy Freeze. The example leaves out `usable`, the values of the weapon set II and the sources.

```json
{
  "attack": {
    "skillId": 10, "defaultSkillId": 10, "level": 23,
    "values": [{
      "kind": "hits",
      "hits": [{
        "name": null, "itemId": null,
        "attackRating": { "value": 8254 },
        "damage": [
          { "kind": "physical", "min": 242, "max": 271, "seconds": null },
          { "kind": "cold", "min": 125, "max": 130, "seconds": null }
        ]
      }],
      "converted": null, "ownDamage": null, "damage": [], "perSecond": null
    }]
  },
  "aura": {
    "skillId": 114, "level": 16,
    "values": {
      "kind": "spell", "hits": [], "converted": null, "ownDamage": null,
      "damage": [{ "kind": "cold", "min": 25, "max": 52, "seconds": null }],
      "perSecond": null
    }
  }
}
```

Example: a made-up mercenary with two swords. The example leaves out the other fields, the elemental damages and the lines of the sources.

```json
{
  "attackRating": { "base": 2745, "withItems": 2745, "sources": [] },
  "damage": null,
  "twoWeapons": [
    {
      "name": "Grief",
      "itemId": "044c2505",
      "attackRating": { "base": 2745, "withItems": 2745, "sources": [] },
      "damage": [{ "kind": "physical", "min": 734, "max": 760, "seconds": null, "sources": [] }],
      "withSkills": [null, null]
    },
    {
      "name": "Phase Blade",
      "itemId": "f6382abc",
      "attackRating": { "base": 2745, "withItems": 2745, "sources": [] },
      "damage": [{ "kind": "physical", "min": 334, "max": 360, "seconds": null, "sources": [] }],
      "withSkills": [null, null]
    }
  ]
}
```

Example of `withSkills`: the mercenary of the reference character Valhara, with the auras of her weapon set II. The example only keeps the attack rating and the lines of the auras.

```json
{
  "attackRating": {
    "value": 11001,
    "sources": [
      { "kind": "skill", "name": "Fanaticism", "itemId": null, "pieces": null, "level": 1, "origin": "item", "value": 1002 }
    ]
  }
}
```

#### `auras`

The auras that act on the character or on its mercenary ([rule](../functional/calculation-engine.md#where-the-auras-come-from)). Each one is an `AuraOption { key, skillId, name, origin, levels, reachesCharacter, reachesMercenary, sources, levelSources }`. The list is sorted by origin, then by `skillId`. It is empty without such an aura, and when the save could not be read.

- `origin` is `item` (the items of the character), `mercenary` (the skill of its mercenary) or `mercenaryItem` (the items of its mercenary).
- `key` is `<origin>:<skillId>`. It names the aura in the parameter `auras`.
- `levels` holds the level with the weapon set I, then II, of the character. It is null for a weapon set without the aura.
- `reachesCharacter` tells whether the aura changes a value of the sheet of the character. `reachesMercenary` tells the same for its mercenary ([rule](../functional/calculation-engine.md#on-whom-an-aura-has-an-effect)). One of the two is always true. A client can hide an aura on the sheet that it does not reach.
- `sources` holds the items that give the aura. It is empty for `mercenary`.
- `levelSources` holds the items that only raise its level. It is empty for `item` and `mercenaryItem`.
- An item is `{ name, itemId, slot }`. `slot` is the number of its slot. It is null for a charm. `slot` and `itemId` are null for the bonuses of a whole set. See [`AuraOption`](data-model.md#statistics).
- The aura of the character itself is not in the list. It is [the skill of its right button](#skills-of-the-buttons).
- The auras of the list do not depend on the parameters of the request. Only `levels` can change: an active Battle Command of [`timedSkills`](#active-skills-with-a-duration) raises the level of the aura of the mercenary. This skill is no item, so it is not in `levelSources`.

Example: the reference character Valhara.

```json
"auras": [
  { "key": "item:122", "skillId": 122, "name": "Fanaticism", "origin": "item", "levels": [null, 1],
    "reachesCharacter": true, "reachesMercenary": true,
    "sources": [{ "name": "Mania", "itemId": "6926f596", "slot": 11 }], "levelSources": [] },
  { "key": "mercenary:98", "skillId": 98, "name": "Might", "origin": "mercenary", "levels": [18, 18],
    "reachesCharacter": true, "reachesMercenary": true,
    "sources": [], "levelSources": [] },
  { "key": "mercenaryItem:113", "skillId": 113, "name": "Concentration", "origin": "mercenaryItem", "levels": [20, 20],
    "reachesCharacter": true, "reachesMercenary": true,
    "sources": [{ "name": "Pride", "itemId": "2a69cdb4", "slot": 4 }], "levelSources": [] }
]
```

#### Auras that count

The parameter `auras` tells which auras count in every `withSkills`: those of `stats`, of `mercenaryStats` and of each weapon of `twoWeapons`. They also count in the values of [`skillButtons`](#skillbuttons-of-stats). The rest of the answer does not depend on it.

Its value is a list of keys of `AuraOption`, separated by commas.

| `auras` | Auras that count |
|---|---|
| absent | the [auras counted by default](../functional/calculation-engine.md#auras-counted-by-default): the whole list `auras` of the answer |
| empty (`auras=`) | none |
| `auras=item:122,mercenaryItem:113` | those of the list |

- A key that is not in the list `auras` of the answer is ignored, without an error. A text that is not a key is ignored too.
- The active aura of the character itself counts in every case. It is the one of its right button. A key `own:<skillId>` is ignored like any other unknown key.
- The server computes the values again from the characters that its snapshot keeps. This computation reads no file. The request itself goes through the snapshot, with or without a choice. When the snapshot is out of date, the server scans first: the saves for `/character`, the backup for `/backup/copies/{day}/character`.
- No choice changes anything for a save that could not be read.

Example: the reference character Baltazar. Its right button holds Concentration with the weapon set I. Its mercenary has Holy Freeze.

| Physical damage, weapon set I | Without `auras` | `auras=` | `auras=&rightSkill1=0` |
|---|---|---|---|
| the character | 4–9 | 4–9 | `damage` is null |
| its mercenary | 391–443, plus cold damage 125–130 | 391–443, without cold damage | `withSkills` is null |

#### Skills of the buttons

Each weapon set has a left button and a right button ([rule](../functional/calculation-engine.md#skills-of-the-two-buttons)). These parameters choose what the buttons hold:

| Parameter | Value | Absent or empty |
|---|---|---|
| `leftSkill1`, `rightSkill1` | the identifier of a skill (`*Id` of `skills.txt`), for the weapon set I. 0 is Attack | the skill of the save |
| `leftSkill2`, `rightSkill2` | the same, for the weapon set II | the skill of the save |

- A choice that makes no sense is ignored, without an error:
  - a skill that is not in `usable` of its weapon set;
  - a skill that its button does not accept.
- When a skill is ignored, the button holds the skill of the save, or Attack.
- A value that cannot be read is refused with 400 [`BAD_REQUEST`](#bad-request). Example: `Invalid value of leftSkill1: 'smite' (integer expected)`.
- An aura on the right button is the active aura of the character for this weapon set. So the button also changes every `withSkills` of this set. Those of `mercenaryStats` change too.

#### Skill of the mercenary

`mercenarySkill` is the identifier of an attack skill of the mercenary. `mercenaryStats.skills` then gives the values of this skill ([rule](../functional/calculation-engine.md#skills-of-the-mercenary)).

- Absent or empty: the skill of `defaultSkillId`. It is the first one that deals damage, even when its `kind` is `otherWeapon` or `none`. When no skill deals damage, it is the first one.
- A skill that the mercenary does not have is ignored, without an error.
- The aura of the mercenary is ignored too. It is always active.
- A value that is not an integer is refused with 400 [`BAD_REQUEST`](#bad-request): `Invalid value of mercenarySkill: 'Jab' (integer expected)`.
- The save holds no choice for a mercenary. So there is no equivalent of `savedSkillId`.

#### Active skills with a duration

`timedSkills` tells which skills with a duration are active, such as Battle Orders ([`RG-PERS-10`](../functional/functional-specification.md#rg-pers-10), [rule](../functional/calculation-engine.md#skills-with-a-duration)). Its value is a list of `id` of [`stats.timedSkills`](#timedskills-of-stats), separated by commas. Example: `timedSkills=149,138,60i`.

- `60` is the skill 60 of the character. `60i` is the skill 60 that an item gives.
- Absent or empty: no skill is active.
- The list holds for the character, for its mercenary and for the two weapon sets.
- The [base values, `equipped`, `defense`, `attackRating` and `damage` of `stats`](#defense-attackrating-and-damage-of-stats) do not change.
- An active skill changes:
  - every `withSkills`: those of `stats`, of `mercenaryStats` and of each weapon of `twoWeapons`;
  - `passiveChances` and `passiveSkills` of `stats`, when Battle Command raises the levels;
  - the values of [`skillButtons`](#skillbuttons-of-stats) and of the skills of the mercenary;
  - `level`, `chosen` and `active` of [`stats.timedSkills`](#timedskills-of-stats);
  - `levels` of [`auras`](#auras), when Battle Command raises the level of the aura of the mercenary.
- A skill that is not in `stats.timedSkills` is ignored, without an error. A text that is not an identifier is ignored too.
- Some skills exclude each other. Among them, the first chosen one in the order of `stats.timedSkills` counts. The order of the parameter changes nothing.
- A skill that asks for a shape counts only when the skill of this shape is active too.

Example: the reference character Picsou, with `timedSkills=149,138` (Battle Orders and Shout). The two skills act on his mercenary too.

| Value, weapon set I | Without `timedSkills` | With it |
|---|---|---|
| life of the character | 1667, `withSkills[0].life` is null | 3708 |
| defense of the character, with Iron Skin | 354 | 788 |
| life of the mercenary | 1480, `withSkills[0].life` is null | 3374 |

#### Active skills of the items of the mercenary

`mercenaryTimedSkills` tells which skills are active among those that the items of the mercenary cast, such as the Fade of Treachery ([`RG-PERS-10`](../functional/functional-specification.md#rg-pers-10), [rule](../functional/calculation-engine.md#skills-that-the-items-of-the-mercenary-cast)). Its value is a list of `id` of [`stats.mercenaryTimedSkills`](#mercenarytimedskills-of-stats), separated by commas. Example: `mercenaryTimedSkills=60i,267i`.

- Absent or empty: none is active.
- An active skill changes the values of the mercenary: every `withSkills` of `mercenaryStats` and the values of its `skills`. It changes nothing in the values of the character.
- It also changes `chosen` and `active` of `stats.mercenaryTimedSkills`.
- A skill that is not in this list is ignored, without an error. A text that is not an identifier is ignored too.
- Among the skills that exclude each other, the first chosen one in the order of the list counts.
- The skills of `timedSkills` that reach the mercenary still count. When both parameters give the same skill, the highest level counts, once.

Example: the reference character Ilda, with `mercenaryTimedSkills=267i,278i` (Fade and Venom of Treachery). The values come from the golden file `character-Ilda-mercenary-timed-skills`.

| Value of the mercenary | Without `mercenaryTimedSkills` | With it |
|---|---|---|
| resistances in Hell | 27, 75, 57 and 85, `withSkills[0]` is null | 75, 75, 75 and 85 |
| poison damage of its attack skill | 75, in 5 seconds | 311–331, in 0.4 second |

#### Exchange of the two weapons

`exchangedHands1=true` gives the values of the weapon set I as if its two weapons were exchanged. `exchangedHands2=true` does the same for the weapon set II. It is a simulation: nothing is written. Rules: [Two weapons in hand](../functional/calculation-engine.md#two-weapons-in-hand).

- It changes the elements of `stats` for this weapon set. The weapon that goes to the right hand comes first in `twoWeapons`, `passiveChances` and the `hits` of `skillButtons`.
- The other weapon set does not change. Nor do the other fields of the answer.
- `items` keep their real slots.
- A weapon set without a weapon that the character can use in each hand ignores the parameter. Its element of `twoWeapons` is null.
- `false`, empty or absent: the real values. Any other value than `true` or `false` is refused with 400 [`BAD_REQUEST`](#bad-request).

Example: the reference character Picsou, with `exchangedHands1=true`. The values come from the golden file `character-Picsou-exchanged-hands`.

| Value of the weapon set I | Without the parameter | With it |
|---|---|---|
| weapon of the right hand, `twoWeapons[0][0].name` | Grief | Phase Blade |
| attack speed, `equipped[0].attackSpeed` | 46 | 10 |
| critical strike, `passiveChances[0]` | 35 for Grief, then 19 | 19, then 35 for Grief |

#### `defense`, `attackRating` and `damage` of `stats`

Each field is an array of two elements, one per weapon set, parallel to `equipped`. The auras and the skills do not count. The values that the passive skills, the auras and the [active skills with a duration](#active-skills-with-a-duration) change are in [`withSkills`](#withskills-of-stats).

- **`defense`** and **`attackRating`**: each element is a `DetailedValue`, as for the mercenary. The bonuses against demons and undead do not count in `attackRating`.
- **`damage`**: each element is a list of `DamageLine`, as for the mercenary. It can also be null.

| Case | `damage` | `defense` and `attackRating` |
|---|---|---|
| the character has a weapon in each hand and can use both | null for this weapon set | the usual values |
| the save could not be read | null for both weapon sets | 0, without sources |

With a usable weapon in each hand, `attackRating` counts the items, both weapons included. The attack rating and the damages of each weapon are in [`twoWeapons`](#twoweapons-of-stats). The interface then shows the values of `twoWeapons` instead of `attackRating` and `damage`.

#### `twoWeapons` of `stats`

This field gives the attack rating and the damages of each weapon of a character who holds two usable weapons ([`RG-PERS-07`](../functional/functional-specification.md#rg-pers-07)). It is an array of two elements, one per weapon set, parallel to `equipped`.

| Case | What the field holds |
|---|---|
| neither weapon set has a usable weapon in each hand | the field is absent |
| the save could not be read | the field is absent |
| only one weapon set has them | null for the other weapon set |
| the weapon set has them | two `WeaponStats { name, itemId, attackRating, damage, withSkills }`: the weapon of the right hand, then the one of the left hand |

- `name` is the name of the weapon in the item language. `itemId` is its `ItemRecord.id`.
- `attackRating` is a `DetailedValue`. `damage` is a list of `DamageLine`. Neither counts the skills.
- `withSkills` is `WeaponStatsWithSkills { attackRating, damage }`, or null when no skill changes a value.
  - `attackRating` is a `ValueWithSkills`, or null.
  - `damage` is the full list of the `DamageLine`s, or null. The mastery of the weapon changes the physical damage only. Fire Mastery and Lightning Mastery raise the damage of their element. An aura changes the physical damage or adds an elemental damage.
- The line of a mastery or of an aura has the kind `skill`, its `name` and its `level`. The other lines of a damage have no `level`.
- The game shows the values with the skills. When `withSkills` is null, it shows the values with the items.
- The `attackRating` of this `withSkills` counts every passive skill, Penetrate included, and the auras. For this weapon, it replaces the `attackRating` of the [`withSkills` of `stats`](#withskills-of-stats).

Example: the reference character Picsou, with weapon set I. The example shows the weapon of the left hand. It leaves out the elemental damages. In both `attackRating` fields, it only keeps the line of the skill.

```json
{
  "name": "Phase Blade",
  "itemId": "f6382abc",
  "attackRating": { "base": 500, "withItems": 968, "sources": [] },
  "damage": [
    {
      "kind": "physical", "min": 45, "max": 51, "seconds": null,
      "sources": [
        { "kind": "item", "name": "Phase Blade", "itemId": "f6382abc", "pieces": null, "min": 31, "max": 35 },
        { "kind": "strength", "name": null, "itemId": null, "pieces": null, "min": 14, "max": 16 }
      ]
    }
  ],
  "withSkills": {
    "attackRating": {
      "value": 1742,
      "sources": [
        { "kind": "skill", "name": "Blade Mastery", "itemId": null, "pieces": null, "level": 6, "value": 774 }
      ]
    },
    "damage": [
      {
        "kind": "physical", "min": 62, "max": 70, "seconds": null,
        "sources": [
          { "kind": "item", "name": "Phase Blade", "itemId": "f6382abc", "pieces": null, "min": 31, "max": 35 },
          { "kind": "strength", "name": null, "itemId": null, "pieces": null, "min": 15, "max": 17 },
          { "kind": "skill", "name": "Blade Mastery", "itemId": null, "pieces": null, "level": 6, "min": 16, "max": 18 }
        ]
      }
    ]
  }
}
```

#### `withSkills` of `stats`

This field gives the values that the passive skills of the character, the auras and the [active skills with a duration](#active-skills-with-a-duration) change ([`RG-PERS-03`](../functional/functional-specification.md#rg-pers-03)). It is an array of two elements, one per weapon set, parallel to `equipped`.

| Case | Element |
|---|---|
| no skill changes a value with this weapon set | null |
| the save could not be read | null |
| a skill changes a value | `StatsWithSkills { life, mana, stamina, resistances, maxResistances, defense, attackRating, damage, advanced }` |

- `life`, `mana`, `stamina`, `defense` and `attackRating` are each a `ValueWithSkills { value, sources }`. Each one is null when no skill changes it. `life`, `mana` and `stamina` are the maximum values. Only a skill with a duration changes `life` and `mana`.
- `attackRating` counts the mastery of the weapon when the character can use one weapon only.
- `damage` is the full list of the `DamageLine`s when the mastery of this weapon, Fire Mastery, Lightning Mastery, an aura or an active skill with a duration changes them. Otherwise it is null.
- The mastery of the weapon changes the physical damage only. Fire Mastery and Lightning Mastery raise the damage of their element. An aura changes the physical damage or adds an elemental damage. The lines of the masteries and of the auras have the kind `skill`.
- With a usable weapon in each hand, this field counts no mastery of a weapon. `damage` is null. The masteries of the weapons and the damages with the skills are in [`twoWeapons`](#twoweapons-of-stats).
- `resistances` has four elements: `fire`, `cold`, `lightning` and `poison`. Each one is an array of three `ValueWithSkills` (Normal, Nightmare, Hell), or null. An element can have no line of kind `skill`, when a skill only raises its maximum.
- `maxResistances` has the same four elements. Each one is a `ValueWithSkills`, or null. Only an aura raises a maximum resistance, [active or not](../functional/calculation-engine.md#what-an-aura-gives-when-it-is-not-active). The line of an aura that is not active has no `origin`. It has `passiveAuraPoints` instead.
- `advanced` holds only the lines that a skill changes or adds.
- The part of a skill is a `SourceLine` of kind `skill`. Its `name` is the name of the skill in the item language. Its `level` is the level of the skill with the items. The other kinds of line have no `level`.
- The line of an aura also has an `origin`, as in [`auras`](#auras). The line of a passive skill has none. The line of a skill with a duration has none either.
- Some auras give a bonus when they are not active. The line of this bonus has the field `passiveAuraPoints`. This field holds the points invested in the aura, without the items. The other lines do not have it.
- [`mercenaryStats`](#mercenarystats) has the same field, for the mercenary.

Example: the reference character Valhara, an Amazon. Her skill Penetrate is at level 8. The example leaves out the lines of the items. These lines add up to 507 in each element. It also leaves out the damages. Two auras change them with the weapon set I, three with the weapon set II.

```json
"withSkills": [
  {
    "life": null, "mana": null, "stamina": null,
    "resistances": { "fire": null, "cold": null, "lightning": null, "poison": null },
    "maxResistances": { "fire": null, "cold": null, "lightning": null, "poison": null },
    "defense": null,
    "attackRating": {
      "value": 5446,
      "sources": [
        { "kind": "base", "name": null, "itemId": null, "pieces": null, "value": 1905 },
        { "kind": "dexterity", "name": null, "itemId": null, "pieces": null, "value": 245 },
        { "kind": "skill", "name": "Penetrate", "itemId": null, "pieces": null, "level": 8, "value": 2789 }
      ]
    },
    "advanced": []
  },
  {
    "life": null, "mana": null, "stamina": null,
    "resistances": { "fire": null, "cold": null, "lightning": null, "poison": null },
    "maxResistances": { "fire": null, "cold": null, "lightning": null, "poison": null },
    "defense": null,
    "attackRating": {
      "value": 6632,
      "sources": [
        { "kind": "base", "name": null, "itemId": null, "pieces": null, "value": 1905 },
        { "kind": "dexterity", "name": null, "itemId": null, "pieces": null, "value": 295 },
        { "kind": "skill", "name": "Penetrate", "itemId": null, "pieces": null, "level": 8, "value": 2842 },
        { "kind": "skill", "name": "Fanaticism", "itemId": null, "pieces": null, "level": 1, "origin": "item", "value": 1082 }
      ]
    },
    "advanced": []
  }
]
```

#### `timedSkills` of `stats`

This field gives the skills with a duration that the character can have active ([`RG-PERS-10`](../functional/functional-specification.md#rg-pers-10)). It is an array of two lists, one per weapon set shown, parallel to `equipped`. Both lists are empty when the save could not be read. Each skill is a `TimedSkillOption`. The parameter [`timedSkills`](#active-skills-with-a-duration) makes them active.

| Field | What it gives |
|---|---|
| `id` | the name of the line in the parameter: `60`, or `60i` for the skill of an item. It is unique in the list |
| `skillId`, `name`, `icon` | the skill, its name in the item language and the key of its icon |
| `level` | its level. Its lines in the details have the same level. Battle Command raises it when it is active. Nothing raises the level of an item |
| `weaponSet` | 1 or 2: the weapon set whose items [give this level](../functional/calculation-engine.md#weapon-set-that-gives-the-level) |
| `item` | null for the skill of the character. Otherwise the item that gives it: `name`, `trigger` and `chance` |
| `reachesMercenary` | whether it changes the values of the mercenary too |
| `excludes` | the `id` of the lines of the list that cannot be active with it |
| `group` | the number of its [group](../functional/calculation-engine.md#skills-that-exclude-each-other), or null. It names a group of skills that exclude each other |
| `asksFor` | the `id` of the line that gives the shape it asks for, or null. When two lines give it, the chosen one, or else the first one |
| `chosen` | whether the request names it |
| `active` | whether it counts in the values |

`chosen` and `active` give the state of a skill:

| `chosen` | `active` | Meaning |
|---|---|---|
| false | false | the user did not choose it |
| true | true | it counts |
| true | false, and the skill of `asksFor` is not active | it has no effect: its shape is not active |
| true | false, in the other cases | it has no effect: a chosen skill of `excludes` counts instead |

- The skills of the class come first, in the order of the save. Those that the items give come after.
- A skill that the character has and that an item gives has two lines. The one of the item comes right after the other one. They exclude each other.
- `trigger` of `item` is `attack`, `striking`, `kill`, `struck` or `charges`. `chance` is in percent. It is null for `charges`.
- The two lists can differ. Example: a list holds Frenzy only with a melee weapon in each hand.

Example: Battle Orders of the reference character Picsou, with `timedSkills=149,138`. The values come from the golden file `character-Picsou-timed-skills`. The example leaves out the lines of the items in `life`.

```json
"timedSkills": [
  [
    { "id": "149", "skillId": 149, "name": "Battle Orders", "icon": "battleorders", "level": 32, "weaponSet": 2, "item": null,
      "reachesMercenary": true, "excludes": [], "group": null, "asksFor": null, "chosen": true, "active": true }
  ]
],
"withSkills": [
  {
    "life": {
      "value": 3708,
      "sources": [
        { "kind": "base", "name": null, "itemId": null, "pieces": null, "value": 1471 },
        { "kind": "skill", "name": "Battle Orders", "itemId": null, "pieces": null, "level": 32, "value": 2041 }
      ]
    }
  }
]
```

#### `mercenaryTimedSkills` of `stats`

This field gives the skills that the items of the mercenary cast by themselves ([`RG-PERS-10`](../functional/functional-specification.md#rg-pers-10)). It is one list of `TimedSkillOption`, since a mercenary has one weapon set. The parameter [`mercenaryTimedSkills`](#active-skills-of-the-items-of-the-mercenary) makes them active. The fields are those of [`timedSkills`](#timedskills-of-stats), with these values:

- `id` always ends with `i`, and `item` is never null;
- `trigger` of `item` is never `charges`, and `chance` is never null;
- `weaponSet` is always 1;
- `reachesMercenary` is always true.

The list is empty without a mercenary, without such an item, and when the save could not be read.

#### `skillButtons` of `stats`

This field gives the skills of the two buttons and their values ([`RG-PERS-08`](../functional/functional-specification.md#rg-pers-08)). It is an array of two elements, one per weapon set, parallel to `equipped`. Both are null when the save could not be read.

Each element is a `SkillButtons { usable, left, right, auras }`:

- `usable` is the list of the skills that the character can put on a button. Each one has its name, its icon, its level, its place in the skill trees and the buttons that accept it.
- `left` and `right` are each a `SkillButton { skillId, savedSkillId, level, shapes, shape, holyShield, values }`.
  - `skillId` is the skill that the button holds. `savedSkillId` is the one that it holds without a choice of the user. They differ when the user chose another skill.
  - `level` is the level of the skill in its values. An active Battle Command of [`timedSkills`](#active-skills-with-a-duration) raises it. The `level` of `usable` does not count Battle Command. Both are null for Attack and the throws.
  - `shapes` holds the possible shapes of the skill. `shape` is the shape that the values count. It is the active shape of [`timedSkills`](#active-skills-with-a-duration). Without an active one, it is the first element of `shapes`.
  - `holyShield` tells whether the values count the damage of Holy Shield. It is true when Holy Shield is active in [`timedSkills`](#active-skills-with-a-duration). It is null for a skill other than Smite. It is null too when Holy Shield is not in `stats.timedSkills` of the weapon set.
- `auras` holds the auras that the items give and that deal damage around the character: Holy Fire, Holy Freeze, Holy Shock and Sanctuary. Each one is an `ItemAura { skillId, name, icon, level, values }`. The list is empty without any.
  - `level` is the level of the aura with this weapon set. The levels of several items add up. Battle Command does not raise it.
  - `values` has the kind `spell`.
  - An aura that the parameter [`auras`](#auras-that-count) switches off is not in the list. That parameter does not offer Sanctuary, which changes no value of the sheet. So the parameter never removes it.
  - The right button can hold the same aura. It is in the list only when the level of the items is higher.

`values` is a `SkillValues`. Its `kind` tells which fields are filled. The others are empty or null:

| `kind` | What the skill is | Fields filled |
|---|---|---|
| `hits` | it hits with a weapon, with bare hands, with the shield or with a kick | `hits`, and sometimes `converted` and `ownDamage` |
| `spell` | a spell, or an aura that deals damage around its bearer, such as Holy Fire | `damage`: one line per type |
| `damagePerSecond` | a spell whose damage lasts | `perSecond`, and `damage` for what it deals at once |
| `otherWeapon` | it asks for a weapon that the character does not hold | none |
| `none` | it deals no damage, or its calculation is not known | none |

- `hits` has one element per weapon that the skill uses. Smite, a kick and bare hands have one element.
- `attackRating` of a hit is null when the game shows none, as for Smite.
- `damage` of a hit is null when a part of it is not known. The skill then has an attack rating without any damage. Example: a kick with ethereal boots. The attack rating can be shown alone.
- The lines of `damage` add up to the damage that the game shows. Example: Dragon Tail of the reference character Anjali has 47–72 of physical damage, 155–237 of fire, 18–54 of cold and 2–23 of lightning. The game shows 222–386.
- `converted` is the part of the physical damage that the skill deals as another type. The lines of `hits` are those before this change.
- `ownDamage` is the damage of the skill itself, shown apart. It can be of any type. Its `kind` gives the type. Examples: the physical damage of Leap Attack, the lightning damage of Charged Strike, the poison damage of Plague Javelin with its `seconds`. It does not add up with `hits`.
- Every value has its `sources`, as in `withSkills`. A damage can also have lines of kind `synergy`. Such a line has no `level`. Its `points` are the points invested in the other skill.
- The physical damage and the elemental damages have the types of `DamageLine`. A spell or a converted part can also have the type `magic`.

Example: Smite of the reference character Qarom, with the weapon set II. The values come from the golden file `character-Qarom-skills`. The parameters are `auras=&leftSkill2=97&rightSkill2=98&timedSkills=117`. The right button holds Might. The example leaves out some sources.

```json
"left": {
  "skillId": 97, "savedSkillId": 0, "level": 6, "shapes": [], "shape": null, "holyShield": true,
  "values": {
    "kind": "hits",
    "hits": [
      {
        "name": "Spirit", "itemId": "ab4205e8", "attackRating": null,
        "damage": [
          {
            "kind": "physical", "min": 179, "max": 553, "seconds": null,
            "sources": [
              { "kind": "skill", "name": "Might", "itemId": null, "pieces": null, "level": 12, "origin": "own", "min": 54, "max": 166 },
              { "kind": "skill", "name": "Holy Shield", "itemId": null, "pieces": null, "level": 11, "min": 26, "max": 29 }
            ]
          }
        ]
      }
    ],
    "converted": null, "ownDamage": null, "damage": [], "perSecond": null
  }
}
```

#### `unusableItems` and `equippedSources`

Both are in `stats` (one per weapon set) and in `mercenaryStats` (one).

**`unusableItems`** gives the ids (`ItemRecord.id`) of the active items that do not count, because their wearer does not meet their requirements ([`RG-PERS-01`](../functional/functional-specification.md#rg-pers-01)).

- The active items are the worn items and, for the character, the charms of its inventory.
- In `stats`, there is one list per weapon set, parallel to `equipped`. In `mercenaryStats`, one list.
- The lists are empty when everything counts.
- The layouts draw these items on a red background.

**`equippedSources`** details each value with the items by source: a `StatBreakdown` of lines `SourceLine { kind, name, itemId, pieces, value }` adding up to the value.

- For an `item` or `ownSetBonus` line, `itemId` is the `ItemRecord.id` of the item, among the items of its wearer. The Skills tab opens the item with it. It is null for the other lines.
- A `quest` line holds the scrolls of Anya's quest in the resistances of a character.
- The items and sets are named in the item language.

See [data-model.md](data-model.md).

#### `advanced`

The advanced statistics are the lines of the Advanced Stats screen of the game, with these choices of the application:

- The application gives no line to the statistics that vary with the time of day in the game. No item of the game gives them, so no line is missing.
- The application adds the lines of the auras, of the chances to cast and of the reanimations. The game does not list them.

Rules: [Advanced statistics](../functional/calculation-engine.md#advanced-statistics).

`advanced` is in `stats` and in `mercenaryStats`:

- In `stats`, there is one list of lines per weapon set, parallel to `equipped`.
- In `mercenaryStats`, there is one list.
- In `stats`, two lines can leave the list for a chance of [`passiveChances`](#passivechances-of-stats): `item_deadlystrike` for a `criticalStrike`, and `item_pierce` for a `pierce`. A `thrownCriticalStrike` alone leaves `item_deadlystrike` in the list.
- A list is empty when the active items give no advanced statistic. Both lists of `stats` are also empty when the save could not be read.

A line is an `AdvancedStatLine { stat, layer, text, value, numbered, sources }`:

| Field | What it gives |
|---|---|
| `stat` | the name of the statistic in `itemstatcost.txt`, the same in every language |
| `layer` | the parameter of the statistic, such as the skill of an aura. 0 without one |
| `text` | the text of the game with the sum, in the item language |
| `value` | the sum, in the unit of the text and with the sign it shows: -18 for "-18% to Enemy Physical Damage Resistance" |
| `numbered` | false when the text shows no number, such as "Cannot Be Frozen". Do not show the values of such a line |
| `sources` | the `SourceLine`s adding up to `value`: items and set bonuses |

`stat` and `layer` together identify a line in its list. See [data-model.md](data-model.md).

#### `passiveChances` of `stats`

This field gives the chances of critical strike and of pierce that the passive skills of the character give, with those of its items ([`RG-PERS-06`](../functional/functional-specification.md#rg-pers-06)). It is an array of two lists, one per weapon set, parallel to `equipped`. `mercenaryStats` has no such field.

- A list holds one `PassiveChance { kind, value, text, rolls, weapon }` per chance, in the order `criticalStrike`, `thrownCriticalStrike`, `pierce`.
- With a usable weapon in each hand, each weapon counts its own mastery and what the items give to its own hits. The list then holds, for each kind:
  - one chance per weapon that has it, when their values or their skills differ. The weapon of the right hand comes first. `weapon` names the weapon: `{ name, itemId }`;
  - a single chance without `weapon`, when both weapons have the same one. The items in its `sources` are those of the right hand.
- `weapon` is absent with a single weapon and with bare hands.
- `value` is the whole chance, in percent. `text` is the text of the game for it, in the item language.
- `rolls` holds the successive rolls, `ChanceRoll { chance, value, sources }`:
  - `chance` is the chance of this roll alone. Its `sources` are `SourceLine`s that add up to it;
  - `value` is what the roll adds to the whole chance. The values of the rolls add up to the `value` of the chance.
- `pierce` has one roll.
- A chance that no passive skill gives is not in the list. The line of the items is then in [`advanced`](#advanced). This line is that of the right hand. It also stays when only the left hand has a chance.
- Both lists are empty when the save could not be read.
- The parameters `auras`, `leftSkill1` to `rightSkill2` and the others do not change it.

Example: the reference character Picsou, a Barbarian. He holds two swords with the weapon set I and two wands with the weapon set II.

```json
"passiveChances": [
  [
    {
      "kind": "criticalStrike", "value": 35, "text": "35% Chance of Critical Strike",
      "rolls": [
        {
          "chance": 19, "value": 19,
          "sources": [
            { "kind": "skill", "name": "Blade Mastery", "itemId": null, "pieces": null, "level": 6, "value": 19 }
          ]
        },
        {
          "chance": 20, "value": 16,
          "sources": [
            { "kind": "item", "name": "Grief", "itemId": "044c2505", "pieces": null, "value": 20 }
          ]
        }
      ],
      "weapon": { "name": "Grief", "itemId": "044c2505" }
    },
    {
      "kind": "criticalStrike", "value": 19, "text": "19% Chance of Critical Strike",
      "rolls": [
        {
          "chance": 19, "value": 19,
          "sources": [
            { "kind": "skill", "name": "Blade Mastery", "itemId": null, "pieces": null, "level": 6, "value": 19 }
          ]
        }
      ],
      "weapon": { "name": "Phase Blade", "itemId": "f6382abc" }
    }
  ],
  []
]
```

Rules: [Critical strike and pierce](../functional/calculation-engine.md#critical-strike-and-pierce).

#### `passiveSkills` of `stats`

This field gives what the passive skills of the character do and no other field shows, such as the chance to dodge ([`RG-PERS-06`](../functional/functional-specification.md#rg-pers-06)). It is an array of two lists, one per weapon set, parallel to `equipped`. `mercenaryStats` has no such field.

- A list holds one `PassiveSkill { skillId, name, level, lines }` per skill that gives something.
- The chances of critical strike and of pierce are not there. They are in [`passiveChances`](#passivechances-of-stats).
- `name` and `lines` are texts of the game, in the item language. `level` is the level with the items.
- A list is empty when no skill gives anything. Both lists are empty when the save could not be read.
- The parameters `auras`, `leftSkill1` to `rightSkill2` and the others do not change it.

Example: the reference character Anjali, an Assassin. She holds no weapon with the weapon set I and two claws with the weapon set II.

```json
"passiveSkills": [
  [],
  [
    { "skillId": 263, "name": "Weapon Block", "level": 7, "lines": ["46% chance"] }
  ]
]
```

Rules: [Lines of the passive skills](../functional/calculation-engine.md#lines-of-the-passive-skills).

#### `quests`

Its quests and waypoints by act: `QuestAct { act, quests: QuestLine[], waypoints: WaypointLine[] }`, the five acts in order ([`RG-QUE-01`](../functional/functional-specification.md#rg-que-01)). Names are in the interface language. It is `[]` when its save could not be read.

| Type | Field | What it gives |
|---|---|---|
| `QuestLine` | `id` | the stable key `a<act>q<n>` |
| `QuestLine` | `name` | the name of the quest |
| `QuestLine` | `difficulties` | one `QuestStatus { state, reward }` per difficulty: Normal, Nightmare, Hell |
| `QuestStatus` | `state` | `done`, `started` or `notStarted` |
| `QuestStatus` | `reward` | `pending`, `imbue`, `socket`, `personalize`, `scroll` or null |
| `WaypointLine` | `name` | the name of the area |
| `WaypointLine` | `active` | one boolean per difficulty |

#### `skills`

`SkillTrees { trees, itemSkills, bonuses }`. Skill and tree names, items and sets are in the item language. It is `{ trees: [], itemSkills: [], bonuses: [[], []] }` when its save could not be read. See [data-model.md](data-model.md).

**`trees`**: the three trees of its class, in the game's order. `SkillTree { name, skills: SkillCell[] }`, and `SkillCell { id, name, icon, row, column, requiredLevel, requires, element, base, levels, sources }`:

- `element` is its damage element: `fire`, `cold`, `lightning`, `poison`, `magic` or null (column `EType` of `skills.txt`);
- `levels` is the level with the active items of weapon set I, then II;
- `sources` are the `SourceLine`s adding up to each level: a `base` line when `base` > 0, then items and set bonuses.

**`itemSkills`**: `ItemSkillLine { id, name, icon, element, aura, levels, sources }`.

- First the skills its items give outside its class, of a level above 0 with one of the sets.
- Then the auras its items give when equipped (`aura` true, statistic `item_aura`), even of a skill of its class. The level is the value of the statistic alone. The levels of a same aura are added up, with one source line per item.
- Sorted by id, a skill before the aura of the same skill.

**`bonuses`**: the skill bonuses of its active items, with weapon set I then II. Each is a `SkillBonus { kind, value, target, source, name, itemId, pieces }`:

| Field | What it gives |
|---|---|
| `kind` | one of `allSkills`, `classSkills`, `tree`, `elementSkills`, `skill`, `otherSkill`, `aura` |
| `value` | the levels it adds; for `aura`, its level |
| `target` | the tree or skill name |
| `source`, `name`, `itemId`, `pieces` | its source, as in a `SourceLine`; `itemId` null for a whole set |

- **`kind`.** The statistic of each kind is in [data-model.md](data-model.md#other-dtos). `elementSkills` is `item_elemskill`, Magefist's +1 to Fire Skills. `aura` is `item_aura`, an aura when equipped.
- **`target`.** For `elementSkills`, it is the text of the game without its value ("to Fire Skills"). It is null for `allSkills` and `classSkills`.

The bonuses are sorted by kind, value descending, source name, then target.

### Move of characters

`POST /characters/move` takes `{ characters: [{folder, name}], target, createTarget?, force? }` and answers `{ moved: [{ name, from, to, files }] }`.

- It is refused if D2R.exe is running, unless `force` is set.
- It is refused with 409 [`FILE_EXISTS`](#file-exists), and nothing is moved, when the target folder already holds ([`RG-ARC-02`](../functional/functional-specification.md#rg-arc-02), Backlog task TASK-50):
  - a save of the name, regardless of case: `Lydia is already in the active characters: move cancelled.`, `Lydia is already in the folder “Mules”: move cancelled.`;
  - another file of the character: `The folder “Mules” already contains lydia.key: move of Lydia cancelled.`, `The active characters folder already contains …`.

### Game modes

The application shows one game mode at a time ([`EF-MOD-01`](../functional/functional-specification.md#ef-mod-01)). A game mode is the kind of game (`expansion`, `rotw`) and softcore or hardcore.

- A Classic character save is ignored ([`RG-MOD-09`](../functional/functional-specification.md#rg-mod-09)). It is never served. A move or an addition to the buffer that names it answers 404 [`NOT_FOUND`](#not-found), as for an unknown character: `Character not found: {name}` / `Personnage introuvable : {name}`.
- No route takes the mode as a parameter. Every route that lists, searches, counts or changes something works on the mode shown.

| Where | Field | What it gives |
|---|---|---|
| `GET /status` | `gameMode: { gameKind, hardcore }` | the mode shown |
| `GET /status` | `gameModes: GameMode[]` | the modes that have at least one save, Reign of the Warlock first, softcore before hardcore |
| `GET /settings`, `PUT /settings` | `gameKind`, `hardcore` | the mode chosen, always the mode shown, even when it has no save: every route then answers empty lists ([`RG-MOD-03`](../functional/functional-specification.md#rg-mod-03)) |
| `GET /settings`, `PUT /settings` | [`gameModeLocked`](configuration.md#gamemodelocked) | the lock of the mode |
| `CharacterInfo` | `gameKind` | the kind of game of the character, `null` when its file cannot be read |
| `StashInfo` | `gameKind`, `hardcore` | the mode of the shared stash, taken from its file name |
| `FolderInfo` | `holdsOtherModes` | the folder holds characters or shared stashes of other modes |

What follows the mode shown:

- the characters, the shared stashes, the items, the search and its counts, the hidden cells and items;
- `characterCount` of a folder (`GET /folders`), and the counts of `GET /status`;
- the move buffer and the favourite lists, kept per mode (see [storage.md](storage.md));
- the view of a dated backup (the restore routes list the characters of the mode shown).

What covers every mode: the backups and the restores of files, the moves of files between folders, the homonym warning (`homonymFolders`), the fingerprint of the saves.

Refusals:

| Code | Status | When |
|---|---|---|
| <a id="different-game-mode"></a>`DIFFERENT_GAME_MODE` | 409 | the origin and the destination of an item move are not of the same game mode. The message names both modes |
| <a id="dead-hardcore-character"></a>`DEAD_HARDCORE_CHARACTER` | 409 | the origin or the destination of an item move, or the save of an item put into the buffer, is a dead hardcore character. The message names the character |
| [`FOLDER_HOLDS_OTHER_MODES`](#folder-holds-other-modes) | 409 | `DELETE /folders/{name}`: the folder is not empty on the disk, lists no character in the mode shown and holds saves of other modes. A folder that is not empty for another reason answers [`FOLDER_NOT_EMPTY`](#folder-not-empty) |

### Shared stashes

**`GET /stashes`** answers `StashInfo[]`. See `data-model.md`.

- Only the shared stashes of the saves folder itself are listed. A shared stash file in an archive folder is ignored ([`RG-MOD-07`](../functional/functional-specification.md#rg-mod-07)). A stash therefore carries no folder.
- A request naming such a stash answers like an unknown stash.

| Field | What it gives |
|---|---|
| `gold` | the total gold of the stash tabs |
| `runes`, `gems`, `materials` | quantities, stacks of the materials tab included |
| `uniques`, `sets`, `runewords` | numbers of items, hidden items excluded |

**`GET /stash?id=`** answers `StashDetail { items, hiddenCells, hiddenItems }`:

- `items`: the listed items of the stash;
- `hiddenItems` and `hiddenCells`: its hidden items of its normal tabs, with the cells they take (`location` `stash-tab-<n>`), for the layouts only;
- those of the materials tab are neither listed nor served;
- an unknown stash gives three empty lists.

### Item search

`GET /items?q=&category=&code=&quality=&scope=&owner=&ethereal=&buffered=&minSockets=&key=&sort=&page=&size=` answers an `ItemPage`.

| Parameter | Values | Meaning |
|---|---|---|
| `q` | text | the searched text, see the syntax below |
| `category` | category keys (`DescribedItem.category`) separated by commas, e.g. `helm,tors` | the categories, see [Lists of values](#lists-of-values) |
| `code` | base codes separated by commas, e.g. `cm3,cs2` | the bases, inside the categories of `category`, see [Lists of values](#lists-of-values) |
| `quality` | quality keys separated by commas, e.g. `rare,magic` | the qualities, see [Lists of values](#lists-of-values) |
| `scope` | `all` (default), `active` or `archived`; any other value: all | the owners searched: `active` those of the saves folder itself, `archived` those of the archive folders, `all` both |
| `owner` | the `ownerId` of an item, e.g. `Mules/Lydia`, compared exactly; blank or absent: all | the items of that character or shared stash |
| `ethereal` | `true`: only the ethereal items; `false` or absent: all | |
| `buffered` | `true`: only the items of the move buffer (see [Move buffer](#move-buffer)); `false` or absent: all | |
| `minSockets` | integer; 0 or below filters nothing | the least number of sockets |
| `key` | the `key` of a row, e.g. `unique:248`; blank or absent: all | only the copies of that row, see [One row by its key](#one-row-by-its-key) |
| `sort` | `name` (default), `owner`, `quality` or `level` | the order of the rows, see [Order of the rows](#order-of-the-rows) |
| `page` | integer from 0, 0 by default | refused out of range, see [Page and size out of range](#page-and-size-out-of-range) |
| `size` | integer from 1 to 1000, 100 by default | refused out of range |

In the example of `category`, `helm` stands for the helms and `tors` for the body armours. In the example of `code`, `cm3` is the Grand Charm and `cs2` the Crafted Sunder Charm (column `code` of `misc.txt`).

**Syntax of `q`.** The search ignores accents and capitals. It reads the ligatures `œ` and `æ` as `oe` and `ae`. It reads the curly apostrophe `’` as the straight one `'`. Any Unicode whitespace separates the terms, no-break spaces included. The terms are trimmed of it.

The search looks into these texts:

| Part | Texts searched |
|---|---|
| the item | the name, the base, the code of the base, the category, the quality |
| its lines | the properties, the set bonuses |
| an ethereal item | the words "ethereal" and "éthéré", whatever the item language |
| an item with sockets | the number of sockets before each [word of the sockets](../functional/business-rules.md#sockets-in-the-searched-text), whatever the item language |
| each socketed item | the same texts as in the rows above |
| the owner | its name, the location of the item, the class of the character |
| an archived owner | its archive folder |

| Example | Meaning |
|---|---|
| `harlequin` | a word starts with "harlequin" |
| `fire resist` | both terms (AND) |
| `ber\|jah` | either one (OR), no spaces around `\|` |
| `ring -magic` | excludes "magic" |
| `"faster run/walk"` | exact phrase |
| `2 sockets` | exactly 2 sockets |

A number followed by a word of the sockets is one phrase. The words and the rule are in [Sockets in the searched text](../functional/business-rules.md#sockets-in-the-searched-text).

**Rows of the results.** The copies of the same unique, set item or runeword make one row (`ItemGroup`). Its `key`:

| Item | `key` |
|---|---|
| a unique | `unique:<id>` |
| a set item | `set:<setItemId>` |
| a runeword | `runeword:<normalized name>:<category key>` |
| any other item | `item:<id>` |

A runeword made in a weapon, `runeword:phoenix:weap`, and the same one made in a shield, `runeword:phoenix:shld`, are two rows ([`RG-OBJ-06`](../functional/functional-specification.md#rg-obj-06)).

The field `catalogueKey` links the row to the [search of the catalogue](#search-of-the-catalogue). It holds the `key` that `GET /catalogue` gives to the entry of the row:

| Item | `key` | `catalogueKey` |
|---|---|---|
| a unique | `unique:248` | `unique:248` |
| a set item | `set:92` | `set:92` |
| the runeword Spirit in a sword, with the items in French | `runeword:esprit:weap` | `runeword:spirit` |
| a rune | `item:<id>` | `rune:r31` |
| a magic item, a rare item, a plain base, a gem | `item:<id>` | `null` |

- The item language does not change `catalogueKey`.
- All the rows of one runeword have the same `catalogueKey`.
- `catalogueKey` is `null` for a unique or a set item that the catalogue of the kind of game shown does not hold. Example: `unique:401`, a sunder charm of the Expansion, in Reign of the Warlock.

#### Lists of values

`category`, `code` and `quality` each take one value or several, separated by commas.

- An item matches a list when it has one of the values of the list.
- An item must match the three lists. `quality=rare,magic&category=helm,tors` keeps the rare and magic helms and body armours.
- The category keys are in the table of the field `category` of [data-model.md](data-model.md).
- The quality keys are `unique`, `set`, `runeword`, `rare`, `crafted`, `magic`, `tempered`, `superior`, `normal`, `inferior` and `unknown`.
- A runeword has the quality `runeword`, whatever the quality of its base.

| List | Example | Effect |
|---|---|---|
| absent or blank | `quality=` | every value |
| empty values | `rare,,magic` or `rare,` | the empty values are ignored |
| only empty values | `,` | every value |
| a value given twice | `rare,rare` | the same as once |
| an unknown value | `rare,nope` | the unknown value keeps no item, without error |
| a space around a value | `rare, magic` | the space is part of the value, which is then unknown |

The lists change the facets as follows:

| Facet | Items counted |
|---|---|
| `categories` | those that match `quality`, whatever `category` and `code` |
| `qualities` | those that match `category`, whatever `quality` and `code` |
| `codes` | those that match `category` and `quality`, whatever `code` |
| `owners` | those that match the three lists |

Without a category, `codes` is empty. The other filters apply to every facet.

#### Order of the rows

| `sort` | Order |
|---|---|
| `name` | by name |
| `owner` | by name of the owner, then by name |
| `quality` | by quality, then by name |
| `level` | by required level, the highest first, then by name |

- Any other value of `sort` sorts by name.
- The names are compared without accents nor capitals.
- The order of the qualities is: unique, set, runeword, rare, crafted, magic, tempered, superior, normal, inferior, then unknown.
- An item without a required level counts as level 0.
- A row with several copies takes the place of its first copy in the order of `sort`.

**Order of the copies in a row.** `sort` does not change this order. The copies are sorted:

1. active owners first, then archived owners;
2. by name of the owner, compared without accents nor capitals;
3. by the text of the place (`locationLabel`).

#### One row by its key

`GET /items?key=<key>` answers the row whose `ItemGroup.key` is `<key>`. The row holds all its copies, in the [order of the copies](#order-of-the-rows).

- The server compares the key exactly. Capitals, accents and spaces count.
- The answer stays an `ItemPage`, with one row at most.
- An unknown key gives an empty page, not an error.
- The other filters still apply. With `q`, only the copies that match the text stay.
- The facets count the copies of the row only.
- While the setting [`showMiscItems`](configuration.md#showmiscitems) is false, the key of a hidden item finds nothing ([`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01)).
- The key of a runeword holds its name in the item language. A key kept from another item language may find nothing.
- The client percent-encodes the key in the address, like any parameter. It sends the `#` of `item:/Lydia#3be56f6e` as `%23`.

#### Identifiers found by a text

`GET /items/ids?q=` answers an array of strings. Each string is the `ItemRecord.id` of an item that `GET /items?q=` finds for the same text. The interface uses it to filter a list it already shows.

- `q` follows the syntax of the [item search](#item-search). The texts searched are the same.
- The answer holds every copy, not one identifier per row.
- The identifiers are in the order of the scan.
- There is no page. `q` is the only parameter: any other one is ignored.
- An absent, empty or blank `q` gives the identifiers of all the items.
- A text that finds nothing gives `[]`.
- While the setting [`showMiscItems`](configuration.md#showmiscitems) is false, the hidden items are not in the answer ([`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01)).
- The route only reads. It answers while the game runs.

### Copies of a runeword

`GET /runeword?name=&category=` answers a `RunewordInfo`: the copies of the runeword `name` made in a base of the category `category` ([`EF-OBJ-06`](../functional/functional-specification.md#ef-obj-06), [`RG-OBJ-06`](../functional/functional-specification.md#rg-obj-06)).

| Parameter | Values | Meaning |
|---|---|---|
| `name` | text, required | the name of the runeword in the item language (`DescribedItem.name`), compared without accents nor capitals |
| `category` | category key, required: `weap`, `tors`, `helm` or `shld` (`DescribedItem.category`) | the category of the base of the copies |

| Case | Status | Code | Message (en / fr) |
|---|---|---|---|
| `name` or `category` absent | 400 | [`MISSING_PARAMETER`](#missing-parameter) | `Missing parameter: category` / `Paramètre manquant : category` |
| no copy of that name in a base of that category | 404 | [`NOT_FOUND`](#not-found) | `Runeword not found: Spirit (weap)` / `Mot runique introuvable : Spirit (weap)` |

The copies are sorted like those of `/unique`: active owners first, then by owner name. The sort ignores accents and capitals. It reads a ligature as its two letters. `name` and `categoryLabel` are those of the first copy found.

### Spare copies

`GET /spare` compares the copies of each unique item, set item and runeword of the last scan ([`RG-OBJ-08`](../functional/functional-specification.md#rg-obj-08)). It takes no parameter. Type: [`SpareItems`](data-model.md#spare-copies-of-an-item). Rule: [Spare copies](../functional/business-rules.md#spare-copies).

```
{
  "better": [ { "worn": ItemRecord, "stored": ItemRecord } ],
  "spare": [ { "copy": ItemRecord, "kept": ItemRecord, "cells": 4 } ],
  "cells": 4
}
```

The copies compared:

- The copies are those of the game mode shown, in every folder. The fields `folder` and `archived` of an `ItemRecord` tell where the copy lies.
- Two records with the same game identifier and the same `contentHash` are one item. Only one of them is compared: the active one first, then the one in use, then the first one of the scan. So an item is never spare because of its own archived copy.
- The setting [`muleRegex`](configuration.md#muleregex) tells which characters are mules. What a mule or its mercenary wears is stored, like the charms of its inventory. So it is never a `worn` of `better`.

The answer:

- Both lists follow the names in the item language ([`itemLanguage`](configuration.md#itemlanguage)), then the order of the scan.
- A `stored` of `better` is never a `copy` of `spare`. It can be the `kept` of a spare copy.
- The `cells` of a spare copy are those it takes in a grid. They are 0 when a mule or its mercenary wears it: its `location` is then `equipped` or `mercenary`.
- No text explains a comparison. The client compares `item.rolls` and `item.defense` of the two records. It leaves out the rolls whose `place` is `sockets`, which come from the content of the sockets.
- With no save, the answer is `{ "better": [], "spare": [], "cells": 0 }`.

The route writes nothing. The application serves it while the game runs.

### Restore from a backup

The dated backups are the folders `<backup folder>/YYYYMMDD-<mode>` of the game mode shown, whose date is valid ([`EF-COP-01`](../functional/functional-specification.md#ef-cop-01), [`RG-MOD-10`](../functional/functional-specification.md#rg-mod-10)). `<mode>` is `ROTW`, `ROTW-HC`, `EXPANSION` or `EXPANSION-HC`.

- The mode is the mode shown by the saves, not the mode chosen in the settings.
- A folder of another mode, or without a mode in its name (`YYYYMMDD`), is not a backup for these routes. A request that names it answers 404 [`NOT_FOUND`](#not-found), "No backup of the day {day}".
- A backup is read in the mode shown only. A backup without any character of that mode lists none, except those that cannot be read.

- Each is read through its own snapshot, never the library of the saves. `d2r-app` `BackupSnapshots` builds and keeps these snapshots of the backups.
- They are read in the languages and with the miscellaneous items of the settings.

**`GET /backup/copies`** gives `BackupCopy { day, date, characterCount }`, newest first. `day` is the name of the folder (`20261216-ROTW`), passed as it is to the other routes. `date` is its date.

- It is `[]` when the backup folder does not exist.
- A dated folder that cannot be read counts 0 characters.

**`POST /backup/copies/{day}/restore`** takes `{ folder?, name }`. An empty or absent `folder` is the top of the backup. It copies all the files of the character from the backup. The backup is never modified:

1. Everything is checked before the first write. The restore is refused with 409 [`DIFFERENT_GAME_MODE`](#different-game-mode) when the save of the character in the backup is not of the mode shown, or cannot be read.
2. A character of that name in the saves (active or archived) is replaced in its folder. Its files are first moved into `<data folder>\set-aside\YYYYMMDD\<Name>-HHMMSS\`, at the date and local time of the restore (see [storage.md](storage.md#versions-set-aside-by-a-restore)).
3. Without one, the character goes to the folder it had in the backup, created if missing.
4. A failure midway puts everything back.
5. The next scan sees the restored character.

The rules of the restore ([`RG-RST-01`](../functional/functional-specification.md#rg-rst-01) to [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07)): [Restore from a backup](../functional/business-rules.md#restore-from-a-backup).

The response is `RestoreResult { name, folder, replaced, setAside, files }`. `setAside` is the full path of the set-aside folder (`C:\Users\player\.d2r-save-manager\set-aside\20261216\Lydia-143012`), null when nothing was replaced.

`d2r-server` `tests/restore.rs` checks the whole restore end to end on real files: a real backup run, the restore, the set-aside folder, the next scan and the next backup run, a missing character, a refusal for two homonyms.

**`DELETE /backup/copies/{day}`** sends the folder of the backup `day` to the Windows Recycle Bin ([`EF-RST-04`](../functional/functional-specification.md#ef-rst-04), [`RG-RST-08`](../functional/functional-specification.md#rg-rst-08)). The user can put it back from there. `day` is checked like in the other routes: only a dated backup that `GET /backup/copies` lists can be deleted. It answers **204** without a body. Refused cases, beyond those of the table below:

| Status | Code | When | Message |
|---|---|---|---|
| 409 | [`BACKUP_RUNNING`](#backup-running) | a backup runs: wait for its end | `A backup is running: wait for its end before deleting a backup.` |
| 409 | [`BACKUP_DELETION_RUNNING`](#backup-deletion-running) | another backup is being deleted: wait for its end | `A backup deletion is running: wait for its end before deleting a backup.` |
| 409 | [`DATA_IMPORT_RUNNING`](#data-import-running) | an import of the data writes: wait for its end | `An import of the data is running: wait for its end before deleting a backup.` |
| 409 | [`COLLECTION_RESTORE_RUNNING`](#collection-restore-running) | a collection is being restored: wait for its end | `A restore of the collection is running: wait for its end before deleting a backup.` |
| 500 | [`IO_ERROR`](#io-error) | the Recycle Bin refused the folder | `The backup {day} could not be sent to the Recycle Bin: {reason}` |

Errors of these routes. They have no code of their own, except the four refusals of the deletion while something else runs:

| Status | Code | When | Message | Requirement |
|---|---|---|---|---|
| 400 | [`BAD_REQUEST`](#bad-request) | no backup folder set | `No backup folder configured` | |
| 400 | [`BAD_REQUEST`](#bad-request) | an invalid folder name | | [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07) |
| 400 | [`MISSING_PARAMETER`](#missing-parameter) | without `name` (query of `/character`, body of `/restore`) | | |
| 400 | [`MALFORMED_BODY`](#malformed-body) | a refused body | | |
| 404 | [`NOT_FOUND`](#not-found) | an unknown day, or one that is not a valid date | `No backup of the day 20261301` / `Aucun backup du jour 20261301` | [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07) |
| 404 | [`NOT_FOUND`](#not-found) | a character missing from that place of the backup | `No save of Nope at this place of the backup of the day 20260101` | [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07) |
| 404 | [`NOT_FOUND`](#not-found) | the saves folder | | |
| 409 | [`GAME_RUNNING`](#game-running) | D2R.exe runs. The restore cannot be forced | | [`RG-RST-01`](../functional/functional-specification.md#rg-rst-01) |
| 409 | [`FILE_EXISTS`](#file-exists) | several characters of that name in the saves | `Several characters are named Lydia (Active characters, Archive): keep only one before restoring.` | [`RG-RST-03`](../functional/functional-specification.md#rg-rst-03) |
| 409 | [`FILE_EXISTS`](#file-exists) | the set-aside folder already exists | | [`RG-RST-04`](../functional/functional-specification.md#rg-rst-04) |
| 409 | [`FILE_EXISTS`](#file-exists) | the target folder already holds a file of the character that is not one of the current character set aside | | [`RG-RST-06`](../functional/functional-specification.md#rg-rst-06) |
| 500 | [`IO_ERROR`](#io-error) | a write failed midway | `Restore interrupted (…), files put back` | [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07) |
| 500 | [`IO_ERROR`](#io-error) | the undo could not finish | `Restore interrupted: …. Some files could not be put back; the previous version of the character is kept in <folder>.` | [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07) |
| 500 | [`IO_ERROR`](#io-error) | the safety copy differs from its original | `The safety copy <file> differs from its original: restore cancelled, nothing was changed.` | [`RG-RST-07`](../functional/functional-specification.md#rg-rst-07) |

### Opening a backup folder

Two routes open a folder of the backups in the Explorer of Windows ([`EF-RST-03`](../functional/functional-specification.md#ef-rst-03)). Both answer **204** without a body once the opening is asked, without waiting for the window.

| Route | Folder opened |
|---|---|
| `POST /backup/open-folder` | the backup folder of the settings (`dir` of `BackupOverview`) |
| `POST /backup/copies/{day}/open-folder` | the dated backup `day` of the game mode shown |

- A folder is never created: the route checks that it exists before opening it.
- `day` is checked like by the other routes of [Restore from a backup](#restore-from-a-backup): only a backup that `GET /backup/copies` lists is opened. A path sent by the client is never opened.
- The opening goes through the port `FolderOpener` of `d2r-app`, the one of `POST /logs/open-folder` (see [Logs](#logs)). A program that cannot be launched is logged as a warning, and the answer is still 204.

Errors of these routes:

| Status | Code | When | Message |
|---|---|---|---|
| 400 | [`BAD_REQUEST`](#bad-request) | no backup folder set (both routes) | `No backup folder configured` / `Aucun dossier de backup n'est configuré` |
| 404 | [`NOT_FOUND`](#not-found) | the backup folder does not exist on the disk (`/backup/open-folder`) | `Backup folder not found: <folder>` / `Dossier de backup introuvable : <folder>` |
| 404 | [`NOT_FOUND`](#not-found) | a day that is not a backup listed for the game mode shown: unknown, not a valid date, of another mode, without a mode, or any other name (`/backup/copies/{day}/open-folder`) | `No backup of the day {day}` / `Aucun backup du jour {day}` |

### Inventory export

`GET /api/items/export?format=csv|json|xlsx` sends every indexed item of the current snapshot, sorted into sheets.

- Archived characters are included, whatever the search.
- There is one sheet per type, and a sheet with no items is left out.
- The hidden miscellaneous items are not exported while [`showMiscItems`](configuration.md#showmiscitems) hides them.
- Potions and throwing potions are never exported ([`RG-EXP-01`](../functional/functional-specification.md#rg-exp-01)).
- The sheets and the column headers are labelled in the interface language, the item texts in the item language.

The answer (200) is a download:

| `format` | `Content-Type` | Body |
|---|---|---|
| `csv` | `application/zip` | a zip holding one CSV file `<label of the sheet>.csv` per sheet (RFC 4180, `,`, `\r\n`, UTF-8 with a BOM) |
| `json` | `application/json` | `ExportSheet[]`, serialised like the other answers (see [data-model.md](data-model.md)) |
| `xlsx` | `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet` | an Excel workbook, one tab per sheet named after its label |

Each answer carries `Content-Disposition: attachment; filename="<name>"`. The name is in the interface language, in ASCII only, and dated of the local day of the export: `d2r-inventory-2026-12-11.zip` / `.json` / `.xlsx` in English, `d2r-inventaire-2026-12-11.xlsx` in French.

Errors, in the single format:

| Case | Status | Code | Message |
|---|---|---|---|
| `format` absent | 400 | [`MISSING_PARAMETER`](#missing-parameter) | `Missing parameter: format` |
| an unknown value, compared as is (`CSV` and an empty `format=` are refused), refused before any scan | 400 | [`BAD_REQUEST`](#bad-request) | `Invalid value of format: 'pdf' (csv, json or xlsx expected)` / `Valeur invalide pour format : « pdf » (csv, json ou xlsx attendu)` |
| a file that cannot be written, logged like the other input / output errors | 500 | [`IO_ERROR`](#io-error) | `Cannot write the export file: {reason}` / `Écriture du fichier d'export impossible : {reason}` |
| another method than GET | 405 | [`METHOD_NOT_ALLOWED`](#method-not-allowed) | header `Allow: GET,HEAD` |

Tests:

- the golden files record the JSON export and the two refusals of `format`, in English and in French;
- the zip and the workbook are binary and named after the day. The router tests check them (`d2r-http` `router/export`, with fake writers: exact bytes and headers);
- `d2r-server` `tests/inventory_export.rs` runs the real writers on the reference saves: the zip and the workbook are read back, their files and tabs named after the sheets of the JSON export.

### Export of the data

`GET /api/data/export` sends the zip of the data of the data folder: the settings, the collections, the favourite lists, the histories and the log of the overlay ([`EF-DON-01`](../functional/functional-specification.md#ef-don-01)). Content of the zip and its manifest: [storage.md](storage.md#export-of-the-data). Rules: [business-rules.md](../functional/business-rules.md#export-and-import-of-the-data).

- Nothing is written: the files are read as they are on the disk.
- A log of the overlay that cannot be read is left out of the zip. The answer is still 200. Only the log of the application says it.
- The answer (200) is a download: `Content-Type: application/zip`, `Content-Disposition: attachment; filename="d2r-save-manager-data-YYYYMMDD-HHMMSS.zip"`.
- The file name is dated by the local time of the export. It is the same in every language.

Errors, in the single format:

| Case | Status | Code | Message (en / fr) |
|---|---|---|---|
| a file of the data folder, or the folder of the favourite lists of a mode, that cannot be read (held by another program, refused). A log of the overlay is excepted | 500 | [`DATA_EXPORT_FAILED`](#data-export-failed) | `The data could not be exported: the file {path} could not be read.` / `Les données n'ont pas pu être exportées : le fichier {path} n'a pas pu être lu.`, `{path}` being its path in the data folder (`history/scans.json`) |
| another method than GET | 405 | [`METHOD_NOT_ALLOWED`](#method-not-allowed) | header `Allow: GET,HEAD` |

The reason of the failed read is logged by the use case (see [configuration.md](configuration.md#what-the-logs-record)), not in the message.

Tests:

- the zip is binary and dated by the time of the export, so no golden file records it. `contract_golden.rs` leaves this operation out of the operations to exercise (`FILE_ONLY`);
- the router tests (`d2r-http` `router/data`) check the headers, the bytes and the refusal against the contract, with a fake application;
- `d2r-infra` `data_folder` checks the files read and the zip written on a temporary data folder;
- `d2r-server` `tests/data_zip.rs` reads back the zip of the assembled application.

### Import of the data

`POST /api/data/import/inspect` and `POST /api/data/import` take the zip of an export as their body ([`EF-DON-02`](../functional/functional-specification.md#ef-don-02)). What the import replaces: [storage.md](storage.md#import-of-the-data). Rules: [business-rules.md](../functional/business-rules.md#export-and-import-of-the-data).

The body:

- is the zip itself, `Content-Type: application/zip` (case and parameters ignored);
- may reach 64 MB, 67,108,864 bytes, a limit of these two routes only (the other bodies: 2 MB).

`import` takes one query parameter, `dated`. It gives the choice of the user when the zip holds another dated collection than the one in progress:

| `dated` | Choice |
|---|---|
| absent or empty | none: such a zip is refused (409 [`DATED_COLLECTION_CHOICE_REQUIRED`](#dated-collection-choice-required)) |
| `keep` | the dated collection in progress is kept |
| `replace` | the dated collection of the zip replaces it, set aside first |
| any other value | refused (400 [`BAD_REQUEST`](#bad-request)), nothing written |

- The same choice applies to every mode in that case.
- It is read only in that conflict.
- The body is checked first. A request without a zip answers [`MALFORMED_BODY`](#malformed-body), whatever `dated` is.
- `inspect` ignores `dated`.

The two routes check the zip whole first, the same way, before anything is written:

1. the zip:
   - can be read;
   - holds 10,000 entries at most;
   - makes 256 MiB at most once inflated (268,435,456 bytes). The sizes the entries declare are checked first. Then each entry is read through a reader bounded by what is left, since a declared size may lie or be missing;
   - has `manifest.json` as its first entry;
2. the manifest is the one of an export (`format` `d2r-save-manager-data`) of version 1;
3. each other entry is a file an export holds, at its path:
   - `settings.json`;
   - `collection/<mode>.json`, `collection/<mode>-dated.json`, `collection/<mode>-trophies.json`;
   - `favourites/<mode>/<list>.json`, with a list name Windows accepts;
   - `history/scans.json`, `history/backups.json`;
   - `logs/d2r-overlay.log`, `logs/d2r-overlay.<number>.log`.

   A folder entry, an absolute path, `..`, a backslash or an entry twice is refused;
4. each file is read by the reader of its kind, the one the application reads it with. A newer version of its format is refused. The logs of the overlay are an exception: they have no reader. This step skips them, and `import` never writes them.

`inspect` then answers `DataImportInspection` (fields: [data-model.md](data-model.md#import-of-the-data)) and writes nothing. Its `datedCollections` has one entry per mode, in this order:

1. first, one entry per mode whose dated collection the zip holds, in the order of the zip;
2. then, one entry per mode where the zip holds trophies but no dated collection, and one of these trophies ends the dated collection in progress. The entry then has `startedAt` null and `currentWonAsTrophy` true.

Its `trophies` has one entry per mode whose trophies the zip holds, in the order of the zip:

- `trophies` is the number of trophies of the zip for that mode.
- `trophiesAdded` is the number of these trophies that the import adds. A trophy is left out when the mode already has a trophy with its start date.
- When the trophies of the data folder cannot be read, they count as none. All the trophies of the zip then count as added. The import itself is refused in that case.

A mode whose trophies end no dated collection has an entry in `trophies` and none in `datedCollections`. The API answers these entries even while the setting [`datedCollections`](configuration.md#datedcollections) is off.

`import` writes the files and answers `DataImportResult`:

1. The import is refused at once while another import runs. It is then refused while one of these runs: a backup of the saves, the deletion of a backup, or a restore of the collection.
2. Each file is written over the one of the data folder, in the order of the zip, through a temporary file renamed over it. The first failure stops the import.
   - The logs of the overlay are never written.
   - The trophies of a mode are not replaced: those of the zip are added to those of the mode, one per start date.
   - The trophies of the mode are read before anything is written. When they cannot be read, the import stops before its first write.
   - Each dated collection of the zip follows the rules of the restore of a backup of the collection (see [Collection](#collection)). When another dated collection is in progress and no choice is sent, the import is refused before any write (409 [`DATED_COLLECTION_CHOICE_REQUIRED`](#dated-collection-choice-required)). A dated collection put back is written. A dated collection kept or already a trophy is not written.
   - A trophy of the zip may have the start date of the dated collection in progress. This trophy ends the dated collection in progress, without a choice, as at a restore. This holds even when the zip holds no dated collection of that mode.
   - A dated collection in progress that is replaced or ended is first copied to `set-aside/`, before the first write. When its name is taken, the file gets `-2`, `-3`… before `.json`. The numbers stop at `-100`: past it, the copy fails. When the copy fails, nothing is written (500 [`DATA_IMPORT_WRITE_FAILED`](#data-import-write-failed)).
   - A dated collection ended is deleted after every file is written, unless the one of the zip is written in its place. When the deletion fails, the import stops (500 [`DATA_IMPORT_WRITE_FAILED`](#data-import-write-failed), reason `the dated collection in progress cannot be deleted: …`).
   - `datedCollections` of the answer first has one line per dated collection of the zip. Each line gives its mode, its outcome (`dated`), the path where the dated collection in progress was set aside (`setAside`) and `wonAsTrophy`.
   - `wonAsTrophy` is `true` when a trophy of the zip has the start date of the dated collection in progress. That one was already won, so the import ended it.
   - `datedCollections` then has a line with `dated: "none"` in one more case: a trophy of the zip ended the dated collection in progress of a mode, and the zip holds no dated collection of that mode.
   - `trophies` of the answer has one line per mode whose trophies the zip holds, in the order of the zip. Its `trophiesAdded` is the number of trophies of the zip added to those of the mode. It is 0 when none was new.
3. The application reads again the settings, the histories, the collections the zip held and the dated collections it wrote or deleted, even after a failure.
4. The saves are scanned (trigger `CHANGE`), even after a failure. The scan completes the imported collections at once with what the saves hold. The answer comes after the scan.

Errors, in the single format:

| Case | Status | Code | Message (en / fr) |
|---|---|---|---|
| no zip (empty body) | 400 | [`MALFORMED_BODY`](#malformed-body) | `Missing zip body` / `Corps zip absent` |
| a body without Content-Type or of another type | 415 | [`UNSUPPORTED_MEDIA_TYPE`](#unsupported-media-type) | `Unsupported content type: the body must be a zip (application/zip)` / `Type de contenu non pris en charge : le corps doit être un zip (application/zip)`, header `Accept: application/zip` |
| a body larger than 64 MB | 413 | [`PAYLOAD_TOO_LARGE`](#payload-too-large) | `Request body too large (limit: 64 MB)` / `Corps de requête trop volumineux (limite : 64 Mo)` |
| `import`: `dated` neither `keep` nor `replace` | 400 | [`BAD_REQUEST`](#bad-request) | `Invalid value of dated: 'both' (keep or replace expected)` / `Valeur invalide pour dated : « both » (keep ou replace attendu)` |
| not an export (steps 1 to 3) | 400 | [`DATA_IMPORT_NOT_AN_EXPORT`](#data-import-not-an-export) | `This file is not an export of the data of D2R Save Manager ({reason}).` / `Ce fichier n'est pas un export des données de D2R Save Manager ({reason}).` |
| a file refused by its reader (step 4) | 400 | [`DATA_IMPORT_UNREADABLE_FILE`](#data-import-unreadable-file) | `The data were not imported: the file {path} of the export cannot be read ({reason}). Nothing was written.` / `Les données n'ont pas été importées : le fichier {path} de l'export ne peut pas être lu ({reason}). Rien n'a été écrit.` |
| `import` while another import runs | 409 | [`DATA_IMPORT_RUNNING`](#data-import-running) | `An import of the data is already running.` / `Un import des données est déjà en cours.` |
| `import` while a backup of the saves runs | 409 | [`BACKUP_RUNNING`](#backup-running) | `A backup is running: wait for its end before importing the data.` / `Un backup est en cours : attendez sa fin avant d'importer les données.` |
| `import` while a backup is deleted | 409 | [`BACKUP_DELETION_RUNNING`](#backup-deletion-running) | `A backup deletion is running: wait for its end before importing the data.` / `Une suppression de backup est en cours : attendez sa fin avant d'importer les données.` |
| `import` while a collection is restored | 409 | [`COLLECTION_RESTORE_RUNNING`](#collection-restore-running) | `A restore of the collection is running: wait for its end before importing the data.` / `Une restauration de la collection est en cours : attendez sa fin avant d'importer les données.` |
| `import`: the zip holds another dated collection than the one in progress | 409 | [`DATED_COLLECTION_CHOICE_REQUIRED`](#dated-collection-choice-required) | `The zip holds another dated collection than the one in progress: choose which one to keep. Nothing was written.` / `Le zip contient une autre collection datée que celle en cours : choisissez celle à garder. Rien n'a été écrit.` |
| `import`: a file that cannot be written, or one of the three other failures below | 500 | [`DATA_IMPORT_WRITE_FAILED`](#data-import-write-failed) | `The import of the data stopped: the file {path} could not be written ({reason}). Files written before it: {written}.` / `L'import des données s'est arrêté : le fichier {path} n'a pas pu être écrit ({reason}). Fichiers écrits avant lui : {written}.`; when one file was written before it: `… File written before it: {written}.` / `… Fichier écrit avant lui : {written}.`; when it was the first: `The import of the data failed: the file {path} could not be written ({reason}). No file was written.` / `L'import des données a échoué : le fichier {path} n'a pas pu être écrit ({reason}). Aucun fichier n'a été écrit.` |

`{reason}` is an English text of the reader or of the disk (`invalid Zip archive`, `unsupported version 2`, `the zip holds no manifest.json`, `collection/ is no file of the data folder`, `the zip holds more than 10000 entries`, `the zip inflates to more than 268435456 bytes`). `{path}` is the path of the file in the zip and in the data folder.

[`DATA_IMPORT_WRITE_FAILED`](#data-import-write-failed) also covers three other failures. Each has its own `{reason}`:

| Failure | `{reason}` |
|---|---|
| the trophies of the data folder cannot be read | `the trophies in place cannot be read: …` |
| a dated collection cannot be set aside | `the dated collection in progress cannot be set aside in …` |
| a dated collection already won cannot be deleted | `the dated collection in progress cannot be deleted: …` |

Tests:

- the golden files `error-data-import-inspect-missing-zip` and `error-data-import-missing-zip` send each route without a body ([`MALFORMED_BODY`](#malformed-body)), because a golden exchange sends JSON only;
- the router tests (`d2r-http` `router/data`) check the zip passed on, its own limit, the choice `dated` passed on or refused, the refusals of the body and of the application, against the contract, with a fake application;
- `d2r-app` `data::data_import` checks the use case with a fake data folder;
- the facade tests (`facade/tests/data_commands.rs`) check the locks and what is read again;
- `d2r-infra` `data_folder` checks, on a temporary data folder: the zip read and its bounds (with small bounds, a zip written as a stream included), the manifest, the check of each kind and the write;
- `d2r-server` `tests/data_zip.rs` imports the export of one data folder into another.

### Item move

- Rules: [business-rules.md](../functional/business-rules.md#item-move) "Item move".
- Requirements: [`EF-DEP-01`](../functional/functional-specification.md#ef-dep-01) to [`EF-DEP-07`](../functional/functional-specification.md#ef-dep-07) and [`RG-DEP-01`](../functional/functional-specification.md#rg-dep-01) to [`RG-DEP-19`](../functional/functional-specification.md#rg-dep-19) of the [functional specification](../functional/functional-specification.md#414-item-move).
- Decisions: the Backlog task TASK-8.

`POST /items/move/preview` and `POST /items/move` move **one** item:

- from a character (inventory, personal stash, cube, equipment, mercenary) or from a normal tab of a shared stash;
- to one of these places.

#### Body

| Field | Meaning |
|---|---|
| `itemId` | `ItemRecord.id`, see below. The server finds the item through the last scan. An id that names no item is [`NOT_FOUND`](#not-found) |
| `destination` | `{ owner, place, slot?, cell? }`, see below |
| `contentHash` | `POST /items/move` only: the `ItemRecord.contentHash` of the item as last seen. The move is refused ([`ITEM_CHANGED`](#item-changed), nothing written) if the item no longer has it |

The forms of `itemId` (Backlog task TASK-49):

| Form | When |
|---|---|
| 8 lower-case hexadecimal digits (`1a2b3c4d`) | the game identifier of the item, the same wherever the item lies |
| `<ownerId>#<8 hex digits>` | several saves hold this identifier (duplicated item) |
| `<ownerId>#<n>`, `n` being the order number of the item in its file | a compact item (no game identifier), and each copy of an identifier held twice by the same save |

The order number `n` is recomputed after each write.

The fields of `destination`:

| Field | Values |
|---|---|
| `owner` | an id of `CharacterInfo` / `StashInfo` |
| `place` | `inventory`, `stash`, `cube`, `equipped`, `mercenary` (character) or `stash-tab-<n>` (shared stash) |
| `slot` | 1 to 12; required for `equipped` / `mercenary`, refused elsewhere |
| `cell` | `{ x, y }`, optional: the top left cell. Without it, the first free cell. Refused for the equipment |

#### Answer

Both routes answer a `MovePreview`: `location`, `locationLabel`, `x`, `y` of arrival, `contentHash`, `warnings`. The warnings never block the move:

- they come in the order class, level, strength, dexterity of the character;
- the level is compared with the complete required level of the item;
- for the mercenary, they come in the order level, strength, dexterity, with their own texts (`Requires level 62; the mercenary is level 1.`). The level is compared with its own level, computed from its experience;
- strength and dexterity are compared with the effective values of the wearer: its base values raised by its active items, the moved item left out ([`RG-DEP-08`](../functional/functional-specification.md#rg-dep-08)). For a hand of a character, these items are those of the weapon set of this hand. For another slot, they are those of the set in hand at the last save;
- `actual` is the effective value and `base` the value without the items (`null` for the class and the level);
- the text gives both: `Requires 100 strength; the character has 96 (base 82).`, `… the mercenary has …`;
- there is none for a mercenary whose experience is unknown.

#### Errors

| Status | Code | When | Requirement |
|---|---|---|---|
| 400 | [`MISSING_PARAMETER`](#missing-parameter) | a missing field of the body, named by its JSON path (`Missing parameter: destination.place`) | |
| 400 | [`BAD_REQUEST`](#bad-request) | an invalid `place` | |
| 400 | [`BAD_REQUEST`](#bad-request) | a `slot` or a `cell` where it does not apply | |
| 400 | [`BAD_REQUEST`](#bad-request) | a `place` the destination save does not have: a `stash-tab-<n>` for a character, a grid or a slot for a shared stash | |
| 404 | [`NOT_FOUND`](#not-found) | an unknown item, character or stash; a tab the shared stash does not have (`stash-tab-0`, or a number beyond its normal tabs: `The shared stash has no tab 0.`); an archive folder that does not exist | [`RG-DEP-04`](../functional/functional-specification.md#rg-dep-04), [`RG-DEP-16`](../functional/functional-specification.md#rg-dep-16) |
| 409 | [`GAME_RUNNING`](#game-running) | D2R is running. The move cannot be forced | [`RG-DEP-10`](../functional/functional-specification.md#rg-dep-10) |
| 409 | refusals of the move | see the table below | |
| 500 | [`MOVE_FAILED`](#move-failed) | a write that fails, the files being left as they were | [`RG-DEP-13`](../functional/functional-specification.md#rg-dep-13) |
| 500 | [`IO_ERROR`](#io-error) | another input / output error, or an archive folder that exists but cannot be listed | [`RG-DEP-13`](../functional/functional-specification.md#rg-dep-13) |

Each 500 writes **one** log line (`Item move failed: <error and its causes>`). A refusal writes none.

Refusals of the move (409):

| Code | When | Requirement |
|---|---|---|
| <a id="save-unreadable"></a>`SAVE_UNREADABLE` | a file not read entirely | [`RG-DEP-16`](../functional/functional-specification.md#rg-dep-16) |
| <a id="source-not-allowed"></a>`SOURCE_NOT_ALLOWED` | an item of the belt, of the cursor, on the ground or stored elsewhere, of a corpse, the item of the iron golem, a stack of the materials tab. The chronicle holds no item | [`RG-DEP-03`](../functional/functional-specification.md#rg-dep-03) |
| <a id="version-mismatch"></a>`VERSION_MISMATCH` | source and destination files of different versions | [`RG-DEP-09`](../functional/functional-specification.md#rg-dep-09) |
| <a id="cube-leaves-character"></a>`CUBE_LEAVES_CHARACTER` | the Horadric Cube goes to another character or to a shared stash | [`RG-DEP-01`](../functional/functional-specification.md#rg-dep-01) |
| <a id="cube-into-itself"></a>`CUBE_INTO_ITSELF` | the Horadric Cube goes into the cube | [`RG-DEP-01`](../functional/functional-specification.md#rg-dep-01) |
| <a id="compact-item-stays-in-file"></a>`COMPACT_ITEM_STAYS_IN_FILE` | a compact item (`ItemRecord.compact`) goes to another save | [`RG-DEP-19`](../functional/functional-specification.md#rg-dep-19) |
| <a id="hidden-item-to-shared-stash"></a>`HIDDEN_ITEM_TO_SHARED_STASH` | a hidden item goes to a shared stash | [`RG-DEP-18`](../functional/functional-specification.md#rg-dep-18) |
| <a id="unknown-size"></a>`UNKNOWN_SIZE` | the size of the item is unknown: it cannot be placed in a grid | [`RG-DEP-05`](../functional/functional-specification.md#rg-dep-05) |
| <a id="no-cube"></a>`NO_CUBE` | a move into the cube of a character that has none | [`RG-DEP-04`](../functional/functional-specification.md#rg-dep-04) |
| <a id="unique-charm-already-in-inventory"></a>`UNIQUE_CHARM_ALREADY_IN_INVENTORY` | a limited unique charm to an inventory that already holds one of its group | [`RG-DEP-02`](../functional/functional-specification.md#rg-dep-02) |
| <a id="no-room"></a>`NO_ROOM` | no free place for the item in the grid | [`RG-DEP-05`](../functional/functional-specification.md#rg-dep-05) |
| <a id="cell-refused"></a>`CELL_REFUSED` | the item does not fit on the chosen cell: beyond the grid, or over a taken cell | [`RG-DEP-05`](../functional/functional-specification.md#rg-dep-05) |
| <a id="equip-refused"></a>`EQUIP_REFUSED` | the slot or the wearer does not take the item; the message lists the slots the item goes on | [`RG-DEP-06`](../functional/functional-specification.md#rg-dep-06), [`RG-DEP-07`](../functional/functional-specification.md#rg-dep-07) |
| <a id="item-changed"></a>`ITEM_CHANGED` | the item no longer has the `contentHash` sent | [`RG-DEP-11`](../functional/functional-specification.md#rg-dep-11) |

Messages and order of some refusals:

- **[`CUBE_LEAVES_CHARACTER`](#cube-leaves-character)**: `The Horadric Cube cannot leave its character: only its inventory or its personal stash.` / `Le Cube horadrique ne peut pas quitter son personnage : seulement son inventaire ou son coffre personnel.`
- **[`CUBE_INTO_ITSELF`](#cube-into-itself)**: `The Horadric Cube cannot be put into itself.` / `Le Cube horadrique ne peut pas être placé dans lui-même.`
- **The two cube rules** are checked before the version and the place.
- **[`COMPACT_ITEM_STAYS_IN_FILE`](#compact-item-stays-in-file)** is checked after the Horadric Cube rules and before the hidden item rule. It is also checked for each item of a series. Message: `The item cannot be moved out of its character.` / `L'objet n'est pas déplaçable hors du personnage.`
- **[`HIDDEN_ITEM_TO_SHARED_STASH`](#hidden-item-to-shared-stash)**:
  - a hidden item is a miscellaneous item while the [`showMiscItems`](configuration.md#showmiscitems) setting is false. The rule is the scan's: `d2r-app` `scan::MiscItems::hides` says whether the setting hides an item code;
  - such an item is served in `CharacterDetail.hiddenItems` / `StashDetail.hiddenItems` and moved by its `ItemRecord.id` like any item;
  - it is refused when it goes to a shared stash, where it would no longer be shown. This includes its own shared stash (another tab or cell) and a series;
  - message (en / fr):
    - `This item cannot go to a shared stash while the miscellaneous items are hidden from the lists (see the settings): only to the inventory, the personal stash, the cube or the equipment of a character.`
    - `Cet objet ne peut pas aller dans un coffre partagé tant que les objets divers sont masqués des listes (voir les réglages) : seulement dans l'inventaire, le coffre personnel, le cube ou l'équipement d'un personnage.`
  - with [`showMiscItems`](configuration.md#showmiscitems) true, every item, potions included, goes to a shared stash;
  - it is checked after the cube rules, before the version and the place;
  - the equipment still refuses a potion, [`EQUIP_REFUSED`](#equip-refused).
- **[`UNIQUE_CHARM_ALREADY_IN_INVENTORY`](#unique-charm-already-in-inventory)**:
  - the limited charms and their groups: [One unique per inventory](../functional/business-rules.md#one-unique-per-inventory);
  - it is checked before the cells;
  - the message names the charm already held, in the interface language: `Only one charm of this kind per inventory: this character already has “Gheed's Fortune”.` / `Un seul charme de ce type par inventaire : ce personnage a déjà « Fortune de Gheed ».`

#### Lock and tests

- The execution holds the write lock of the saves, as archiving, the backup and the git commit do.
- The golden files record 20 previews and refusals: 10 previews, single and series, and 10 refusals. They also record one successful move (`item-move`), just before `rescan`.
- No golden file records [`HIDDEN_ITEM_TO_SHARED_STASH`](#hidden-item-to-shared-stash) nor [`HIDDEN_ITEM_NOT_BUFFERABLE`](#hidden-item-not-bufferable). The service tests (`d2r-app` `move_service/tests/potions.rs`, `buffer`, `facade`) and the router tests check them.

#### Preview of a series

`POST /items/move/preview-series` serves the layout preview of "Move to…".

**Body:** `{ destination: { owner, place, slot? }, items: [{ itemId, cell?: { x, y }, slot? }] }`. An item's own `cell` or `slot` is a place chosen by dragging in the preview. It overrides the first free cell / the slot of the destination.

**First free slot.** For `equipped` / `mercenary`, an item may have no slot: neither its own nor the one of the destination. It then goes to the first free slot that takes it, on the simulated destination of the series. The rule: [`RG-DEP-06`](../functional/functional-specification.md#rg-dep-06) of the [functional specification](../functional/functional-specification.md#414-item-move) and [Equipment slots](../functional/business-rules.md#equipment-slots).

- The slot found is returned in `x` of the item's `MovePreview`, and in its `locationLabel` for the character.
- When no slot is both free and accepted, the item gets [`EQUIP_REFUSED`](#equip-refused), with the first refusal by a rule. It gets the refusal of a taken slot only when every slot that takes its type is taken.

**Order of the series.** The items are checked in the given order, on a simulated copy of the destination ([Series](../functional/business-rules.md#series), [`RG-DEP-12`](../functional/functional-specification.md#rg-dep-12)). An accepted item takes its room for the following ones. A refused item takes none and does not stop the others. For the API:

- the same item twice is previewed as two independent moves;
- a limited unique charm placed in the inventory by an earlier item of the series counts, so a second one of its group gets [`UNIQUE_CHARM_ALREADY_IN_INVENTORY`](#unique-charm-already-in-inventory) ([`RG-DEP-02`](../functional/functional-specification.md#rg-dep-02));
- a limited unique charm moved out of the inventory by an earlier item no longer counts.

**Answer** 200: `{ items: [{ itemId, preview: MovePreview | null, error: { code, message } | null }] }`.

- There is one entry per item, in the given order, `itemId` as sent.
- The error of an item has the code and the translated message of the single preview: [`NO_ROOM`](#no-room), [`CELL_REFUSED`](#cell-refused), [`EQUIP_REFUSED`](#equip-refused), [`CUBE_LEAVES_CHARACTER`](#cube-leaves-character), [`CUBE_INTO_ITSELF`](#cube-into-itself), [`HIDDEN_ITEM_TO_SHARED_STASH`](#hidden-item-to-shared-stash), [`UNIQUE_CHARM_ALREADY_IN_INVENTORY`](#unique-charm-already-in-inventory), [`SOURCE_NOT_ALLOWED`](#source-not-allowed), [`NOT_FOUND`](#not-found), [`VERSION_MISMATCH`](#version-mismatch), [`IO_ERROR`](#io-error)…
- An [`IO_ERROR`](#io-error) is logged once. A refusal is not.

**Errors of the whole request:**

| Code | When |
|---|---|
| [`GAME_RUNNING`](#game-running) (409) | D2R is running |
| [`NOT_FOUND`](#not-found) | the destination save is not found |
| [`SAVE_UNREADABLE`](#save-unreadable), [`IO_ERROR`](#io-error) | the destination save is unreadable |
| [`MISSING_PARAMETER`](#missing-parameter) | a missing field, named by its JSON path (`destination.place`, `items[1].itemId`). A slot is never required: see the first free slot above |
| [`BAD_REQUEST`](#bad-request) | an empty `items`: `The series names no item: items must name at least one item.` |
| [`BAD_REQUEST`](#bad-request) | a `slot` or a `cell` where it does not apply. The message names the field by its JSON path: see below |

The message of a `slot` or a `cell` that does not apply names the field that holds it:

| Request | Field sent | Field named in the message |
|---|---|---|
| single preview or move | `destination.slot` for a grid or a tab | `destination.slot` |
| single preview or move | `destination.cell` for an equipment slot | `destination.cell` |
| series | an item's own `slot` for a grid or a tab | `items[<i>].slot` |
| series | no slot of its own, `destination.slot` for a grid or a tab | `destination.slot` |
| series | an item's own `cell` for an equipment slot | `items[<i>].cell` |

Example: `A grid or a tab has no slot: items[1].slot is only for equipped and mercenary.`

**Packing.** When an item gets [`NO_ROOM`](#no-room) in a grid, the cells returned may come from a bounded search (`business-rules.md`, "packing of a series"). This search moves only the items that come from another save and have no chosen cell. The series thus stays valid in any order. The interface executes the moves in the order of the request, each to its returned cell.

#### Move buffer

`/buffer` belongs to the same feature. It holds references of items put aside to be moved later (see [storage.md](storage.md#move-buffer)).

**What every route answers.** The whole `BufferView` (`entries`, `removed`, `unverified`), read again after the command.

- Each entry carries its item (`item`), a `DescribedItem` in the language of the items, described as the scan describes it. The item is read from the save at this read of the buffer.
- The routes work while D2R runs: they write no save.

**Routes:**

| Route | What it does |
|---|---|
| `POST /buffer` `{ itemId }` | adds an item (201) |
| `POST /buffer/remove` `{ reference }` | removes one reference, designated by its key (below). The name of the item is not compared |
| `DELETE /buffer` | empties it |

The key of a reference is given by the view: `<folder>/<file>|<list>|<start>-<end>|<identifier>|<hash>`.

| Part | Meaning |
|---|---|
| `<folder>/<file>` | the save that holds the item |
| `list` | `character`, `mercenary` or `tab<index>`, tabs counted from 0, all tabs |
| `<start>-<end>` | the byte range of the item in its file |
| `identifier` | the game identifier; `-` without one |
| `hash` | 16 hexadecimal digits, upper case accepted |

**Errors:**

| Status | Code | When | Requirement |
|---|---|---|---|
| 400 | [`MISSING_PARAMETER`](#missing-parameter) | a missing field, named by its JSON path | |
| 400 | [`BAD_REQUEST`](#bad-request) | a malformed `itemId` or key: `Invalid buffer reference: '…' (…expected)` | |
| 404 | [`NOT_FOUND`](#not-found) | an unknown owner or item, an archive folder that does not exist, a reference not in the buffer | [`RG-DEP-16`](../functional/functional-specification.md#rg-dep-16) |
| 409 | [`ITEM_CHANGED`](#item-changed) | an item whose save changed since the last scan, see below | [`RG-DEP-15`](../functional/functional-specification.md#rg-dep-15) |
| 409 | <a id="already-in-buffer"></a>`ALREADY_IN_BUFFER` | an item already there | [`RG-DEP-15`](../functional/functional-specification.md#rg-dep-15) |
| 409 | [`SOURCE_NOT_ALLOWED`](#source-not-allowed) | a place the move does not take, the message of the move | [`RG-DEP-15`](../functional/functional-specification.md#rg-dep-15), [`RG-DEP-03`](../functional/functional-specification.md#rg-dep-03) |
| 409 | <a id="compact-item-not-bufferable"></a>`COMPACT_ITEM_NOT_BUFFERABLE` | a compact item, see below | [`RG-DEP-19`](../functional/functional-specification.md#rg-dep-19) |
| 409 | <a id="hidden-item-not-bufferable"></a>`HIDDEN_ITEM_NOT_BUFFERABLE` | a hidden item, see below | [`RG-DEP-18`](../functional/functional-specification.md#rg-dep-18) |
| 409 | [`SAVE_UNREADABLE`](#save-unreadable) | a save that cannot be read | [`RG-DEP-16`](../functional/functional-specification.md#rg-dep-16) |
| 500 | [`IO_ERROR`](#io-error) | a failure of the disk; one log line `Move buffer action failed: …` | |

Order of the refusals of an addition (the rules: [Buffer](../functional/business-rules.md#buffer)):

1. **[`ITEM_CHANGED`](#item-changed)** is checked first, with the message of the move. It is not checked for a compact item, which has no identifier.
2. **[`SOURCE_NOT_ALLOWED`](#source-not-allowed)** is checked next.
3. **[`COMPACT_ITEM_NOT_BUFFERABLE`](#compact-item-not-bufferable)** has the message of [`COMPACT_ITEM_STAYS_IN_FILE`](#compact-item-stays-in-file). It is checked after the source and before the hidden item rule, whatever the setting.
4. **[`HIDDEN_ITEM_NOT_BUFFERABLE`](#hidden-item-not-bufferable)** ([`RG-DEP-18`](../functional/functional-specification.md#rg-dep-18)): a miscellaneous item while the [`showMiscItems`](configuration.md#showmiscitems) setting is false.
   - Message: `This item does not go into the buffer while the miscellaneous items are hidden from the lists (see the settings): move it from the layout of its owner.` / `Cet objet ne va pas dans le tampon tant que les objets divers sont masqués des listes (voir les réglages) : déplacez-le depuis la disposition de son propriétaire.`
   - It is refused only when added. A reference added while the setting was true stays in the buffer, and is listed once the setting is false.

**Search of the buffer.** `GET /items?buffered=true` keeps only the items of the buffer:

1. The buffer is listed as `GET /buffer` lists it: a reference whose item is missing or modified is removed from it.
2. Only the items whose `ItemRecord.id` is the `itemId` of one of its entries are searched.
3. The other filters, the sort, the pagination, the facets and the grouping of copies apply to them as to any search. A group only holds the copies that are in the buffer.
4. An empty buffer gives an empty page.

- Without `buffered=true`, the buffer is not read.
- The ids of the buffer are read from the saves at this request. The ids of the items come from the snapshot of the last scan. An item moved since the scan is therefore found again once the saves are scanned.
- An invalid value (`buffered=maybe`) is refused like `ethereal`: [`BAD_REQUEST`](#bad-request), `Invalid value of buffered: 'maybe' (true or false expected)`. It is checked after `ethereal` and before `minSockets`.

**Golden files.** They record:

- 13 exchanges of the buffer and the refusal of a missing archive folder for the move. They lie between `error-item-move-item-changed` and `item-move`, and the buffer is emptied before the move;
- the search of the buffer:
  - `items-buffered`, after `buffer`, two items;
  - `items-buffered-empty`, after `buffer-clear`.

### Favourite lists

Backlog task TASK-26. Rules: [business-rules.md](../functional/business-rules.md) "Favourite lists". Storage: [storage.md](storage.md#favourite-lists).

Named lists of items, kept in the data folder. Each entry is keyed by the **game identifier** of its item.

**What every route answers.** Every list (`FavouritesView`, see [data-model.md](data-model.md)), sorted by name regardless of case.

- Each entry comes with its copies in the snapshot of the last scan: the saves folder, languages and miscellaneous items of the settings.
- Its snapshot and `lastSeen` are taken from its first copy. Each scan writes them to the list (see [storage.md](storage.md#favourite-lists)). An entry not found keeps its last ones.
- The routes write no save: they are served while D2R runs.
- A list in a path (`{name}`) is found regardless of case. The name is percent-encoded in the path.

**The routes:**

- **`GET /favourites`**: every list that can be read. A file that cannot be read is logged and skipped.
- **`POST /favourites` `{ name }`**: creates the empty list `name` → **201**.
  - The name is trimmed of its Unicode whitespace.
  - It follows the Windows rules of a file name: 80 UTF-16 units at most, no character Windows forbids, no leading or trailing dot, no device name. The check is `d2r-core` `save_files::validate_windows_name`, which applies these rules to a name.
  - Unlike an archive folder, `backup` is accepted.
  - It must be unique regardless of case, the names of the files that cannot be read included.
- **`PATCH /favourites/{name}` `{ newName }`**: renames the list, same rules for `newName`. A change of case only is allowed, and the same name changes nothing.
- **`DELETE /favourites/{name}`**: deletes the list. Its items stay in their saves.
- **`POST /favourites/{name}/items` `{ itemId, position? }`**: adds the item `itemId` of the last scan to the list.
  - `itemId` is an `ItemRecord.id`, read like the `itemId` of the item move.
  - The item is kept as the scan describes it, in the item language of the settings (`FavouriteItem`).
  - `position` is optional. It is the index of the new entry in the list. The first index is 0.

    | `position` | What happens |
    |---|---|
    | absent or `null` | the entry goes at the end |
    | from 0 to the number of entries less one | the entry goes at this index, before the entry that held it |
    | the number of entries, or more | the entry goes at the end |
    | negative, decimal or a text | the body is refused ([`MALFORMED_BODY`](#malformed-body), 400) |

  - The game identifier of the item may already be in the list. The request then changes nothing, whatever `position` is, and answers 200. The entry keeps its place.
  - The item is looked for among the listed items and the hidden items served to the layouts.
  - Checks, in this order:
    1. The list is looked for. An unknown list answers [`NOT_FOUND`](#not-found) (404), whatever the item.
    2. The item is refused when it is unknown, compact (no game identifier) or hidden by the settings.
- **`DELETE /favourites/{name}/items/{id}`**: removes the entry `id`.
  - `id` is a `FavouriteItem.id`, 8 lower-case hexadecimal digits, compared regardless of ASCII case: `F4A3BC82` removes `f4a3bc82`.
  - No entry matching answers [`NOT_FOUND`](#not-found).
- **`POST /favourites/{name}/buffer`** `{ entryIds }`: puts the chosen entries in the move buffer, see below.

**Put favourites in the buffer.**

`entryIds` is the array of the chosen entries. It is required.

- Each value is a `FavouriteItem.id`, compared regardless of ASCII case.
- The order of the values has no effect. A value given twice counts once.
- A value that is not in the list is left out, without error. The entry may have been removed in the meantime.
- An empty array puts nothing in the buffer. The answer is 200, and its four lists of names are empty.

The route then does this:

1. For each chosen entry, in the order of the list, it takes the first of its copies in the last scan.
2. It adds these items after what the buffer holds. The buffer is written once: `d2r-app` `BufferService::add_items` adds several items to the buffer in one write.
3. The items are named in the item language of the settings.
4. The list is unchanged.

The answer `FavouritesBufferResult` gives every list, the buffer (`BufferView`, labelled in the interface language) and the names of the chosen entries (`FavouriteItem.name`) by outcome. It does not name the other entries of the list. The outcomes:

| Outcome | Entries |
|---|---|
| `added` | the item was added |
| `alreadyInBuffer` | the buffer already held the item |
| `notFound` | an entry without copy, or whose first copy the buffer refuses for any reason: a source the move does not take, a hidden item, a save that cannot be read… The refusal is not detailed |
| `firstCopyOnly` | an entry whose identifier is held by several items: only the first copy is taken. The entry also appears in one of the three other lists |

Only a failure to write the buffer fails the request ([`IO_ERROR`](#io-error), 500).

**Errors** (single format; messages in the interface language):

| Status | Code | When | Message (en / fr) |
|---|---|---|---|
| 400 | [`MISSING_PARAMETER`](#missing-parameter) | `name`, `newName`, `itemId` or `entryIds` missing from the body | `Missing parameter: name` / `Paramètre manquant : name` |
| 400 | [`MALFORMED_BODY`](#malformed-body), 415 [`UNSUPPORTED_MEDIA_TYPE`](#unsupported-media-type), 413 [`PAYLOAD_TOO_LARGE`](#payload-too-large) | a refused body | as for every route |
| 400 | [`BAD_REQUEST`](#bad-request) | name empty once trimmed ([`RG-FAV-04`](../functional/functional-specification.md#rg-fav-04)) | `Empty list name` / `Nom de liste vide` |
| 400 | [`BAD_REQUEST`](#bad-request) | name too long, with a forbidden character, or a leading or trailing dot ([`RG-FAV-04`](../functional/functional-specification.md#rg-fav-04)) | `Invalid list name: “a/b”` / `Nom de liste invalide : « a/b »` (the name as sent) |
| 400 | [`BAD_REQUEST`](#bad-request) | name reserved by Windows ([`RG-FAV-04`](../functional/functional-specification.md#rg-fav-04)) | `Name reserved by Windows: “CON”` / `Nom réservé par Windows : « CON »` (the text of the archive folders) |
| 400 | [`BAD_REQUEST`](#bad-request) | malformed `itemId` | `Invalid item identifier: 'abc' (<folder>/<name>#<number> expected)` / `Identifiant d'objet invalide : 'abc' (<dossier>/<nom>#<numéro> attendu)` |
| 404 | [`NOT_FOUND`](#not-found) | no list of this name (any route with `{name}`) | `List not found: Gone` / `Liste introuvable : Gone` (the name as asked) |
| 404 | [`NOT_FOUND`](#not-found) | the item to add is in none of the saves scanned | `Item not found in the save.` / `Objet introuvable dans la sauvegarde.` |
| 404 | [`NOT_FOUND`](#not-found) | the entry to remove is not in the list | `This item is not in the list.` / `Cet objet n'est pas dans la liste.` |
| 409 | <a id="favourite-list-exists"></a>`FAVOURITE_LIST_EXISTS` | creation or rename to a name taken by another list, regardless of case ([`RG-FAV-04`](../functional/functional-specification.md#rg-fav-04)) | `A list named “Runes” already exists.` / `Une liste nommée « Runes » existe déjà.` (the name of the existing list) |
| 409 | <a id="compact-item-not-favourite"></a>`COMPACT_ITEM_NOT_FAVOURITE` | the item to add is compact ([`RG-FAV-02`](../functional/functional-specification.md#rg-fav-02)) | `This item cannot be a favourite: it has no identifier of its own in the game (runes, gems and other compact items).` / `Cet objet ne peut pas être un favori : il n'a pas d'identifiant propre dans le jeu (runes, gemmes et autres objets compacts).` |
| 409 | <a id="hidden-item-not-favourite"></a>`HIDDEN_ITEM_NOT_FAVOURITE` | the item to add is a miscellaneous item while [`showMiscItems`](configuration.md#showmiscitems) is false ([`RG-FAV-02`](../functional/functional-specification.md#rg-fav-02)) | `This item cannot be a favourite while the miscellaneous items are hidden from the lists (see the settings).` / `Cet objet ne peut pas être un favori tant que les objets divers sont masqués des listes (voir les réglages).` |
| 500 | [`IO_ERROR`](#io-error) | the folder of the lists cannot be listed / a list cannot be written | `The favourite lists could not be read.` / `Les listes de favoris n'ont pas pu être lues.`; `The favourite list could not be written.` / `La liste de favoris n'a pas pu être écrite.` |
| 500 | [`IO_ERROR`](#io-error) | the buffer cannot be written (put in the buffer) | `The buffer could not be written.` (the message of the buffer) |

A 500 is logged once with its technical detail (`Favourite lists action failed: …`), which the message does not give. The golden files record 19 exchanges of the favourite lists, between `items-buffered-empty` and `item-move` (see `backend/testdata/golden/README.md`).

### Collection

Backlog task TASK-25. Rules: [business-rules.md](../functional/business-rules.md#collection). Storage: [storage.md](storage.md#collections). Types: [data-model.md](data-model.md#collection).

The collection of the **game mode shown** (`Status.gameMode`): the mode of the snapshot of the settings, as for every other read.

- The routes write no save: they are served while D2R runs.
- The collections are read once per mode from the data folder, then kept in memory. The routes and the step after each scan share the same copy.
- No route starts a collection. Each mode has one global collection. The first scan that finds saves of the mode starts it by the take-over of what exists ([`EF-COL-01`](../functional/functional-specification.md#ef-col-01), [`EF-COL-02`](../functional/functional-specification.md#ef-col-02)). Until then, `GET /collection` answers `state` `notStarted`.
- A backup writes a `collection.json` file at the top of the dated folders of its mode (`<backup folder>/YYYYMMDD-<suffix>`, [`EF-COL-10`](../functional/functional-specification.md#ef-col-10)). These files are the backups of a collection.

**The routes:**

| Route | Body | Answer | What it does |
|---|---|---|---|
| `GET /collection` | none | `CollectionView` | the collection, its wall, its statistics, the copies of the last scan; records nothing. `which` chooses the collection shown (below) |
| `POST /collection/seen` | none (ignored) | `{ seen }` | none of the finds is a novelty any more, in the collection and in the dated collection in progress ([`EF-COL-04`](../functional/functional-specification.md#ef-col-04)). `seen` is the sum of the two |
| `GET /status` | none | `Status` | its `collectionNovelties` is the number of novelties of the collection of the mode shown, read from memory. See below for the dated collection |
| `GET /collection/copies` | none | `CollectionBackup[]` | the dated folders of the mode shown holding the collection, newest first ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)) |
| `POST /collection/restore` | `{ "day": "YYYYMMDD-<suffix>", "dated": "keep" \| "replace" \| null }` | `CollectionRestored` | sets the current file aside, then replaces the collection of the mode shown by the one kept in that dated folder. It also brings back its dated collection and its trophies ([`EF-COL-11`](../functional/functional-specification.md#ef-col-11)) |
| `GET /collection/dated` | none | `DatedCollections` | the dated collection of the mode shown and its trophies, for the selector of the Collection tab; records nothing |
| `POST /collection/dated` | none (ignored) | **201** + `DatedCollectionStarted` | starts the dated collection of the mode shown, now ([`EF-COL-12`](../functional/functional-specification.md#ef-col-12)) |
| `DELETE /collection/dated` | none | `DatedCollectionDeleted` | sets the dated collection of the mode shown aside, then deletes it ([`EF-COL-15`](../functional/functional-specification.md#ef-col-15)) |

Details of the routes:

- **Novelties cleared.** `seen` is the number cleared. It is 0 when there was none or when the collection is not started, and nothing is written then.
- **`collectionNovelties`.** It is 0 when the collection is not started or cannot be read. When the [`datedCollections`](configuration.md#datedcollections) setting is on and a readable dated collection is in progress, it counts the novelties of the dated collection instead ([`EF-COL-16`](../functional/functional-specification.md#ef-col-16)).
- **List of the backups of the collection.** An unreadable backup is listed with `readable: false`. The list is `[]` when no backup folder is set, when it does not exist or when no backup holds the collection. Each backup also gives its dated collection and its trophies:
  - `datedStartedAt`: the start of the dated collection it keeps; `null` when it keeps none or cannot read it;
  - `datedUnreadable`: `true` when its dated collection cannot be read;
  - `trophies`: the number of its trophies; `0` when it keeps none; `null` when they cannot be read;
  - `currentWonAsTrophy`: `true` when one of its trophies has the start date of the dated collection in progress; `false` when its trophies or its collection cannot be read. When it is `true`, the restore of this backup ends the dated collection in progress, without a choice.

**The restore of a backup of the collection**, in this order:

1. Refused while something else runs, the code naming it:
   - a backup of the saves ([`BACKUP_RUNNING`](#backup-running));
   - the deletion of a backup ([`BACKUP_DELETION_RUNNING`](#backup-deletion-running));
   - the writes of an import of the data ([`DATA_IMPORT_RUNNING`](#data-import-running));
   - another restore of the collection ([`COLLECTION_RESTORE_RUNNING`](#collection-restore-running)).
2. Refused when the dated folder of the mode shown does not hold the collection, or does not exist, or no backup folder is set ([`COLLECTION_COPY_NOT_FOUND`](#collection-copy-not-found)).
3. Refused when the backup of the collection cannot be read ([`COLLECTION_COPY_UNREADABLE`](#collection-copy-unreadable)). An unreadable backup is never restored.
4. The current file of the collection, readable or not, is copied to `<data folder>\set-aside\YYYYMMDD\collection-<suffix>-HHMMSS.json` (local date and time). When that name is taken, the file gets `-2`, `-3`… before `.json`. `setAside` then gives the path of the numbered file. The numbers stop at `-100`: past it, the copy fails. When the copy fails, nothing is changed ([`IO_ERROR`](#io-error)). A mode without a collection file sets nothing aside: `setAside` is `null`.
5. The backup of the collection is written as the collection of the mode, then kept in memory. `GET /collection` and `collectionNovelties` show it at once. The next scans record their finds into it.

The restore decides what becomes of the dated collection and the trophies of the backup between steps 3 and 4, before any write (rules: [business-rules.md](../functional/business-rules.md#dated-collection-and-trophies-of-a-backup)):

| Case | Answer |
|---|---|
| the backup brings trophies or a dated collection, and the trophies of the mode cannot be read | 500 [`IO_ERROR`](#io-error), nothing changed |
| the backup holds no dated collection | `dated: "none"` |
| its dated collection cannot be read | `dated: "unreadable"`; the rest is restored |
| a trophy of the mode or of the backup has the start date of the dated collection of the backup | `dated: "alreadyTrophy"` |
| no dated collection in progress | `dated: "restored"` |
| the one in progress was already won (below) | `dated: "restored"`, without a choice |
| the one in progress has the same start date | `dated: "replaced"` |
| another one in progress, readable or not, and `dated` absent or `null` | 409 [`DATED_COLLECTION_CHOICE_REQUIRED`](#dated-collection-choice-required), nothing changed |
| the same, with `dated: "keep"` | `dated: "kept"` |
| the same, with `dated: "replace"` | `dated: "replaced"` |

The dated collection in progress is already won when a trophy of the backup has its start date. Then `datedWonAsTrophy` is `true`:

- it is set aside, then deleted, unless the dated collection of the backup is written in its place;
- no choice is asked, even when the backup holds another dated collection;
- `dated` still tells what became of the dated collection of the backup: `none`, `unreadable`, `alreadyTrophy` or `restored`;
- a dated collection in progress that cannot be read is never won this way.

Other rules of the restore:

- `dated` of the body is read only in the conflict of the table above, where a choice is required. Any other value than `keep`, `replace` or `null` is refused (400 [`MALFORMED_BODY`](#malformed-body)).
- A dated collection replaced or won is first copied to `<data folder>\set-aside\YYYYMMDD\dated-collection-<suffix>-HHMMSS.json`. When that name is taken, the file is numbered `-2`, `-3`, and so on. The numbers stop at `-100`: past it, the copy fails. `datedSetAside` gives its path. When the copy fails, nothing is changed (500 [`IO_ERROR`](#io-error)).
- `trophiesAdded` counts the trophies of the backup added. A trophy whose start date the mode has already is left out.
- The writes come in this order: the trophies, the dated collection (or the deletion of the one won), then the collection. Each is kept in memory once written. A deletion that fails stops the restore (500 [`IO_ERROR`](#io-error)). The trophies stay written. The collection is not restored.

The API asks no confirmation. The interface asks it before the request.

**The collection shown.** `GET /collection` serves three collections with the same view. The parameter `which` chooses it:

| `which` | `started` | Collection shown | Refused |
|---|---|---|---|
| absent, empty or `global` | ignored | the global collection | never |
| `dated` | ignored | the dated collection of the mode shown, readable or not (`state` `unreadable`) | none in progress ([`DATED_COLLECTION_NOT_FOUND`](#dated-collection-not-found)) |
| `trophy` | required: the start date of the trophy, in milliseconds (`TrophyEntry.startedAt`) | the trophy started at that date | see below the table |
| any other value | | | [`BAD_REQUEST`](#bad-request) |

The refusals of `which=trophy`:

| Case | Code |
|---|---|
| `started` absent or empty | [`MISSING_PARAMETER`](#missing-parameter) |
| `started` not an integer | [`BAD_REQUEST`](#bad-request) |
| no trophy started then | [`TROPHY_NOT_FOUND`](#trophy-not-found) |
| trophies unreadable | [`TROPHIES_UNREADABLE`](#trophies-unreadable) |

The dated collection and the trophies are refused while the setting [`datedCollections`](configuration.md#datedcollections) is off ([`DATED_COLLECTIONS_TURNED_OFF`](#dated-collections-turned-off)).

**The dated collections** (Backlog task TASK-86, [`EF-COL-12`](../functional/functional-specification.md#ef-col-12) to [`EF-COL-16`](../functional/functional-specification.md#ef-col-16)). Each mode has at most one dated collection in progress, and its trophies.

- `GET /collection/dated` gives everything the selector of the Collection tab needs. `dated.state` is `none`, `inProgress`, `paused`, `complete` or `unreadable`. `trophiesReadable` is false when the trophies cannot be read.
- While the setting [`datedCollections`](configuration.md#datedcollections) is off, `enabled` is false. Nothing else is served: `dated.state` is `none` and `trophies` is empty. The files are kept.
- A trophy is read-only. No route deletes it.

The start of a dated collection (`POST /collection/dated`), in this order:

1. Refused while one of these runs, the code naming it:
   - a backup of the saves ([`BACKUP_RUNNING`](#backup-running));
   - the deletion of a backup ([`BACKUP_DELETION_RUNNING`](#backup-deletion-running));
   - a restore of the collection ([`COLLECTION_RESTORE_RUNNING`](#collection-restore-running));
   - an import of the data ([`DATA_IMPORT_RUNNING`](#data-import-running)).
2. Refused while the setting [`datedCollections`](configuration.md#datedcollections) is off ([`DATED_COLLECTIONS_TURNED_OFF`](#dated-collections-turned-off)).
3. Refused while a dated collection of the mode is in progress, readable or not ([`DATED_COLLECTION_IN_PROGRESS`](#dated-collection-in-progress)).
4. Refused while it is complete but not a trophy yet ([`DATED_COLLECTION_NOT_TROPHY_YET`](#dated-collection-not-trophy-yet)). The next scan keeps it as a trophy.
5. Refused while a save of the mode cannot be read ([`DATED_COLLECTION_UNREADABLE_SAVE`](#dated-collection-unreadable-save)). The message names the first one.
6. Refused when the mode has no save ([`DATED_COLLECTION_NO_SAVES`](#dated-collection-no-saves)).
7. The dated collection is written to `collection/<mode>-dated.json` of the data folder, with its start snapshot. When that fails, nothing is started ([`IO_ERROR`](#io-error)). `startedAt` is the time of the request.

The deletion of a dated collection (`DELETE /collection/dated`), in this order:

1. Refused while a backup, the deletion of a backup, a restore of the collection or an import of the data runs, as the start (step 1 above).
2. Refused while the setting [`datedCollections`](configuration.md#datedcollections) is off ([`DATED_COLLECTIONS_TURNED_OFF`](#dated-collections-turned-off)). This refusal applies when the dated collection can be read, and when there is none. An unreadable dated collection is deleted with the setting off too. The interface does not offer this deletion.
3. Refused when the mode has no dated collection ([`DATED_COLLECTION_NOT_FOUND`](#dated-collection-not-found)).
4. Its file, readable or not, is copied to `<data folder>\set-aside\YYYYMMDD\dated-collection-<suffix>-HHMMSS.json` (local date and time). When that name is taken, the file gets `-2`, `-3`… before `.json`. `setAside` then gives the path of the numbered file. The numbers stop at `-100`: past it, the copy fails. When the copy fails, nothing changes ([`IO_ERROR`](#io-error)).
5. Its file is deleted. When that fails, it stays ([`IO_ERROR`](#io-error)).
6. The answer gives:
   - `found`: its finds, now lost; `null` when it could not be read;
   - `setAside`: the file set aside.

**Errors** (single format; messages in the interface language):

| Status | Code | When | Message (en / fr) |
|---|---|---|---|
| 400 | [`MALFORMED_BODY`](#malformed-body), 415 [`UNSUPPORTED_MEDIA_TYPE`](#unsupported-media-type), 413 [`PAYLOAD_TOO_LARGE`](#payload-too-large) | a refused body, no body included | as for every route |
| 500 | [`IO_ERROR`](#io-error) | the collection cannot be written (novelties cleared, restore) | `The collection could not be written.` / `La collection n'a pas pu être écrite.` |
| 400 | [`MISSING_PARAMETER`](#missing-parameter) | restore: `day` absent or null | `Missing parameter: day` / `Paramètre manquant : day` |
| 404 | [`COLLECTION_COPY_NOT_FOUND`](#collection-copy-not-found) | restore: that dated folder of the mode shown does not hold the collection | `The backup 20260101-ROTW does not hold the collection.` / `Le backup 20260101-ROTW ne contient pas la collection.` |
| 409 | [`COLLECTION_COPY_UNREADABLE`](#collection-copy-unreadable) | restore: the backup of the collection cannot be read | `The collection kept in the backup 20260101-ROTW cannot be read: it is not restored.` / `La collection gardée dans le backup 20260101-ROTW est illisible : elle n'est pas restaurée.` |
| 409 | [`BACKUP_RUNNING`](#backup-running) | restore: a backup of the saves runs | `A backup is running: wait for its end before restoring the collection.` / `Un backup est en cours : attendez sa fin avant de restaurer la collection.` |
| 409 | [`BACKUP_DELETION_RUNNING`](#backup-deletion-running) | restore: a backup is being deleted | `A backup deletion is running: wait for its end before restoring the collection.` / `Une suppression de backup est en cours : attendez sa fin avant de restaurer la collection.` |
| 409 | [`DATA_IMPORT_RUNNING`](#data-import-running) | restore: an import of the data writes | `An import of the data is running: wait for its end before restoring the collection.` / `Un import des données est en cours : attendez sa fin avant de restaurer la collection.` |
| 409 | [`COLLECTION_RESTORE_RUNNING`](#collection-restore-running) | restore: another restore of the collection runs | `A restore of the collection is already running.` / `Une restauration de la collection est déjà en cours.` |
| 500 | [`IO_ERROR`](#io-error) | restore: the current collection cannot be set aside, nothing changed | `The current collection could not be set aside: nothing was changed.` / `La collection actuelle n'a pas pu être mise de côté : rien n'a été modifié.` |
| 500 | [`IO_ERROR`](#io-error) | restore: the dated collection in progress cannot be set aside, nothing changed | `The dated collection in progress could not be set aside: nothing was changed.` / `La collection datée en cours n'a pas pu être mise de côté : rien n'a été modifié.` |
| 409 | [`DATED_COLLECTION_CHOICE_REQUIRED`](#dated-collection-choice-required) | restore: the backup holds another dated collection than the one in progress, and no choice was sent | `The backup holds another dated collection than the one in progress: choose which one to keep.` / `Le backup contient une autre collection datée que celle en cours : choisissez celle à garder.` |
| 500 | [`IO_ERROR`](#io-error) | restore: the trophies of the mode cannot be read, nothing changed | `The trophies of this game mode cannot be read: the collection was not restored.` / `Les trophées de ce mode de jeu sont illisibles : la collection n'a pas été restaurée.` |
| 500 | [`IO_ERROR`](#io-error) | list of the backups of the collection: the backup folder cannot be read | the error of the disk, as for the backups |
| 400 | [`BAD_REQUEST`](#bad-request) | `which` unknown | `Invalid value of which: 'mine' (global, dated or trophy expected)` / `Valeur invalide pour which : « mine » (global, dated ou trophy attendu)` |
| 400 | [`MISSING_PARAMETER`](#missing-parameter) | `which=trophy` without `started` | `Missing parameter: started` / `Paramètre manquant : started` |
| 400 | [`BAD_REQUEST`](#bad-request) | `started` not an integer | `Invalid value of started: 'soon' (integer expected)` / `Valeur invalide pour started : « soon » (nombre entier attendu)` |
| 409 | <a id="dated-collections-turned-off"></a>`DATED_COLLECTIONS_TURNED_OFF` | dated collection or trophy shown, start, deletion of a readable dated collection: the setting [`datedCollections`](configuration.md#datedcollections) is off | `The dated collections are turned off.` / `Les collections datées sont désactivées.` |
| 404 | <a id="dated-collection-not-found"></a>`DATED_COLLECTION_NOT_FOUND` | dated collection shown, deletion: the mode has none | `There is no dated collection.` / `Il n'y a pas de collection datée.` |
| 404 | <a id="trophy-not-found"></a>`TROPHY_NOT_FOUND` | trophy shown: none started at that date | `No trophy started at that date.` / `Aucun trophée n'a commencé à cette date.` |
| 409 | <a id="trophies-unreadable"></a>`TROPHIES_UNREADABLE` | trophy shown: the trophies cannot be read | `The trophies cannot be read.` / `Les trophées sont illisibles.` |
| 409 | [`BACKUP_RUNNING`](#backup-running) | start, deletion: a backup of the saves runs | `A backup is running: wait for its end before starting the dated collection.` / `Un backup est en cours : attendez sa fin avant de démarrer la collection datée.`; for a deletion: `… before deleting the dated collection.` / `… avant de supprimer la collection datée.` |
| 409 | [`BACKUP_DELETION_RUNNING`](#backup-deletion-running) | start, deletion: a backup is being deleted | `A backup deletion is running: wait for its end before starting the dated collection.` / `Une suppression de backup est en cours : attendez sa fin avant de démarrer la collection datée.`; the same end for a deletion |
| 409 | [`COLLECTION_RESTORE_RUNNING`](#collection-restore-running) | start, deletion: a restore of the collection runs | `A restore of the collection is running: wait for its end before starting the dated collection.` / `Une restauration de la collection est en cours : attendez sa fin avant de démarrer la collection datée.`; the same end for a deletion |
| 409 | [`DATA_IMPORT_RUNNING`](#data-import-running) | start, deletion: an import of the data writes | `An import of the data is running: wait for its end before starting the dated collection.` / `Un import des données est en cours : attendez sa fin avant de démarrer la collection datée.`; the same end for a deletion |
| 409 | <a id="dated-collection-in-progress"></a>`DATED_COLLECTION_IN_PROGRESS` | start: one is in progress, readable or not | `A dated collection is already in progress. Delete it to start a new one.` / `Une collection datée est déjà en cours. Supprimez-la pour en commencer une nouvelle.` |
| 409 | <a id="dated-collection-not-trophy-yet"></a>`DATED_COLLECTION_NOT_TROPHY_YET` | start: it is complete but not a trophy yet | `The dated collection is complete. It becomes a trophy at the next scan.` / `La collection datée est complète. Elle devient un trophée au prochain scan.` |
| 409 | <a id="dated-collection-unreadable-save"></a>`DATED_COLLECTION_UNREADABLE_SAVE` | start: a save of the mode cannot be read | `The save Archive/Lydia cannot be read. The dated collection is not started.` / `La sauvegarde Archive/Lydia est illisible. La collection datée n'est pas commencée.` |
| 409 | <a id="dated-collection-no-saves"></a>`DATED_COLLECTION_NO_SAVES` | start: the mode has no save | `The game mode shown has no save. The dated collection is not started.` / `Le mode de jeu affiché n'a aucune sauvegarde. La collection datée n'est pas commencée.` |
| 500 | [`IO_ERROR`](#io-error) | start: the dated collection cannot be written | `The dated collection could not be written. It is not started.` / `La collection datée n'a pas pu être écrite. Elle n'est pas commencée.` |
| 500 | [`IO_ERROR`](#io-error) | deletion: it cannot be set aside, nothing changed | `The dated collection could not be set aside. Nothing was changed.` / `La collection datée n'a pas pu être mise de côté. Rien n'a été modifié.` |
| 500 | [`IO_ERROR`](#io-error) | deletion: it cannot be deleted, it stays | `The dated collection could not be deleted.` / `La collection datée n'a pas pu être supprimée.` |

The use case logs these events (see [configuration.md](configuration.md#what-the-logs-record)):

- the reason of a failed read or write;
- every restore, done or refused;
- every start or deletion of a dated collection, done or refused.

The route logs nothing more, except a backup folder that cannot be listed: the route of the list logs it.

The golden files record 11 exchanges of the dated collections, between `favourites-buffer-cleared` and `collection-taken-over` (see `backend/testdata/golden/README.md`):

- the overview without a dated collection;
- the refusals that follow it: the dated collection shown, its deletion, an unknown `which`, a trophy without `started`, a trophy unknown;
- the start, a second start refused, the overview and the dated collection in progress (nothing found yet);
- the deletion, which leaves the mode without a dated collection.

No golden file holds a trophy. The reference saves cannot complete a dated collection. The tests of the router check a trophy against the contract.

The golden files record 5 exchanges of the global collection, just after `collection-dated-delete`:

- the collection taken over by the first scan of the reference saves (560 found of 676);
- its novelties cleared;
- the list of its backups (`[]`: the backup of the replay holds none);
- the restores refused for a missing `day` and for a backup without the collection.

The 9 exchanges of the [search of the catalogue](#search-of-the-catalogue) come next. The 6 exchanges of the [item described from the tables](#item-described-from-the-tables) follow them (see `backend/testdata/golden/README.md`).

### Search of the catalogue

`GET /catalogue?q=` answers "do I already own this item?" from its name. The item search (`GET /items`) finds only the items the saves hold. This route searches the whole catalogue of the collection. The catalogue holds the uniques, the set items, the runes and the runewords. Type: [`CatalogueMatch`](data-model.md#collection). Code: [rules-implementation.md](rules-implementation.md#search-of-the-catalogue).

```json
[
  {
    "key": "unique:359", "kind": "unique", "name": "Gheed's Fortune", "baseName": "Grand Charm",
    "code": "cm3", "category": "char", "uniqueId": 359, "setItemId": null, "runes": [],
    "state": "owned", "copyCount": 5, "socketedCount": 0
  }
]
```

The parameter `q`:

| `q` | Answer |
|---|---|
| a name, or the start of its words | the entries that match |
| an exclusion alone (`-word`) | every other entry of the catalogue |
| empty, blank or without a word | `[]` |
| absent | 400 [`MISSING_PARAMETER`](#missing-parameter) |

- The syntax of `q` is that of the [item search](#item-search).
- Each row of the [item search](#item-search) gives the `key` of its entry in the field `catalogueKey`. This field is `null` when the row has no entry.
- The route searches the name of the entry. It does not search the name of its base.
- The route searches the catalogue of the kind of game shown. It never finds an item outside this catalogue, even when a save holds it.
- The route searches and gives the name in the item language ([`itemLanguage`](configuration.md#itemlanguage)).
- The entries whose whole name is `q` come first. This comparison ignores accents, capitals and punctuation: it only reads the letters and the numbers. The others follow in the order of the catalogue.
- The answer holds every match, without page nor limit. The whole catalogue holds 676 entries at most.
- `copyCount` counts the copies of the last scan. It includes the copies in a socket.
- `socketedCount` tells how many of these copies are in a socket.
- `state` depends on the last scan and on the collection. An entry the collection never recorded can still have copies (see [data-model.md](data-model.md#collection)).
- The route records nothing. It is served while D2R runs.

### Item described from the tables

`GET /reference?key=` describes a unique or a set item from the game tables. The saves do not have to hold the item. Type: [`ReferenceItem`](data-model.md#referenceitem). Rule: [business-rules.md](../functional/business-rules.md#whole-description-of-an-item-from-the-tables). Code: [rules-implementation.md](rules-implementation.md#whole-description-of-an-item-from-the-tables).

Answer to `GET /reference?key=unique:359`:

```json
{
  "key": "unique:359", "name": "Gheed's Fortune", "baseName": "Grand Charm", "code": "cm3",
  "category": "char", "categoryLabel": "Charms", "quality": "unique", "qualityLabel": "Unique",
  "tier": null, "uniqueId": 359, "setItemId": null, "setKey": null, "invWidth": 1, "invHeight": 3,
  "requiredClass": null, "levelReq": 62, "strengthReq": null, "dexterityReq": null,
  "defense": null, "oneHandDamage": null, "twoHandDamage": null, "throwDamage": null,
  "maxDurability": null, "sockets": null, "ethereal": false,
  "properties": [
    { "text": "(80-160)% Extra Gold from Monsters", "min": 80, "max": 160 },
    { "text": "(20-40)% Better Chance of Getting Magic Items", "min": 20, "max": 40 },
    { "text": "Reduces all Vendor Prices (10-15)%", "min": 10, "max": 15 }
  ],
  "setBonuses": [], "undescribed": 0
}
```

The [search of the catalogue](#search-of-the-catalogue) gives the `key` of a unique or of a set item. The parameter `key` takes this value:

| `key` | Answer |
|---|---|
| `unique:<id>` or `set:<id>` of an item of the tables | the item |
| an unknown identifier | 404 [`NOT_FOUND`](#not-found) |
| an identifier that the catalogue writes otherwise (`unique:0359`) | 404 [`NOT_FOUND`](#not-found) |
| an item without a base in the kind of game shown | 404 [`NOT_FOUND`](#not-found) |
| the key of a rune or of a runeword | 404 [`NOT_FOUND`](#not-found) |
| empty, or any other text | 404 [`NOT_FOUND`](#not-found) |
| absent | 400 [`MISSING_PARAMETER`](#missing-parameter) |

- The 404 always has the same message: `Unique or set item not found: {key}` / `Objet unique ou de set introuvable : {key}`.
- The route reads the tables of the kind of game shown. Example: Dreadfang (`unique:412`) has no base in the Expansion.
- The route does not read the catalogue. So it also describes an item that the catalogue leaves out.
- The texts are in the item language ([`itemLanguage`](configuration.md#itemlanguage)). The message of an error is in the interface language.
- The route records nothing. It is served while D2R runs.

