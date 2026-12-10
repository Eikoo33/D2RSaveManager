# REST API

[← Index](../../llm.md)

Routes served under `/api` by the axum router of `d2r-http` (`router.rs` and `router/`), on `127.0.0.1:8080` by default. Application errors are returned in the format `{ code, message, timestamp }` (always in this order; message in the interface language; `timestamp`: when the error was answered, in the date format below). The HTTP layer answers in the same format a path that no route serves (404, `ROUTE_NOT_FOUND`, `Unknown route: GET /api/nope` / `Route inconnue : GET /api/nope`) and a method that the route of the path does not serve (405, `METHOD_NOT_ALLOWED`, `Method DELETE not allowed on /api/characters` / `Méthode DELETE non autorisée sur /api/characters`, with an `Allow` header listing the methods of the route: `GET,HEAD` for a reading route, `PATCH,DELETE` for `/folders/{name}`); the message names the method and the path (without the query). Its other errors still keep the format `{ timestamp, status, error, path }` (`path` without the query), inherited from the former backend: missing required parameter (400), malformed or missing JSON body (400), request body without a JSON Content-Type (415, with `Accept: application/json, application/*+json`). Request bodies are read strictly: unknown fields are ignored and a leading BOM is accepted, but a value of the wrong type (`"30"` for a number, `"true"` or `1` for a boolean) or a duplicate key gives that 400. A number of the query is a decimal integer (surrounding whitespace ignored; hexadecimal, inner spaces, decimals and values outside 32 bits refused) and a boolean is exactly `true` or `false`; a wrongly typed query parameter (`unique=abc`, `ethereal=maybe`) gives `{ code: "BAD_REQUEST", message }`, the message in the interface language naming the parameter and the value received (`Invalid value of minSockets: 'abc' (integer expected)`, `Valeur invalide pour ethereal : « maybe » (true ou false attendu)`). Values of `code`: `BAD_REQUEST`, `NOT_FOUND`, `GAME_RUNNING`, `SAME_FOLDER`, `FILE_EXISTS`, `FOLDER_EXISTS`, `FOLDER_NOT_EMPTY`, `IO_ERROR`, then the codes of the HTTP layer `ROUTE_NOT_FOUND` and `METHOD_NOT_ALLOWED` (`d2r-http` `HttpErrorCode`); the HTTP status of each code is fixed in `d2r-http` `api_error`. All these responses are recorded in [`backend/testdata/golden/api/`](../../backend/testdata/golden/README.md) and replayed against the assembled application by `d2r-server` `tests/golden_replay.rs`. The full contract (routes, parameters, schemas, HTTP codes) is [openapi.yaml](openapi.yaml), checked against the golden files by `d2r-http` `tests/contract_golden.rs` (on its copy `backend/testdata/openapi.yaml`); a test of the router checks that its routes are exactly the operations of the contract. Dates written as text by the API (`timestamp` of the errors, `startedAt` of the scan and backup histories) are RFC 3339 in UTC with exactly three fraction digits: `2026-01-01T10:15:30.120Z`, `2026-01-01T00:00:00.000Z` (`d2r-http` `json_time::rfc3339_millis`); the other dates (`scannedAt`, `nextScanAt`, `nextDailyAt`, `nextGameAt`, `lastModified`) are numbers of milliseconds since 1970. Response types: see [data-model.md](data-model.md). What each route does for the user is summarised in section 8 of the [functional specification](../functional/functional-specification.md#8-api-mapping).

| Method | Route | Role |
|---|---|---|
| GET | `/status` | `Status` |
| GET / PUT | `/settings` | `savesDir`, `language` and `itemLanguage` (`en` / `fr`), `scanIntervalMinutes` (0–1440), `liveScanSeconds` (0–3600, rescheduled live), `muleRegex`; PUT: absent or `null` fields unchanged |
| POST | `/rescan` | manual scan |
| GET | `/scans?page=&size=` | page of the scan history, most recent first: `RunPage<ScanRun>` (`page` from 0, `size` 20 by default, 1–100); fields of `ScanRun` (including `changed`, `writtenFiles`, `removedFiles`, `reparsedFiles`, `cachedFiles`, `fullRewrite`, `details`, `itemLanguage`, `build`; see [storage.md](storage.md)) |
| GET | `/backup` | `BackupOverview`: backup settings, state, last backup (`lastRun`), and `defaultGitMessage`, the default commit message of the interface language (the one used when `gitMessage` is sent empty) |
| GET | `/backup/runs?page=&size=` | page of the backup history: `RunPage<BackupRun>` (`size` 20 by default, 1–100) |
| PUT | `/backup` | `{ enabled?, dir?, onStartup?, gameIntervalMinutes? (0–1440), dailyTime? ("HH:mm" or "" = none), git?, gitMessage? (one line, 200 characters at most; "" = default message of the interface language), gitSshKey? (path of an SSH private key for the push; "" = the machine's ssh) }`; absent fields unchanged. Rejected (400) if `enabled` without a folder, a relative folder or one inside the saves folder, an invalid time, a commit message on several lines or too long. Reschedules the daily backup → `BackupOverview` |
| POST | `/backup/run` | immediate backup (trigger `MANUAL`), even if automatic backup is disabled; 400 without a folder → `BackupOverview` |
| GET / POST | `/folders` | list / creation of the archive folders (`{ name }`, response **201**) |
| PATCH / DELETE | `/folders/{name}` | rename / delete (empty folder only) |
| GET | `/characters` | `CharacterInfo[]` |
| GET | `/character?folder=&name=` | `CharacterDetail` |
| POST | `/characters/move` | `{ characters: [{folder, name}], target, createTarget?, force? }`, refused if D2R.exe is running, unless `force` is set; response `{ moved: [{ name, from, to, files }] }` |
| GET | `/stashes`, `/stash?id=` | `StashInfo[]` (`gold`: total gold of the stash tabs; `runes`, `gems`, `materials`: quantities, stacks of the materials tab included; `uniques`, `sets`, `runewords`: numbers of items; see `data-model.md`), `ItemRecord[]` |
| GET | `/set?key=` | `SetInfo` |
| GET | `/unique?id=` | `UniqueInfo` |
| GET | `/items?q=&category=&code=&quality=&scope=&owner=&ethereal=&minSockets=&sort=&page=&size=` | `ItemPage` ; `code`: base codes separated by commas (e.g. `cm3,cs2`), inside `category`; `minSockets` at 0 or below filters nothing; `page` from 0 (negative: 0), `size` 100 by default, 1–1000 (0 or less: 100) |

Syntax of `q` (normalised without accents or capitals, over name, base, properties, socketed items and owner; terms separated by any Unicode whitespace, no-break spaces included, and trimmed of it):

| Example | Meaning |
|---|---|
| `harlequin` | a word starts with "harlequin" |
| `fire resist` | both terms (AND) |
| `ber\|jah` | either one (OR), no spaces around `\|` |
| `ring -magic` | excludes "magic" |
| `"faster run/walk"` | exact phrase |
