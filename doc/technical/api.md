# REST API

[← Index](../../llm.md)

Routes served by `web/ApiController` under `/api`, on `127.0.0.1:8080`. Application errors are returned in the format `{ code, message }` (always `code` then `message`). Those that Spring handles itself (missing required parameter, malformed JSON, unknown route, method not allowed, request body without a JSON Content-Type: 415 with `Accept: application/json, application/*+json`) keep Spring's format `{ timestamp, status, error, path }`. The Rust backend (migration) reads request bodies strictly: Jackson's coercions (`"30"` for a number, `"true"` or `1` for a boolean) and duplicate keys give that 400 instead of being accepted. A wrongly typed parameter (`unique=abc`, `ethereal=maybe`) gives `{ code: "BAD_REQUEST", message }` with Java's message, untranslated. Values of `code`: `BAD_REQUEST`, `NOT_FOUND`, `GAME_RUNNING`, `SAME_FOLDER`, `FILE_EXISTS`, `FOLDER_EXISTS`, `FOLDER_NOT_EMPTY`, `IO_ERROR`. All these responses are frozen in [`golden/api/`](../../golden/README.md). The full contract (routes, parameters, schemas, HTTP codes) is [openapi.yaml](openapi.yaml), validated against these golden files by `OpenApiContractTest` (and, on the Rust side, by `d2r-http` `tests/contract_golden.rs`, on a copy in `rust/testdata/`). Response types: see [data-model.md](data-model.md). What each route does for the user is summarised in section 8 of the [functional specification](../functional/functional-specification.md#8-api-mapping).

| Method | Route | Role |
|---|---|---|
| GET | `/status` | `Status` |
| GET / PUT | `/settings` | `savesDir`, `language` and `itemLanguage` (`en` / `fr`), `scanIntervalMinutes` (0–1440), `liveScanSeconds` (0–3600, rescheduled live), `muleRegex`; PUT: absent or `null` fields unchanged |
| POST | `/rescan` | manual scan |
| GET | `/scans?page=&size=` | page of the scan history, most recent first: `RunPage<ScanRun>` (`page` from 0, `size` 20 by default, 1–100); fields of `scan_run` (including `changed`, `writtenFiles`, `removedFiles`, `reparsedFiles`, `cachedFiles`, `fullRewrite`, `details`, `itemLanguage`, `build`) |
| GET | `/backup` | `BackupOverview`: backup settings, state, last backup (`lastRun`) |
| GET | `/backup/runs?page=&size=` | page of the backup history: `RunPage<BackupRun>` (`size` 20 by default, 1–100) |
| PUT | `/backup` | `{ enabled?, dir?, onStartup?, gameIntervalMinutes? (0–1440), dailyTime? ("HH:mm" or "" = none), git?, gitMessage? (one line, 200 characters at most; "" = default message), gitSshKey? (path of an SSH private key for the push; "" = the machine's ssh) }`; absent fields unchanged. Rejected (400) if `enabled` without a folder, a relative folder or one inside the saves folder, an invalid time, a commit message on several lines or too long. Reschedules the daily backup → `BackupOverview` |
| POST | `/backup/run` | immediate backup (trigger `MANUAL`), even if automatic backup is disabled; 400 without a folder → `BackupOverview` |
| GET / POST | `/folders` | list / creation of the archive folders (`{ name }`, response **201**) |
| PATCH / DELETE | `/folders/{name}` | rename / delete (empty folder only) |
| GET | `/characters` | `CharacterInfo[]` |
| GET | `/character?folder=&name=` | `CharacterDetail` |
| POST | `/characters/move` | `{ characters: [{folder, name}], target, createTarget?, force? }`, refused if D2R.exe is running, unless `force` is set; response `{ moved: [{ name, from, to, files }] }` |
| GET | `/stashes`, `/stash?id=` | `StashInfo[]` (`gold`: total gold of the stash tabs; `runes`, `gems`, `materials`: quantities, stacks of the materials tab included; `uniques`, `sets`, `runewords`: numbers of items; see `data-model.md`), `ItemRecord[]` |
| GET | `/set?key=` | `SetInfo` |
| GET | `/unique?id=` | `UniqueInfo` |
| GET | `/items?q=&category=&code=&quality=&scope=&owner=&ethereal=&minSockets=&sort=&page=&size=` | `ItemPage` ; `code`: base codes separated by commas (e.g. `cm3,cs2`), inside `category`; `page` from 0 (negative: 0), `size` 100 by default, 1–1000 (0 or less: 100) |

Syntax of `q` (normalised without accents or capitals, over name, base, properties, socketed items and owner):

| Example | Meaning |
|---|---|
| `shako` | a word starts with "shako" |
| `fire resist` | both terms (AND) |
| `ber\|jah` | either one (OR), no spaces around `\|` |
| `ring -magic` | excludes "magic" |
| `"faster run/walk"` | exact phrase |
